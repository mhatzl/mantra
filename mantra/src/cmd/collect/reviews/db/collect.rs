use anyhow::Context;
use mantra_schema::{
    FmtHash,
    requirements::ReqId,
    reviews::{OneOrMultRequirementIds, Review, ReviewSchema},
};

use crate::cmd::collect::{products::collection::ProductCollection, reviews::db::DbIgnoredEntry};

impl<'db, 'c> ProductCollection<'db, 'c> {
    pub(crate) async fn update_per_review_schema(
        &mut self,
        review_schema: &ReviewSchema,
        schema_hash: &FmtHash,
    ) -> Result<(), anyhow::Error> {
        let schema_collected = self.schema_collected(schema_hash).await?;

        if !schema_collected && let Some(props) = &review_schema.properties {
            for (key, value) in props {
                let value_hash = self.insert_general_json(value).await.with_context(|| {
                    format!("Inserting value for review schema property '{key}'")
                })?;

                sqlx::query!(
                    "
                    insert into SchemaReviewProperties (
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
                .with_context(|| format!("Inserting review schema property '{key}'"))?;
            }
        }

        // TODO: do not stop at first collect error

        for review in &review_schema.reviews {
            let name = &review.name;

            self.update_review(review, schema_hash)
                .await
                .with_context(|| format!("Failed to update review '{}'", name))?;
        }

        Ok(())
    }

    async fn update_review(
        &mut self,
        review: &Review,
        schema_hash: &FmtHash,
    ) -> Result<(), anyhow::Error> {
        let collection_id = self.collection_id();
        let product_id = self.product_id().clone();

        let collected_review_hash = sqlx::query!(
            "
            select data_hash
            from Reviews
            where latest_collection = $1 and product_id = $2
            and name = $3
            ",
            collection_id,
            product_id,
            review.name
        )
        .fetch_optional(self.connection_mut())
        .await
        .context("Failed to get collected reviews")?
        .map(|r| r.data_hash);

        let data_hash = FmtHash::new_serialized(&review);

        if let Some(collected_data) = collected_review_hash {
            if FmtHash::with_inner(collected_data) != data_hash {
                anyhow::bail!("Duplicate review entry found in the same collection!");
            } else {
                log::info!("Skipping already collected review '{}'", review.name);
                return Ok(());
            }
        }

        let origin_hash = if let Some(origin) = &review.origin {
            Some(
                self.insert_general_json(origin)
                    .await
                    .context("Failed to insert the review origin")?,
            )
        } else {
            None
        };
        let description_hash = if let Some(description) = &review.description {
            Some(
                self.insert_general_text(description)
                    .await
                    .context("Failed to insert the review description")?,
            )
        } else {
            None
        };

        let utc_date = review.utc_date.to_string();

        sqlx::query!(
            "
            insert into Reviews (
                latest_collection,
                product_id,
                name,
                utc_date,
                origin_hash,
                description_hash,
                data_hash,
                schema_hash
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
            on conflict (
                product_id,
                name
            ) do update
            set
                latest_collection = excluded.latest_collection,
                utc_date = excluded.utc_date,
                origin_hash = excluded.origin_hash,
                description_hash = excluded.description_hash,
                data_hash = excluded.data_hash,
                schema_hash = excluded.schema_hash
            ",
            collection_id,
            product_id,
            review.name,
            utc_date,
            origin_hash,
            description_hash,
            data_hash,
            schema_hash
        )
        .execute(self.connection_mut())
        .await
        .context("Failed to update the review base data")?;

        for author in &review.authors {
            sqlx::query!(
                "
                insert into ReviewAuthors (
                    latest_collection,
                    product_id,
                    review_name,
                    author
                )
                values (
                    $1,
                    $2,
                    $3,
                    $4
                )
                on conflict (
                    product_id,
                    review_name,
                    author
                ) do update
                set
                    latest_collection = excluded.latest_collection
                ",
                collection_id,
                product_id,
                review.name,
                author
            )
            .execute(self.connection_mut())
            .await
            .with_context(|| format!("Failed to insert author '{}'", author))?;
        }

        if let Some(props) = &review.properties {
            for prop in props {
                let key = &prop.0;
                let value_hash = self
                    .insert_general_json(prop.1)
                    .await
                    .with_context(|| format!("Failed to insert content for property '{}'", key))?;

                sqlx::query!(
                    "
                    insert into ReviewProperties (
                        latest_collection,
                        product_id,
                        review_name,
                        property_key,
                        value_hash
                    )
                    values (
                        $1,
                        $2,
                        $3,
                        $4,
                        $5
                    )
                    on conflict (
                        product_id,
                        review_name,
                        property_key
                    ) do update
                    set
                        latest_collection = excluded.latest_collection,
                        value_hash = excluded.value_hash
                    ",
                    collection_id,
                    product_id,
                    review.name,
                    key,
                    value_hash
                )
                .execute(self.connection_mut())
                .await
                .with_context(|| format!("Failed to insert property '{}'", key))?;
            }
        }

        if let Some(revisions) = &review.revisions {
            for revision in revisions {
                let summary_hash = self
                    .insert_general_text(&revision.summary)
                    .await
                    .context("Inserting revision summary")?;

                sqlx::query!(
                    "
                    insert into ReviewRevisions (
                        latest_collection,
                        product_id,
                        review_name,
                        revision,
                        summary_hash
                    )
                    values (
                        $1,
                        $2,
                        $3,
                        $4,
                        $5
                    )
                    on conflict (
                        product_id,
                        review_name,
                        revision
                    ) do update
                    set
                        latest_collection = excluded.latest_collection,
                        summary_hash = excluded.summary_hash
                    ",
                    collection_id,
                    product_id,
                    review.name,
                    revision.number,
                    summary_hash
                )
                .execute(self.connection_mut())
                .await
                .with_context(|| format!("Failed to insert revision '{}'", revision.number))?;

                for author in &revision.authors {
                    sqlx::query!(
                        "
                        insert into ReviewRevisionAuthors (
                            latest_collection,
                            product_id,
                            review_name,
                            revision,
                            author
                        )
                        values (
                            $1,
                            $2,
                            $3,
                            $4,
                            $5
                        )
                        on conflict (
                            product_id,
                            review_name,
                            revision,
                            author
                        ) do update
                        set
                            latest_collection = excluded.latest_collection
                        ",
                        collection_id,
                        product_id,
                        review.name,
                        revision.number,
                        author
                    )
                    .execute(self.connection_mut())
                    .await
                    .with_context(|| {
                        format!(
                            "Failed to insert revision author '{}' for revision '{}'",
                            author, revision.number
                        )
                    })?;
                }
            }
        }

        for verified_req in &review.requirements {
            let rationale_hash = self
                .insert_general_text(&verified_req.rationale)
                .await
                .with_context(|| {
                    format!(
                        "Failed to insert verification rationale for requirement '{}'",
                        verified_req.id
                    )
                })?;

            match &verified_req.id {
                OneOrMultRequirementIds::One(id) => {
                    self.update_verified_req(&review.name, id, &rationale_hash)
                        .await
                        .with_context(|| {
                            format!(
                                "Failed to insert review verification for requirement '{}'",
                                id,
                            )
                        })?;
                }
                OneOrMultRequirementIds::Mult(ids) => {
                    for id in ids {
                        self.update_verified_req(&review.name, id, &rationale_hash)
                            .await
                            .with_context(|| {
                                format!(
                                    "Failed to insert review verification for requirement '{}'",
                                    id,
                                )
                            })?;
                    }
                }
            }
        }

        for test_run_override in &review.test_run_overrides {
            for test_case_override in &test_run_override.test_cases {
                if let Some(override_state) = &test_case_override.state {
                    let rationale_hash = self.insert_general_text(&override_state.rationale)
                    .await
                    .with_context(||
                        format!(
                            "Failed to insert state override comment for test case '{}' from test run '{}'",
                            test_case_override.name,
                            test_run_override.name
                        )
                    )?;

                    let test_case_exists = sqlx::query!(
                        "
                        select * from TestCases tc
                        where product_id = $1
                            and test_run_name = $2
                            and name = $3
                        ",
                        product_id,
                        test_run_override.name,
                        test_case_override.name
                    )
                    .fetch_optional(self.connection_mut())
                    .await
                    .context("Failed to get collected test cases")?
                    .is_some();

                    if test_case_exists {
                        let state = override_state.new.as_number();

                        if let Some(conflicting_override) = sqlx::query!(
                            "
                            select review_name
                            from TestCaseOverrides
                            where latest_collection = $1
                            and product_id = $2
                            and test_run_name = $3
                            and test_case_name = $4
                            ",
                            collection_id,
                            product_id,
                            test_run_override.name,
                            test_case_override.name,
                        )
                        .fetch_optional(self.connection_mut())
                        .await
                        .context("Checking for conflicting TestCaseOverrides")?
                        {
                            anyhow::bail!(
                                "Conflicting state override for test case '{}' of test run '{}'. Previous override in review: '{}'",
                                test_case_override.name,
                                test_run_override.name,
                                conflicting_override.review_name
                            );
                        }

                        sqlx::query!(
                            "
                            insert into TestCaseOverrides (
                                latest_collection,
                                product_id,
                                test_run_name,
                                test_case_name,
                                review_name,
                                state,
                                rationale_hash
                            )
                            values(
                                $1,
                                $2,
                                $3,
                                $4,
                                $5,
                                $6,
                                $7
                            )
                            on conflict (
                                product_id,
                                test_run_name,
                                test_case_name,
                                review_name
                            ) do update
                            set
                                latest_collection = excluded.latest_collection,
                                state = excluded.state,
                                rationale_hash = excluded.rationale_hash
                            ",
                            collection_id,
                            product_id,
                            test_run_override.name,
                            test_case_override.name,
                            review.name,
                            state,
                            rationale_hash
                        )
                        .execute(self.connection_mut())
                        .await
                        .with_context(||
                            format!(
                                "Failed to insert test case state override for test case '{}' from test run '{}'",
                                test_case_override.name,
                                test_run_override.name
                            )
                        )?;
                    } else {
                        log::warn!(
                            "Ignoring state override for unknown test case '{}' from test run '{}'",
                            test_case_override.name,
                            test_run_override.name
                        );

                        let entry = DbIgnoredEntry::from_test_case_state(
                            test_run_override.name.clone(),
                            test_case_override.name.clone(),
                            override_state.new,
                            rationale_hash,
                        );

                        self.insert_ignored_entry(&review.name, entry)
                        .await
                        .with_context(||
                            format!(
                                "Failed to insert ignore entry for state override of unknown test case '{}' from test run '{}'",
                                test_case_override.name,
                                test_run_override.name
                            )
                        )?;
                    }
                }

                for coverage_override in &test_case_override.coverage {
                    let filepath = coverage_override.filepath.as_str();

                    for line_info in &coverage_override.lines {
                        let rationale_hash = self.insert_general_text(&line_info.rationale)
                        .await
                        .with_context(||
                            format!(
                                "Failed to insert line coverage override comment for lines '{}' in file '{}' for test case '{}' from test run '{}'",
                                line_info.numbers.iter().map(|l| l.to_string()).collect::<Vec<String>>().join(","),
                                coverage_override.filepath,
                                test_case_override.name,
                                test_run_override.name
                            )
                        )?;

                        for line_number in &line_info.numbers {
                            let covered_line_exists = sqlx::query!(
                                "
                                select * from TestCaseLineCoverage tc
                                where product_id = $1
                                    and test_run_name = $2
                                    and test_case_name = $3
                                    and cov_filepath = $4
                                    and cov_line = $5
                                ",
                                product_id,
                                test_run_override.name,
                                test_case_override.name,
                                filepath,
                                line_number
                            )
                            .fetch_optional(self.connection_mut())
                            .await
                            .context("Failed to get collected test case line coverage")?
                            .is_some();

                            if covered_line_exists {
                                if let Some(conflicting_override) = sqlx::query!(
                                    "
                                    select review_name
                                    from TestCaseLineCoverageOverrides
                                    where latest_collection = $1
                                    and product_id = $2
                                    and test_run_name = $3
                                    and test_case_name = $4
                                    and cov_filepath = $5
                                    and cov_line = $6
                                    ",
                                    collection_id,
                                    product_id,
                                    test_run_override.name,
                                    test_case_override.name,
                                    filepath,
                                    line_number,
                                )
                                .fetch_optional(self.connection_mut())
                                .await
                                .context("Checking for conflicting TestCaseLineCoverageOverrides")?
                                {
                                    anyhow::bail!(
                                        "Conflicting coverage override for line '{}' in file '{}' of test case '{}' in test run '{}'. Previous override in review: '{}'",
                                        line_number,
                                        filepath,
                                        test_case_override.name,
                                        test_run_override.name,
                                        conflicting_override.review_name
                                    );
                                }

                                sqlx::query!(
                                "
                                insert into TestCaseLineCoverageOverrides (
                                    latest_collection,
                                    product_id,
                                    test_run_name,
                                    test_case_name,
                                    review_name,
                                    cov_filepath,
                                    cov_line,
                                    covered,
                                    rationale_hash
                                )
                                values(
                                    $1,
                                    $2,
                                    $3,
                                    $4,
                                    $5,
                                    $6,
                                    $7,
                                    $8,
                                    $9
                                )
                                on conflict (
                                    product_id,
                                    test_run_name,
                                    test_case_name,
                                    review_name,
                                    cov_filepath,
                                    cov_line
                                ) do update
                                set
                                    latest_collection = excluded.latest_collection,
                                    covered = excluded.covered,
                                    rationale_hash = excluded.rationale_hash
                                ",
                                collection_id,
                                product_id,
                                test_run_override.name,
                                test_case_override.name,
                                review.name,
                                filepath,
                                line_number,
                                line_info.covered,
                                rationale_hash
                            )
                            .execute(self.connection_mut())
                            .await
                            .with_context(||
                                format!(
                                    "Failed to insert line coverage override for line '{}' in file '{}' for test case '{}' from test run '{}'",
                                    line_number,
                                    coverage_override.filepath,
                                    test_case_override.name,
                                    test_run_override.name
                                )
                            )?;
                            } else {
                                log::warn!(
                                    "Ignoring line coverage override for unknown line '{}' in file '{}' for test case '{}' from test run '{}'",
                                    line_number,
                                    coverage_override.filepath,
                                    test_case_override.name,
                                    test_run_override.name
                                );

                                let entry = DbIgnoredEntry::from_test_case_line_coverage(
                                    test_run_override.name.clone(),
                                    test_case_override.name.clone(),
                                    coverage_override.filepath.clone(),
                                    *line_number,
                                    line_info.covered,
                                    rationale_hash.clone(),
                                );

                                self.insert_ignored_entry(&review.name, entry)
                                .await
                                .with_context(||
                                    format!(
                                        "Failed to insert ignore entry for line coverage override for line '{}' in file '{}' for test case '{}' from test run '{}'",
                                        line_number,
                                        coverage_override.filepath,
                                        test_case_override.name,
                                        test_run_override.name
                                    )
                                )?;
                            }
                        }
                    }
                }
            }

            for coverage_override in &test_run_override.coverage {
                let filepath = coverage_override.filepath.as_str();

                for line_info in &coverage_override.lines {
                    let rationale_hash = self.insert_general_text(&line_info.rationale)
                    .await
                    .with_context(||
                        format!(
                            "Failed to insert line coverage override comment for lines '{}' in file '{}' for test run '{}'",
                            line_info.numbers.iter().map(|l| l.to_string()).collect::<Vec<String>>().join(","),
                            coverage_override.filepath,
                            test_run_override.name
                        )
                    )?;

                    for line_number in &line_info.numbers {
                        let covered_line_exists = sqlx::query!(
                            "
                            select * from TestRunLineCoverage tc
                            where product_id = $1
                            and test_run_name = $2
                            and cov_filepath = $3
                            and cov_line = $4
                            ",
                            product_id,
                            test_run_override.name,
                            filepath,
                            line_number
                        )
                        .fetch_optional(self.connection_mut())
                        .await
                        .context("Failed to get collected test run line coverage")?
                        .is_some();

                        if covered_line_exists {
                            if let Some(conflicting_override) = sqlx::query!(
                                "
                                select review_name
                                from TestRunLineCoverageOverrides
                                where latest_collection = $1
                                and product_id = $2
                                and test_run_name = $3
                                and cov_filepath = $4
                                and cov_line = $5
                                ",
                                collection_id,
                                product_id,
                                test_run_override.name,
                                filepath,
                                line_number,
                            )
                            .fetch_optional(self.connection_mut())
                            .await
                            .context("Checking for conflicting TestRunLineCoverageOverrides")?
                            {
                                anyhow::bail!(
                                    "Conflicting coverage override for line '{}' in file '{}' and test run '{}'. Previous override in review: '{}'",
                                    line_number,
                                    filepath,
                                    test_run_override.name,
                                    conflicting_override.review_name
                                );
                            }

                            sqlx::query!(
                            "
                            insert into TestRunLineCoverageOverrides (
                                latest_collection,
                                product_id,
                                test_run_name,
                                review_name,
                                cov_filepath,
                                cov_line,
                                covered,
                                rationale_hash
                            )
                            values(
                                $1,
                                $2,
                                $3,
                                $4,
                                $5,
                                $6,
                                $7,
                                $8
                            )
                            on conflict (
                                product_id,
                                test_run_name,
                                review_name,
                                cov_filepath,
                                cov_line
                            ) do update
                            set
                                latest_collection = excluded.latest_collection,
                                covered = excluded.covered,
                                rationale_hash = excluded.rationale_hash
                            ",
                            collection_id,
                            product_id,
                            test_run_override.name,
                            review.name,
                            filepath,
                            line_number,
                            line_info.covered,
                            rationale_hash
                        )
                        .execute(self.connection_mut())
                        .await
                        .with_context(||
                            format!(
                                "Failed to insert line coverage override for line '{}' in file '{}' for test run '{}'",
                                line_number,
                                coverage_override.filepath,
                                test_run_override.name
                            )
                        )?;
                        } else {
                            log::warn!(
                                "Ignoring line coverage override for unknown line '{}' in file '{}' for test run '{}'",
                                line_number,
                                coverage_override.filepath,
                                test_run_override.name
                            );

                            let entry = DbIgnoredEntry::from_test_run_line_coverage(
                                test_run_override.name.clone(),
                                coverage_override.filepath.clone(),
                                *line_number,
                                line_info.covered,
                                rationale_hash.clone(),
                            );

                            self.insert_ignored_entry(&review.name, entry)
                            .await
                            .with_context(||
                                format!(
                                    "Failed to insert ignore entry for line coverage override for line '{}' in file '{}' for test run '{}'",
                                    line_number,
                                    coverage_override.filepath,
                                    test_run_override.name
                                )
                            )?;
                        }
                    }
                }
            }
        }

        Ok(())
    }

    async fn update_verified_req(
        &mut self,
        review_name: &str,
        req_id: &ReqId,
        rationale_hash: &FmtHash,
    ) -> Result<(), anyhow::Error> {
        let collection_id = self.collection_id();
        let product_id = self.product_id().clone();

        let req_available = sqlx::query!(
            "
            select id from Requirements r
            where product_id = $1 and id = $2
            ",
            product_id,
            req_id
        )
        .fetch_optional(self.connection_mut())
        .await
        .context("Failed to get collected requirements")?
        .is_some();

        if req_available {
            sqlx::query!(
                "
                insert into ManuallyVerifiedRequirements (
                    latest_collection,
                    product_id,
                    review_name,
                    req_id,
                    rationale_hash
                )
                values(
                    $1,
                    $2,
                    $3,
                    $4,
                    $5
                )
                on conflict (
                    product_id,
                    review_name,
                    req_id
                ) do update
                set
                    latest_collection = excluded.latest_collection,
                    rationale_hash = excluded.rationale_hash
                ",
                collection_id,
                product_id,
                review_name,
                req_id,
                rationale_hash
            )
            .execute(self.connection_mut())
            .await?;
        } else {
            log::warn!(
                "Ignoring manual verification for unknown requirement '{}'",
                req_id
            );

            let ignored_entry =
                DbIgnoredEntry::from_verified_req(req_id.clone(), rationale_hash.clone());

            self.insert_ignored_entry(review_name, ignored_entry)
                .await
                .context(
                    "Failed to insert ignore entry for manual verification of unknown requirement",
                )?;
        }

        Ok(())
    }

    async fn insert_ignored_entry(
        &mut self,
        review_name: &str,
        entry: DbIgnoredEntry,
    ) -> Result<(), anyhow::Error> {
        let entry_value = serde_json::to_value(&entry)?;
        let entry_hash = self
            .insert_general_json(&entry_value)
            .await
            .context("Failed to insert ignore content")?;

        let collection_id = self.collection_id();
        let product_id = self.product_id();

        sqlx::query!(
            "
            insert into IgnoredReviewEntries (
                latest_collection,
                product_id,
                review_name,
                entry_hash
            )
            values (
                $1,
                $2,
                $3,
                $4
            )
            on conflict (
                product_id,
                review_name,
                entry_hash
            ) do update
            set
                latest_collection = excluded.latest_collection
        ",
            collection_id,
            product_id,
            review_name,
            entry_hash
        )
        .execute(self.connection_mut())
        .await?;

        Ok(())
    }
}
