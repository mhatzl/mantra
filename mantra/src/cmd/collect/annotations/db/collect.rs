use anyhow::Context;
use mantra_schema::{
    ContentPosition, ContentSpan, FmtHash,
    annotations::{Anchor, AnnotationSchema, CoverageExclusion, FileAnnotations, Region, Trace},
};

use crate::cmd::collect::products::collection::ProductCollection;

impl<'db, 'c> ProductCollection<'db, 'c> {
    pub(crate) async fn collect_per_annotation_schema(
        &mut self,
        annotation_schema: &AnnotationSchema,
        schema_hash: &FmtHash,
    ) -> Result<(), anyhow::Error> {
        let schema_collected = self.schema_collected(schema_hash).await?;

        if !schema_collected && let Some(props) = &annotation_schema.anchor_properties {
            for (key, value) in props {
                let value_hash = self
                    .insert_general_json(value)
                    .await
                    .with_context(|| format!("Inserting value for anchor property '{key}'"))?;

                sqlx::query!(
                    "
                    insert into SchemaAnchorProperties (
                        schema_hash,
                        property_key,
                        value_hash
                    )
                    values (
                        $1,
                        $2,
                        $3
                    )
                    ",
                    schema_hash,
                    key,
                    value_hash
                )
                .execute(self.connection_mut())
                .await
                .with_context(|| format!("Inserting anchor property '{key}'"))?;
            }
        }

        let collection_id = self.collection_id();
        let product_id = self.product_id().clone();

        let schema_collected_for_product = sqlx::query!(
            "
            select filepath
            from ProductAnnotationSources
            where latest_collection = $1 and product_id = $2
            and schema_hash = $3
            ",
            collection_id,
            product_id,
            schema_hash,
        )
        .fetch_optional(self.connection_mut())
        .await
        .context("Failed to get collected annotation sources")?
        .is_some();

        if !schema_collected_for_product {
            // TODO: do not stop at first collect error

            for file_annotations in &annotation_schema.files {
                let filepath = file_annotations.filepath.as_str();

                self.insert_collected_file(
                    &file_annotations.filepath,
                    Some(&file_annotations.file_hash),
                    file_annotations.content.as_deref(),
                )
                .await
                .with_context(|| format!("Inserting collected file: {}", filepath))?;

                self.collect_per_annotation_file(file_annotations)
                    .await
                    .with_context(|| format!("Updating annotations for file: '{filepath}'"))?;

                // Note: must be added after collecting file data,
                // to check if file hash has already been collected in this collection
                sqlx::query!(
                    "
                    insert into ProductAnnotationSources (
                        latest_collection,
                        product_id,
                        schema_hash,
                        filepath
                    )
                    values (
                        $1,
                        $2,
                        $3,
                        $4
                    )
                    on conflict (
                        product_id,
                        schema_hash,
                        filepath
                    ) do update
                    set
                        latest_collection = excluded.latest_collection
                    ",
                    collection_id,
                    product_id,
                    schema_hash,
                    filepath
                )
                .execute(self.connection_mut())
                .await
                .with_context(|| format!("Inserting annotation source '{filepath}'"))?;
            }
        }

        Ok(())
    }

    async fn collect_per_annotation_file(
        &mut self,
        file_annotations: &FileAnnotations,
    ) -> Result<(), anyhow::Error> {
        // TODO: don't return on first error

        let collection_id = self.collection_id();
        let product_id = self.product_id().clone();
        let filepath = file_annotations.filepath.as_str();
        let file_hash = &file_annotations.file_hash;

        let file_hash_collected = sqlx::query!(
            "
            select pa.product_id, pa.filepath
            from ProductAnnotationSources pa, ProductRelatedHashedFiles hf
            where pa.latest_collection = $1
            and hf.latest_collection = $1
            and pa.product_id = hf.product_id
            and pa.filepath = hf.filepath
            and hf.file_hash = $2
            ",
            collection_id,
            file_hash
        )
        .fetch_optional(self.connection_mut())
        .await
        .context("Failed to get collected file hashes")?
        .is_some();

        // **Note:** Adding regions first to be able to map anchors to them later
        for region in &file_annotations.annotations.regions {
            if !file_hash_collected {
                self.update_region(&file_annotations.file_hash, region)
                    .await
                    .with_context(|| {
                        format!("Failed to update the region at line '{}'", region.span)
                    })?;
            }

            // TODO: add item idents here.
            // Requires to pass in the config-hash
        }

        if !file_hash_collected {
            for anchor in &file_annotations.annotations.anchors {
                let span = anchor.span;

                self.update_anchor(&file_annotations.file_hash, anchor)
                    .await
                    .with_context(|| format!("Failed to update the anchor found at '{}'", span))?;
            }
        }

        Ok(())
    }

