use crate::ctx::Ctx;
use crate::entity::{asset_bsp_association, bsp};
use crate::model::ModelManager;
use chrono::{DateTime, FixedOffset, Utc};

use sea_orm::IntoActiveModel;
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, EntityTrait, QueryFilter,
};

// region:      --- Controllers
pub struct AssetBspControllers;

impl AssetBspControllers {
    pub async fn assign(
        ctx: &Ctx,
        mm: &ModelManager,
        asset_id: i64,
        bsp_id: i64,
        valid_from: DateTime<FixedOffset>,
        valid_to: Option<DateTime<FixedOffset>>,
    ) -> crate::Result<i64> {
        let conn = &mm.db.conn;
        let bsp = bsp::Entity::find_by_id(bsp_id)
            .filter(bsp::Column::OrgId.eq(ctx.org_id()))
            .one(conn)
            .await?
            .ok_or(crate::Error::EntityNotFound { name: "bsp", id: bsp_id })?;
        let association = asset_bsp_association::ActiveModel {
            asset_id: Set(asset_id),
            org_id: Set(bsp.org_id),
            bsp_id: Set(bsp.id),
            country_code: Set(bsp.country_code),
            service_type: Set(bsp.service_type),
            created_by: Set(ctx.user_id()),
            valid_from: Set(valid_from),
            valid_to: Set(valid_to),
            ..Default::default()
        };

        let association = association.insert(conn).await?;
        Ok(association.id)
    }

    pub async fn unassign(
        ctx: &Ctx,
        mm: &ModelManager,
        asset_id: i64,
        bsp_id: i64,
    ) -> crate::Result<()> {
        let mut associations = asset_bsp_association::Entity::find()
            .filter(asset_bsp_association::Column::AssetId.eq(asset_id))
            .filter(asset_bsp_association::Column::BspId.eq(bsp_id))
            .filter(asset_bsp_association::Column::OrgId.eq(ctx.org_id()))
            .filter(asset_bsp_association::Column::ClosedAt.is_null())
            .all(&mm.db.conn)
            .await?;

        match associations.len() {
            // TODO: better handle this error as what is missing is the association
            // and not the bsp.
            0 => Err(crate::Error::EntityNotFound { name: "bsp", id: bsp_id }),
            1 => {
                let association = associations.remove(0);
                let closed_at: DateTime<FixedOffset> = Utc::now().into();
                // Keep valid_to if non null and already passed.
                // Make now as end of validation.
                let new_valid_to = match association.valid_to {
                    Some(dt) => match dt {
                        t if t > closed_at => Some(closed_at),
                        _ => None,
                    },
                    None => Some(closed_at),
                };

                let mut association = association.into_active_model();
                // Set close time and user.
                association.closed_at = Set(Some(closed_at));
                association.closed_by = Set(Some(ctx.user_id()));
                // Set end of validity.
                if let Some(valid_to) = new_valid_to {
                    association.valid_to = Set(Some(valid_to));
                }
                association.update(&mm.db.conn).await?;
                Ok(())
            }
            l => Err(crate::Error::DuplicateEntity {
                name: "asset_bsp_association",
                nb_elements: l,
            }),
        }
    }

    pub async fn list_asset_associations(
        ctx: &Ctx,
        mm: &ModelManager,
        bsp_id: i64,
    ) -> crate::Result<Vec<asset_bsp_association::Model>> {
        let associations = asset_bsp_association::Entity::find()
            .filter(asset_bsp_association::Column::BspId.eq(bsp_id))
            .filter(asset_bsp_association::Column::OrgId.eq(ctx.org_id()))
            .filter(asset_bsp_association::Column::ClosedAt.is_null())
            .all(&mm.db.conn)
            .await?;
        Ok(associations)
    }

    pub async fn get(
        ctx: &Ctx,
        mm: &ModelManager,
        asset_id: i64,
        bsp_id: i64,
    ) -> crate::Result<asset_bsp_association::Model> {
        asset_bsp_association::Entity::find()
            .filter(asset_bsp_association::Column::AssetId.eq(asset_id))
            .filter(asset_bsp_association::Column::BspId.eq(bsp_id))
            .filter(asset_bsp_association::Column::OrgId.eq(ctx.org_id()))
            .filter(asset_bsp_association::Column::ClosedAt.is_null())
            .one(&mm.db.conn)
            .await?
            .ok_or(crate::Error::EntityNotFound {
                name: "asset_bsp_association",
                id: asset_id,
            })
    }
}
// end

