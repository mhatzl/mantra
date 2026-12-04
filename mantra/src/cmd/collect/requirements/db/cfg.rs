use anyhow::Context;

use crate::cmd::collect::{
    cfg::CollectRequirementsConfig, products::collection::ProductCollection,
};

impl<'db, 'c> ProductCollection<'db, 'c> {
    pub(crate) async fn insert_requirement_collect_cfgs(
        &mut self,
        cfgs: Vec<CollectRequirementsConfig>,
    ) -> Result<Vec<(i64, CollectRequirementsConfig)>, anyhow::Error> {
        let mut collected_cfgs = Vec::with_capacity(cfgs.capacity());

        for cfg in cfgs {
            let cfg_entry = self.new_collect_cfg().await?;

            self.insert_requirement_cfg(&cfg, cfg_entry)
                .await
                .context("Inserting requirement config")?;

            collected_cfgs.push((cfg_entry, cfg));
        }

        Ok(collected_cfgs)
    }

    async fn insert_requirement_cfg(
        &mut self,
        req_cfg: &CollectRequirementsConfig,
        cfg_entry: i64,
    ) -> Result<(), anyhow::Error> {
        let source_value = serde_json::to_value(req_cfg.source)?;
        let source_hash = self
            .insert_general_json(&source_value)
            .await
            .context("Inserting source config")?;

        let origin_hash = if let Some(origin) = req_cfg.origin.as_ref() {
            let hash = self
                .insert_general_json(origin)
                .await
                .context("Inserting origin")?;

            Some(hash)
        } else {
            None
        };

        let collection_id = self.collection_id();
        let product_id = self.product_id().clone();
        let path = req_cfg.path.as_str();

        sqlx::query!(
            "
            insert into RequirementCollectConfigs (
                latest_collection,
                product_id,
                cfg_entry,
                path,
                source_hash,
                origin_hash,
                pattern
            )
            values (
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
                cfg_entry
            ) do update
            set
                latest_collection = excluded.latest_collection,
                path = excluded.path,
                source_hash = excluded.source_hash,
                origin_hash = excluded.origin_hash,
                pattern = excluded.pattern
            ",
            collection_id,
            product_id,
            cfg_entry,
            path,
            source_hash,
            origin_hash,
            req_cfg.pattern
        )
        .execute(self.connection_mut())
        .await
        .context("Inserting requirement collect config")?;

        if let Some(properties) = &req_cfg.properties {
            for (key, value) in properties {
                let value_hash = self
                    .insert_general_json(value)
                    .await
                    .with_context(|| format!("Inserting value for property '{key}'"))?;

                sqlx::query!(
                    "
                    insert into ConfigRequirementProperties (
                        latest_collection,
                        product_id,
                        cfg_entry,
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
                        cfg_entry,
                        property_key
                    ) do update
                    set
                        latest_collection = excluded.latest_collection,
                        value_hash = excluded.value_hash
                    ",
                    collection_id,
                    product_id,
                    cfg_entry,
                    key,
                    value_hash
                )
                .execute(self.connection_mut())
                .await
                .context("Inserting requirement property '{key}'")?;
            }
        }

        Ok(())
    }
}