    async fn update_region(
        &mut self,
        file_hash: &FmtHash,
        region: &Region,
    ) -> Result<(), anyhow::Error> {
        let kind = element.kind.as_number();
        let collection_id = self.collection_id();

        sqlx::query!(
            "
            insert into Elements (
                latest_collection,
                name,
                file_hash,
                definition_line,
                start_line,
                end_line,
                kind,
                content_hash
            )
            values (
                $1,
                $2,
                $3,
                $4,
                $5,
                $6,
                $7,
                $8
            )
            on conflict (file_hash, definition_line)
            do update set
                latest_collection = excluded.latest_collection,
                start_line = excluded.start_line,
                end_line = excluded.end_line,
                kind = excluded.kind,
                content_hash = excluded.content_hash
            ",
            collection_id,
            element.name,
            file_hash,
            element.definition_line,
            element.span.start,
            element.span.end,
            kind,
            element.content_hash
        )
        .execute(self.connection_mut())
        .await
        .context("Failed inserting element base data")?;

        Ok(())
    }

    async fn update_anchor(
        &mut self,
        file_hash: &FmtHash,
        anchor: &Anchor,
    ) -> Result<(), anyhow::Error> {
        let collection_id = self.collection_id();

        let anchor_start = anchor.span.start();
        let anchor_start_line = anchor_start.line();
        let anchor_start_column = anchor_start.column();
        let anchor_end = anchor.span.end();

        let related_line = anchor.related_region_span.map(|span| span.start().line());
        let related_column = anchor.related_region_span.map(|span| span.start().column());

        if sqlx::query!(
            "
            select start_line
            from Anchors
            where latest_collection = $1
            and file_hash = $2 and start_line = $3
            and start_column = $4
            ",
            collection_id,
            file_hash,
            anchor_start_line,
            anchor_start_column
        )
        .fetch_optional(self.connection_mut())
        .await
        .context("Failed to get collected anchors")?
        .is_some()
        {
            // If the anchor has already been collected in this run,
            // it indicates either that the same file hash is collected more than once,
            // or two anchors are defined at the same position (starting line and column).
            // Since we skip collection of anchors if the file hash was already collected in this collection,
            // it only leaves the case of two anchors being defined at the same position.
            //
            // Two anchors must not be defined at the same position,
            // because it would overwrite the existing entry.
            anyhow::bail!(
                "Duplicate entry for anchor. Only one anchor may start at the same line and column."
            );
        }

        sqlx::query!(
            "
            insert into Anchors (
                latest_collection,
                file_hash,
                start_line,
                start_column,
                end_line,
                end_column,
                related_region_start_line,
                related_region_start_column
            )
            values (
                $1,
                $2,
                $3,
                $4,
                $5,
                $6,
                $7,
                $8
            )
            on conflict (file_hash, start_line, start_column)
            do update set
                latest_collection = excluded.latest_collection,
                end_line = excluded.end_line,
                end_column = excluded.end_column,
                related_region_start_line = excluded.related_region_start_line,
                related_region_start_column = excluded.related_region_start_column
            ",
            collection_id,
            file_hash,
            anchor_start_line,
            anchor_start_column,
            anchor_end.line(),
            anchor_end.column(),
            related_line,
            related_column
        )
        .execute(self.connection_mut())
        .await
        .context("Failed to insert anchor base data")?;

        if let Some(props) = &anchor.properties {
            for prop in props {
                let value_hash = self.insert_general_json(prop.1).await.with_context(|| {
                    format!("Failed to insert content for anchor property '{}'", &prop.0)
                })?;

                sqlx::query!(
                    "
                    insert into AnchorProperties (
                        latest_collection,
                        file_hash,
                        start_line,
                        start_column,
                        property_key,
                        value_hash
                    )
                    values (
                        $1,
                        $2,
                        $3,
                        $4,
                        $5,
                        $6
                    )
                    on conflict (file_hash, start_line, start_column, property_key)
                    do update set
                        latest_collection = excluded.latest_collection,
                        value_hash = excluded.value_hash
                    ",
                    collection_id,
                    file_hash,
                    anchor_start_line,
                    anchor_start_column,
                    prop.0,
                    value_hash
                )
                .execute(self.connection_mut())
                .await
                .with_context(|| format!("Failed to insert trace property '{}'", prop.0))?;
            }
        }

        match &anchor.kind {
            mantra_schema::annotations::AnchorKind::Trace(trace) => {
                self.update_trace(file_hash, &anchor_start, trace).await
            }
            mantra_schema::annotations::AnchorKind::CoverageExclusion(coverage_exclusion) => {
                self.update_coverage_exclusion(file_hash, &anchor_start, coverage_exclusion)
                    .await
            }
        }
    }

