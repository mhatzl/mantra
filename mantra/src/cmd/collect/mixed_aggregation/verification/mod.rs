use anyhow::Context;
use mantra_schema::report::requirement::RequirementState;

use crate::cmd::collect::Collection;

pub mod direct;
pub mod indirect;

impl<'db> Collection<'db> {
    pub(crate) async fn update_verification_states(&mut self) -> Result<(), anyhow::Error> {
        self.update_direct_req_verification_states()
            .await
            .context("Failed to update direct requirement states")?;

        self.update_failed_reqs()
            .await
            .context("Failed to update failed requirements")?;

        self.update_indirect_req_verification_states()
            .await
            .context("Failed to update indirect requirement states")?;
        self.update_req_verification_states()
            .await
            .context("Failed to update aggregated requirement states")?;

        self.update_verified_reqs()
            .await
            .context("Failed to update verified requirements")?;

        self.update_skipped_reqs()
            .await
            .context("Failed to update skipped requirements")?;
        self.update_satisfied_reqs()
            .await
            .context("Failed to update satisfied requirements")?;
        self.update_unknown_reqs()
            .await
            .context("Failed to update untraced requirements")?;

        Ok(())
    }

    async fn update_failed_reqs(&mut self) -> Result<(), anyhow::Error> {
        sqlx::query!(
            "
            delete from FailedRequirements
            "
        )
        .execute(self.connection_mut())
        .await
        .context("Clearing FailedRequirements")?;

        let req_failed_number = RequirementState::Failed.as_number();

        sqlx::query!(
            "
            insert into FailedRequirements (
                product_id,
                req_id
            )
            select
                ur.product_id,
                ur.req_id
            from UsableRequirements ur
                left join DirectRequirementVerificationStates ds
                    on ur.product_id = ds.product_id
                    and ur.req_id = ds.req_id
            where
            -- directly failed
            (ds.state not null and ds.state = $1)
            -- at least one descendant failed
            or exists (
                select rd.req_id
                from RequirementDescendants rd, DirectRequirementVerificationStates dsi
                where ur.product_id = rd.product_id
                and ur.req_id = rd.req_id
                and rd.descendant_product_id = dsi.product_id
                and rd.descendant_req_id = dsi.req_id
                and dsi.state = $1
            )
            ",
            req_failed_number
        )
        .execute(self.connection_mut())
        .await?;

        Ok(())
    }

    async fn update_req_verification_states(&mut self) -> Result<(), anyhow::Error> {
        let collection_id = self.collection_id();

        let req_verified_number = RequirementState::Verified.as_number();
        let req_failed_number = RequirementState::Failed.as_number();
        let req_skipped_number = RequirementState::Skipped.as_number();
        let req_satisfied_number = RequirementState::Satisfied.as_number();
        let req_unknown_number = RequirementState::Unknown.as_number();
        let req_deprecated_number = RequirementState::Deprecated.as_number();
        let req_excluded_number = RequirementState::Excluded.as_number();
        let req_partially_verified_number = RequirementState::PartiallyVerified.as_number();
        let req_draft_number = RequirementState::Draft.as_number();

        sqlx::query!(
            "
            insert into RequirementVerificationStates (
                latest_collection,
                product_id,
                req_id,
                state
            )
            select
                $1 as latest_collection,
                r.product_id,
                r.id,
                case
                    -- deprecated
                    when exists (
                        select dr.req_id
                        from DeprecatedRequirements dr
                        where r.product_id = dr.product_id
                        and r.id = dr.req_id
                    ) then $6
                    -- excluded
                    when exists (
                        select er.req_id
                        from ExcludedRequirements er
                        where r.product_id = er.product_id
                        and r.id = er.req_id
                    ) then $7
                    when exists (
                        select dr.req_id
                        from DraftRequirements dr
                        where r.product_id = dr.product_id
                        and r.id = dr.req_id
                    ) then $10
                    -- failed
                    when exists (
                        select fr.req_id
                        from FailedRequirements fr
                        where r.product_id = fr.product_id
                        and r.id = fr.req_id
                    ) then $3
                    -- skipped
                    when ds.state is not null and (ds.state = $4
                        or (
                            (ds.state = $5 or ds.state = $8) -- unknown or satisfied
                            and (ids.state is not null and ids.state = $4)
                        )
                    ) then $4
                    -- leaves: unknown, satisfied, partially verified, verified
                    --
                    -- directly verified reqs with only optional children
                    when exists (
                        select voc.req_id
                        from VerifiedRequirementsWithOnlyOptionalChildren voc
                        where r.product_id = voc.product_id
                        and r.id = voc.req_id
                    ) then $2
                    -- manual requirement
                    when exists(
                        select mr.req_id
                        from ManualRequirements mr
                        where mr.product_id = r.product_id
                        and mr.req_id = r.id
                    ) then
                        case
                            -- manual reqs must always be directly verified
                            when ds.state is not null and ds.state = $2
                            then
                                case
                                    -- no children
                                    when ids.state is null or ids.state = $2
                                    then $2
                                    -- directly verified, but children not verified => partially verified
                                    -- at least one child either partially verified, satisfied, or unknown
                                    else $9
                                end
                            -- missing direct verification, but (partially) verified directly or through children
                            when (ds.state is not null and ds.state = $9)
                                or (ids.state is not null and (ids.state = $9 or ids.state = $2))
                            then $9
                            -- satisfied
                            when exists (
                                select sr.req_id
                                from DirectlySatisfiedRequirements sr
                                where sr.product_id = r.product_id
                                and sr.req_id = r.id
                            ) then $8
                            -- unknown
                            else $5
                        end
                    -- partially verified
                    when ds.state is not null and (ds.state = $9
                        or (ids.state is not null
                            and (ids.state = $9
                                -- indirectly either satisfied or unknown for non-manual is left besides verified
                                or (ds.state = $2 and ids.state != $2)
                            )
                        )
                    ) then $9
                    -- verified
                    when ds.state is not null
                    and (
                        -- verified leaf
                        (ds.state = $2 and ids.state is null)
                        -- indirectly verified, direct verification is optional in this case
                        -- manual reqs handled above
                        or ids.state = $2
                    ) then $2
                    -- satisfied
                    when ds.state is not null and ds.state = $8
                    then $8
                    -- unknown
                    else $5
                end
            from Requirements r
                left join DirectRequirementVerificationStates ds
                    on r.product_id = ds.product_id
                    and r.id = ds.req_id
                left join IndirectRequirementVerificationStates ids
                    on r.product_id = ids.product_id
                    and r.id = ids.req_id
            where true
            on conflict (
                product_id,
                req_id
            ) do update
            set
                latest_collection = excluded.latest_collection,
                state = excluded.state
            ",
            collection_id,
            req_verified_number,
            req_failed_number,
            req_skipped_number,
            req_unknown_number,
            req_deprecated_number,
            req_excluded_number,
            req_satisfied_number,
            req_partially_verified_number,
            req_draft_number
        )
        .execute(self.connection_mut())
        .await?;

        sqlx::query!(
            "
            delete from RequirementVerificationStates
            where latest_collection < $1
            ",
            collection_id
        )
        .execute(self.connection_mut())
        .await
        .context("Clearing RequirementVerificationStates")?;

        Ok(())
    }

