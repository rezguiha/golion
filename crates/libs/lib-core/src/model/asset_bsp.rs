use crate::ctx::Ctx;
use crate::entity::{asset_bsp_association, bsp};
use crate::model::ModelManager;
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
    ) -> crate::Result<()> {
        let conn = &mm.db.conn;
        let bsp = bsp::Entity::find_by_id(bsp_id)
            .filter(bsp::Column::OrgId.eq(ctx.org_id()))
            .one(conn)
            .await?
            .ok_or(crate::Error::EntityNotFound { name: "bsp", id: bsp_id })?;
        asset_bsp_association::ActiveModel {
            asset_id: Set(asset_id),
            org_id: Set(bsp.org_id),
            bsp_id: Set(bsp.id),
            country_code: Set(bsp.country_code),
            service_type: Set(bsp.service_type),
            created_by: Set(ctx.user_id()),
            ..Default::default()
        }
        .insert(conn)
        .await?;
        Ok(())
    }

    pub async fn unassign(
        ctx: &Ctx,
        mm: &ModelManager,
        asset_id: i64,
        bsp_id: i64,
    ) -> crate::Result<()> {
        let res = asset_bsp_association::Entity::delete_many()
            .filter(asset_bsp_association::Column::AssetId.eq(asset_id))
            .filter(asset_bsp_association::Column::BspId.eq(bsp_id))
            .filter(asset_bsp_association::Column::OrgId.eq(ctx.org_id()))
            .exec(&mm.db.conn)
            .await?;
        if res.rows_affected == 0 {
            // TODO: better handle this error as what is missing is the association
            // and not the bsp.
            Err(crate::Error::EntityNotFound { name: "bsp", id: bsp_id })
        } else {
            Ok(())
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
    use crate::model::test_utils::{
        COUNTRY, DEMO_ORG_ID, SERVICE_TYPE, TestEnv, is_not_found,
    };
    use anyhow::Result;
    use serial_test::serial;

    const ASSOCIATION: &str = "asset_bsp_association";

    /// One asset and one BSP of the demo org, not yet associated.
    async fn asset_and_bsp(env: &mut TestEnv) -> Result<(i64, i64)> {
        let brp_id = env.create_brp("test_asset_bsp_brp").await?;
        let asset_id = env.create_asset("test_asset_bsp_asset", brp_id).await?;
        let bsp_id = env.create_bsp("test_asset_bsp_bsp").await?;
        Ok((asset_id, bsp_id))
    }

    #[tokio::test]
    #[serial]
    async fn assign_then_get_copies_market_from_bsp() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let (asset_id, bsp_id) = asset_and_bsp(&mut env).await?;

        AssetBspControllers::assign(&env.ctx, &env.mm, asset_id, bsp_id).await?;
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

        let res =
            AssetBspControllers::assign(&env.other_ctx()?, &env.mm, asset_id, bsp_id)
                .await;

        assert!(is_not_found(&res, "bsp", bsp_id), "{res:?}");
        env.teardown().await
    }

    #[tokio::test]
    #[serial]
    async fn get_from_other_org_is_not_found() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let (asset_id, bsp_id) = asset_and_bsp(&mut env).await?;
        AssetBspControllers::assign(&env.ctx, &env.mm, asset_id, bsp_id).await?;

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
        AssetBspControllers::assign(&env.ctx, &env.mm, asset_id, bsp_id).await?;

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
        AssetBspControllers::assign(&env.ctx, &env.mm, asset_id, bsp_id).await?;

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
        let brp_id = env.create_brp("test_asset_bsp_brp_2").await?;
        let other_asset_id = env.create_asset("test_asset_bsp_asset_2", brp_id).await?;
        let other_bsp_id = env.create_bsp("test_asset_bsp_bsp_2").await?;
        AssetBspControllers::assign(&env.ctx, &env.mm, asset_id, bsp_id).await?;
        AssetBspControllers::assign(&env.ctx, &env.mm, other_asset_id, other_bsp_id)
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
}

// endregion:         --- Tests