    async fn update_trace(
        &mut self,
        file_hash: &FmtHash,
        anchor_start: &ContentPosition,
        trace: &Trace,
    ) -> Result<(), anyhow::Error> {
        let kind = trace.kind.as_number();
        let collection_id = self.collection_id();

        let anchor_start_line = anchor_start.line();
        let anchor_start_column = anchor_start.column();

        sqlx::query!(
            "
            insert into Traces (
                latest_collection,
                file_hash,
                start_line,
                start_column,
                kind
            )
            values (
                $1,
                $2,
                $3,
                $4,
                $5
            )
            on conflict (file_hash, start_line, start_column)
            do update set
                latest_collection = excluded.latest_collection,
                kind = excluded.kind
            ",
            collection_id,
            file_hash,
            anchor_start_line,
            anchor_start_column,
            kind
        )
        .execute(self.connection_mut())
        .await
        .context("Failed to insert trace base data")?;

        for traced_req in &trace.ids {
            if let Some(pid) = &traced_req.product_id {
                sqlx::query!(
                    "
                    insert into DetectedProductReqTraces (
                        latest_collection,
                        product_id,
                        req_id,
                        file_hash,
                        start_line,
                        start_column
                    )
                    values (
                        $1,
                        $2,
                        $3,
                        $4,
                        $5,
                        $6
                    )
                    on conflict (product_id, req_id, file_hash, start_line, start_column)
                    do update set
                        latest_collection = excluded.latest_collection
                    ",
                    collection_id,
                    pid,
                    traced_req.id,
                    file_hash,
                    anchor_start_line,
                    anchor_start_column
                )
                .execute(self.connection_mut())
                .await
                .with_context(|| {
                    format!("Failed to insert product trace to req '{}'", traced_req.id)
                })?;
            } else {
                sqlx::query!(
                    "
                    insert into DetectedReqTraces (
                        latest_collection,
                        req_id,
                        file_hash,
                        start_line,
                        start_column
                    )
                    values (
                        $1,
                        $2,
                        $3,
                        $4,
                        $5
                    )
                    on conflict (req_id, file_hash, start_line, start_column)
                    do update set
                        latest_collection = excluded.latest_collection
                    ",
                    collection_id,
                    traced_req.id,
                    file_hash,
                    anchor_start_line,
                    anchor_start_column
                )
                .execute(self.connection_mut())
                .await
                .with_context(|| format!("Failed to insert trace to req '{}'", traced_req.id))?;
            };
        }

        Ok(())
    }

    async fn update_coverage_exclusion(
        &mut self,
        file_hash: &FmtHash,
        anchor_start: &ContentPosition,
        coverage_exclusion: &CoverageExclusion,
    ) -> Result<(), anyhow::Error> {
        let collection_id = self.collection_id();
        let rationale_hash = self
            .insert_general_text(&coverage_exclusion.rationale)
            .await
            .context("Failed to insert coverage exclusion rationale")?;

        sqlx::query!(
            "
            insert into CoverageExclusions (
                latest_collection,
                file_hash,
                start_line,
                start_column,
                rationale_hash
            )
            values (
                $1,
                $2,
                $3,
                $4,
                $5
            )
            on conflict (file_hash, start_line, start_column)
            do update set
                latest_collection = excluded.latest_collection,
                rationale_hash = excluded.rationale_hash
            ",
            collection_id,
            file_hash,
            anchor_start.line(),
            anchor_start.column(),
            rationale_hash
        )
        .execute(self.connection_mut())
        .await
        .context("Failed to insert the coverage exclusion")?;

        Ok(())
    }
}
