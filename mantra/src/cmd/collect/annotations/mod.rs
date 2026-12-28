use anyhow::Context;
use mantra_lang_tracing::collect::collector::AnnotationCollector;
use mantra_schema::{
    FmtHash,
    annotations::{AnnotationSchema, FileAnnotations},
    media_type::MediaType,
    product::ProductId,
};

use crate::cmd::collect::{
    cfg::{AnnotationSourceVariant, CollectAnnotationsConfig},
    collector::{CollectableFile, SingleFileCollectable},
    products::collection::ProductCollection,
    walker,
};

pub mod db;

impl<'db, 'c> SingleFileCollectable<'db, 'c, AnnotationSchema> for CollectAnnotationsConfig {
    fn path(&self) -> &mantra_schema::path::RelativePath {
        &self.path
    }

    fn pattern(&self) -> Option<&str> {
        self.pattern.as_deref()
    }

    fn custom_ignore_filename(&self) -> &'static str {
        ".mantraignore-annotations"
    }

    fn modify_walker(&self, builder: &mut ignore::WalkBuilder) -> Result<(), anyhow::Error> {
        match self.source {
            AnnotationSourceVariant::Content => {
                // CI configuration is often in dot-folder which is considered "hidden"
                // We want to detect traces in CI configuration files.
                builder.hidden(false);
            }
            AnnotationSourceVariant::Schema => {
                builder.types(walker::base_schema_types()?);
            }
        }

        Ok(())
    }

    fn collect_fn(
        &self,
    ) -> Result<
        fn(&ProductId, &CollectableFile) -> Result<Option<AnnotationSchema>, anyhow::Error>,
        anyhow::Error,
    > {
        match self.source {
            AnnotationSourceVariant::Content => Ok(collect_from_content),
            AnnotationSourceVariant::Schema => Ok(walker::content_to_schema::<AnnotationSchema>),
        }
    }

    async fn update_db(
        collection: &mut ProductCollection<'db, 'c>,
        schema: &AnnotationSchema,
        schema_hash: &FmtHash,
    ) -> Result<(), anyhow::Error> {
        collection
            .collect_per_annotation_schema(schema, schema_hash)
            .await
            .context("Collect annotations from schema")
    }
}

fn collect_from_content(
    _product_id: &ProductId,
    file: &CollectableFile,
) -> Result<Option<AnnotationSchema>, anyhow::Error> {
    if file.extension() == Some("rs") {
        let annotations =
            mantra_lang_tracing::collect::rust::RustCodeCollector::collect(file.content)
                .context("Failed to collect annotations from Rust content")?;
        Ok(Some(AnnotationSchema {
            schema_version: None,
            // Annotation detection is currently product ID independent,
            // so we set `None` here to get the same schema hash in case file is collected multiple times by different products.
            product_id: None,
            files: vec![FileAnnotations {
                filepath: file.filepath.clone(),
                file_hash: file.file_hash.clone(),
                annotations,
                content: Some(file.content.to_string()),
            }],
            anchor_properties: None,
            origin: None,
            media_type: Some(MediaType::from_ext("md")), // Rust comments allow Markdown, so we take it as media type
        }))
    } else {
        log::error!(
            "Got unsupported file type to collect annotations from '{}'. No traces or elements are collected.",
            file.filepath
        );

        Ok(None)
    }
}