    async fn update_verified_reqs(&mut self) -> Result<(), anyhow::Error> {
        sqlx::query!(
            "
            delete from VerifiedRequirements
            ",
        )
        .execute(self.connection_mut())
        .await
        .context("Clearing VerifiedRequirements")?;

        let req_verified_number = RequirementState::Verified.as_number();

        sqlx::query!(
            "
            insert into VerifiedRequirements (
                product_id,
                req_id
            )
            select
                rs.product_id,
                rs.req_id
            from RequirementVerificationStates rs
            where rs.state == $1
            ",
            req_verified_number
        )
        .execute(self.connection_mut())
        .await?;

        Ok(())
    }

    async fn update_skipped_reqs(&mut self) -> Result<(), anyhow::Error> {
        sqlx::query!(
            "
            delete from SkippedRequirements
            ",
        )
        .execute(self.connection_mut())
        .await
        .context("Clearing SkippedRequirements")?;

        let req_skipped_number = RequirementState::Skipped.as_number();

        sqlx::query!(
            "
            insert into SkippedRequirements (
                product_id,
                req_id
            )
            select
                rs.product_id,
                rs.req_id
            from RequirementVerificationStates rs
            where rs.state == $1
            ",
            req_skipped_number,
        )
        .execute(self.connection_mut())
        .await?;

        Ok(())
    }

    async fn update_satisfied_reqs(&mut self) -> Result<(), anyhow::Error> {
        sqlx::query!(
            "
            delete from SatisfiedRequirements
            ",
        )
        .execute(self.connection_mut())
        .await
        .context("Clearing SatisfiedRequirements")?;

        let req_satisfied_number = RequirementState::Satisfied.as_number();

        sqlx::query!(
            "
            insert into SatisfiedRequirements (
                product_id,
                req_id
            )
            select
                rs.product_id,
                rs.req_id
            from RequirementVerificationStates rs
            where rs.state == $1
            ",
            req_satisfied_number,
        )
        .execute(self.connection_mut())
        .await?;

        Ok(())
    }

    async fn update_unknown_reqs(&mut self) -> Result<(), anyhow::Error> {
        sqlx::query!(
            "
            delete from UnknownRequirements
            ",
        )
        .execute(self.connection_mut())
        .await
        .context("Clearing UnknownRequirements")?;

        let req_unknown_number = RequirementState::Unknown.as_number();

        sqlx::query!(
            "
            insert into UnknownRequirements (
                product_id,
                req_id
            )
            select
                rs.product_id,
                rs.req_id
            from RequirementVerificationStates rs
            where rs.state == $1
            ",
            req_unknown_number,
        )
        .execute(self.connection_mut())
        .await?;

        Ok(())
    }
}