// region:         --- Tests

#[cfg(test)]
mod tests {
    use super::AssetBspControllers;
    use crate::Error;
    use crate::entity::asset_bsp_association;
    use crate::entity::sea_orm_active_enums::AncillaryServiceType;
    use crate::model::test_utils::{
        COUNTRY, DEMO_ORG_ID, SERVICE_TYPE, TestEnv, day, is_not_found, violates,
    };
    use anyhow::Result;
    use chrono::Utc;
    use sea_orm::{ActiveModelTrait, ActiveValue::Set, EntityTrait, IntoActiveModel};
    use serial_test::serial;

    const ASSOCIATION: &str = "asset_bsp_association";
    const NO_OVERLAP: &str = "asset_bsp_association_no_overlapping_validity";
    const VALIDITY_CHECK: &str = "asset_bsp_association_validity_coherence_check";
    const CLOSE_CHECK: &str = "asset_bsp_association_close_coherence_check";

    /// One asset and one BSP of the demo org, not yet associated.
    async fn asset_and_bsp(env: &mut TestEnv) -> Result<(i64, i64)> {
        let asset_id = env.create_asset("test_asset_bsp_asset").await?;
        let bsp_id = env.create_bsp("test_asset_bsp_bsp").await?;
        Ok((asset_id, bsp_id))
    }
    #[tokio::test]
    #[serial]
    async fn assign_then_get_copies_market_from_bsp() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let (asset_id, bsp_id) = asset_and_bsp(&mut env).await?;

        let (valid_from, valid_to) = (day(0), Some(day(10)));
        AssetBspControllers::assign(
            &env.ctx, &env.mm, asset_id, bsp_id, valid_from, valid_to,
        )
        .await?;
        let assoc = AssetBspControllers::get(&env.ctx, &env.mm, asset_id, bsp_id).await?;

        assert_eq!(assoc.asset_id, asset_id);
        assert_eq!(assoc.bsp_id, bsp_id);
        assert_eq!(assoc.org_id, DEMO_ORG_ID);
        assert_eq!(assoc.country_code, COUNTRY);
        assert_eq!(assoc.service_type, SERVICE_TYPE);
        env.teardown().await
    }

    #[tokio::test]
    #[serial]
    async fn assign_bsp_of_other_org_is_not_found() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let (asset_id, bsp_id) = asset_and_bsp(&mut env).await?;
        let (valid_from, valid_to) = (day(0), Some(day(10)));
        let res = AssetBspControllers::assign(
            &env.other_ctx()?,
            &env.mm,
            asset_id,
            bsp_id,
            valid_from,
            valid_to,
        )
        .await;

        assert!(is_not_found(&res, "bsp", bsp_id), "{res:?}");
        env.teardown().await
    }

    #[tokio::test]
    #[serial]
    async fn get_from_other_org_is_not_found() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let (asset_id, bsp_id) = asset_and_bsp(&mut env).await?;
        let (valid_from, valid_to) = (day(0), Some(day(10)));
        AssetBspControllers::assign(
            &env.ctx, &env.mm, asset_id, bsp_id, valid_from, valid_to,
        )
        .await?;

        let res =
            AssetBspControllers::get(&env.other_ctx()?, &env.mm, asset_id, bsp_id).await;

        assert!(is_not_found(&res, ASSOCIATION, asset_id), "{res:?}");
        env.teardown().await
    }

    #[tokio::test]
    #[serial]
    async fn unassign_removes_association_and_is_not_repeatable() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let (asset_id, bsp_id) = asset_and_bsp(&mut env).await?;
        // `unassign` ends the period at now, so it must have started already
        // (a `day()` start would end before it begins).
        let (valid_from, valid_to) = (Utc::now().fixed_offset(), None);
        AssetBspControllers::assign(
            &env.ctx, &env.mm, asset_id, bsp_id, valid_from, valid_to,
        )
        .await?;

        AssetBspControllers::unassign(&env.ctx, &env.mm, asset_id, bsp_id).await?;

        let get_res = AssetBspControllers::get(&env.ctx, &env.mm, asset_id, bsp_id).await;
        assert!(is_not_found(&get_res, ASSOCIATION, asset_id), "{get_res:?}");
        // Entity name not asserted: it is a known TODO in `unassign`.
        let again =
            AssetBspControllers::unassign(&env.ctx, &env.mm, asset_id, bsp_id).await;
        assert!(matches!(again, Err(Error::EntityNotFound { .. })), "{again:?}");
        env.teardown().await
    }

    #[tokio::test]
    #[serial]
    async fn unassign_from_other_org_is_not_found_and_keeps_association() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let (asset_id, bsp_id) = asset_and_bsp(&mut env).await?;
        let (valid_from, valid_to) = (day(0), Some(day(10)));
        AssetBspControllers::assign(
            &env.ctx, &env.mm, asset_id, bsp_id, valid_from, valid_to,
        )
        .await?;

        let res =
            AssetBspControllers::unassign(&env.other_ctx()?, &env.mm, asset_id, bsp_id)
                .await;

        assert!(matches!(res, Err(Error::EntityNotFound { .. })), "{res:?}");
        AssetBspControllers::get(&env.ctx, &env.mm, asset_id, bsp_id).await?;
        env.teardown().await
    }

    #[tokio::test]
    #[serial]
    async fn list_asset_associations_is_scoped_to_bsp_and_org() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let (asset_id, bsp_id) = asset_and_bsp(&mut env).await?;
        let other_asset_id = env.create_asset("test_asset_bsp_asset_2").await?;
        let other_bsp_id = env.create_bsp("test_asset_bsp_bsp_2").await?;
        let (valid_from, valid_to) = (day(0), Some(day(10)));
        AssetBspControllers::assign(
            &env.ctx, &env.mm, asset_id, bsp_id, valid_from, valid_to,
        )
        .await?;
        AssetBspControllers::assign(
            &env.ctx,
            &env.mm,
            other_asset_id,
            other_bsp_id,
            valid_from,
            valid_to,
        )
        .await?;

        let own = AssetBspControllers::list_asset_associations(&env.ctx, &env.mm, bsp_id)
            .await?;
        let other = AssetBspControllers::list_asset_associations(
            &env.other_ctx()?,
            &env.mm,
            bsp_id,
        )
        .await?;

        let asset_ids: Vec<i64> = own.iter().map(|assoc| assoc.asset_id).collect();
        assert_eq!(asset_ids, [asset_id]);
        assert!(other.is_empty(), "{other:?}");
        env.teardown().await
    }

    // region:      --- Validity period constraints

    #[tokio::test]
    #[serial]
    async fn overlapping_period_for_same_asset_is_rejected() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let (asset_id, bsp_id) = asset_and_bsp(&mut env).await?;
        let other_bsp_id = env.create_bsp("test_asset_bsp_bsp_2").await?;
        AssetBspControllers::assign(
            &env.ctx,
            &env.mm,
            asset_id,
            bsp_id,
            day(0),
            Some(day(10)),
        )
        .await?;

        // Overlap is rejected even with another BSP: the constraint is per
        // asset and service, and both BSPs serve `SERVICE_TYPE`.
        let res = AssetBspControllers::assign(
            &env.ctx,
            &env.mm,
            asset_id,
            other_bsp_id,
            day(5),
            Some(day(15)),
        )
        .await;

        assert!(violates(&res, NO_OVERLAP), "{res:?}");
        env.teardown().await
    }

    #[tokio::test]
    #[serial]
    async fn overlapping_periods_on_different_services_are_accepted() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let (asset_id, fcr_bsp_id) = asset_and_bsp(&mut env).await?;
        let afrr_free_bsp_id = env
            .create_bsp_for(
                "test_asset_bsp_bsp_afrr_free",
                AncillaryServiceType::AfrrFree,
            )
            .await?;

        // One BSP per service at a time: an FCR and an aFRR-free BSP may
        // overlap on the same asset.
        AssetBspControllers::assign(
            &env.ctx,
            &env.mm,
            asset_id,
            fcr_bsp_id,
            day(0),
            Some(day(10)),
        )
        .await?;
        AssetBspControllers::assign(
            &env.ctx,
            &env.mm,
            asset_id,
            afrr_free_bsp_id,
            day(5),
            Some(day(15)),
        )
        .await?;

        let afrr_free =
            AssetBspControllers::get(&env.ctx, &env.mm, asset_id, afrr_free_bsp_id)
                .await?;
        assert_eq!(afrr_free.service_type, AncillaryServiceType::AfrrFree);
        env.teardown().await
    }

    #[tokio::test]
    #[serial]
    async fn open_ended_period_blocks_any_later_period() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let (asset_id, bsp_id) = asset_and_bsp(&mut env).await?;
        AssetBspControllers::assign(&env.ctx, &env.mm, asset_id, bsp_id, day(0), None)
            .await?;

        let res = AssetBspControllers::assign(
            &env.ctx,
            &env.mm,
            asset_id,
            bsp_id,
            day(1000),
            Some(day(1010)),
        )
        .await;

        assert!(violates(&res, NO_OVERLAP), "{res:?}");
        env.teardown().await
    }

    #[tokio::test]
    #[serial]
    async fn adjacent_periods_for_same_asset_are_accepted() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let (asset_id, bsp_id) = asset_and_bsp(&mut env).await?;
        let other_bsp_id = env.create_bsp("test_asset_bsp_bsp_2").await?;

        // tstzrange is half-open [valid_from, valid_to): day(10) belongs to the
        // second period only.
        AssetBspControllers::assign(
            &env.ctx,
            &env.mm,
            asset_id,
            bsp_id,
            day(0),
            Some(day(10)),
        )
        .await?;
        AssetBspControllers::assign(
            &env.ctx,
            &env.mm,
            asset_id,
            other_bsp_id,
            day(10),
            None,
        )
        .await?;

        env.teardown().await
    }

    #[tokio::test]
    #[serial]
    async fn same_period_on_different_assets_is_accepted() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let (asset_id, bsp_id) = asset_and_bsp(&mut env).await?;
        let other_asset_id = env.create_asset("test_asset_bsp_asset_2").await?;

        for id in [asset_id, other_asset_id] {
            AssetBspControllers::assign(
                &env.ctx,
                &env.mm,
                id,
                bsp_id,
                day(0),
                Some(day(10)),
            )
            .await?;
        }

        env.teardown().await
    }

    #[tokio::test]
    #[serial]
    async fn reassign_after_unassign_is_accepted() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let (asset_id, bsp_id) = asset_and_bsp(&mut env).await?;
        let first = AssetBspControllers::assign(
            &env.ctx,
            &env.mm,
            asset_id,
            bsp_id,
            Utc::now().into(),
            None,
        )
        .await?;
        AssetBspControllers::unassign(&env.ctx, &env.mm, asset_id, bsp_id).await?;

        // The closed period ends at its closing time, so a period starting now
        // does not overlap it.
        let second = AssetBspControllers::assign(
            &env.ctx,
            &env.mm,
            asset_id,
            bsp_id,
            Utc::now().into(),
            None,
        )
        .await?;

        let current =
            AssetBspControllers::get(&env.ctx, &env.mm, asset_id, bsp_id).await?;
        assert_eq!(current.id, second);
        assert_ne!(first, second);
        env.teardown().await
    }

    #[tokio::test]
    #[serial]
    async fn period_must_end_after_it_starts() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let (asset_id, bsp_id) = asset_and_bsp(&mut env).await?;

        for valid_to in [day(0), day(-1)] {
            let res = AssetBspControllers::assign(
                &env.ctx,
                &env.mm,
                asset_id,
                bsp_id,
                day(0),
                Some(valid_to),
            )
            .await;
            assert!(violates(&res, VALIDITY_CHECK), "{valid_to}: {res:?}");
        }

        env.teardown().await
    }

    #[tokio::test]
    #[serial]
    async fn closing_requires_both_closed_at_and_closed_by() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let (asset_id, bsp_id) = asset_and_bsp(&mut env).await?;
        let id = AssetBspControllers::assign(
            &env.ctx,
            &env.mm,
            asset_id,
            bsp_id,
            day(0),
            Some(day(10)),
        )
        .await?;
        let row = asset_bsp_association::Entity::find_by_id(id)
            .one(&env.mm.db().conn)
            .await?
            .ok_or_else(|| anyhow::anyhow!("association {id} not inserted"))?;

        // Bypass `unassign`, which always sets both, to reach the CHECK.
        let mut half_closed = row.into_active_model();
        half_closed.closed_at = Set(Some(Utc::now().into()));
        let res = half_closed.update(&env.mm.db().conn).await.map_err(Error::from);

        assert!(violates(&res, CLOSE_CHECK), "{res:?}");
        env.teardown().await
    }

    // endregion:   --- Validity period constraints
}

// endregion:         --- Tests
