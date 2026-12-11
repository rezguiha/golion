use crate::ctx::Ctx;
use crate::entity::{asset_brp_association, brp};
use crate::model::ModelManager;
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, EntityTrait, QueryFilter,
};

// region:      --- Controllers
pub struct AssetBrpControllers;

impl AssetBrpControllers {
    pub async fn assign(
        ctx: &Ctx,
        mm: &ModelManager,
        asset_id: i64,
        brp_id: i64,
    ) -> crate::Result<()> {
        let conn = &mm.db.conn;
        let brp = brp::Entity::find_by_id(brp_id)
            .filter(brp::Column::OrgId.eq(ctx.org_id()))
            .one(conn)
            .await?
            .ok_or(crate::Error::EntityNotFound { name: "brp", id: brp_id })?;
        asset_brp_association::ActiveModel {
            asset_id: Set(asset_id),
            org_id: Set(brp.org_id),
            brp_id: Set(brp.id),
            country_code: Set(brp.country_code),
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
        brp_id: i64,
    ) -> crate::Result<()> {
        let res = asset_brp_association::Entity::delete_many()
            .filter(asset_brp_association::Column::AssetId.eq(asset_id))
            .filter(asset_brp_association::Column::BrpId.eq(brp_id))
            .filter(asset_brp_association::Column::OrgId.eq(ctx.org_id()))
            .exec(&mm.db.conn)
            .await?;
        if res.rows_affected == 0 {
            // TODO: better handle this error as what is missing is the association
            // and not the brp.
            Err(crate::Error::EntityNotFound { name: "brp", id: brp_id })
        } else {
            Ok(())
        }
    }

    pub async fn list_asset_associations(
        ctx: &Ctx,
        mm: &ModelManager,
        brp_id: i64,
    ) -> crate::Result<Vec<asset_brp_association::Model>> {
        let associations = asset_brp_association::Entity::find()
            .filter(asset_brp_association::Column::BrpId.eq(brp_id))
            .filter(asset_brp_association::Column::OrgId.eq(ctx.org_id()))
            .all(&mm.db.conn)
            .await?;
        Ok(associations)
    }

    pub async fn get(
        ctx: &Ctx,
        mm: &ModelManager,
        asset_id: i64,
        brp_id: i64,
    ) -> crate::Result<asset_brp_association::Model> {
        asset_brp_association::Entity::find()
            .filter(asset_brp_association::Column::AssetId.eq(asset_id))
            .filter(asset_brp_association::Column::BrpId.eq(brp_id))
            .filter(asset_brp_association::Column::OrgId.eq(ctx.org_id()))
            .one(&mm.db.conn)
            .await?
            .ok_or(crate::Error::EntityNotFound {
                name: "asset_brp_association",
                id: asset_id,
            })
    }
}
// end

// region:         --- Tests

#[cfg(test)]
mod tests {
    use super::AssetBrpControllers;
    use crate::Error;
    use crate::model::test_utils::{COUNTRY, DEMO_ORG_ID, TestEnv, is_not_found};
    use anyhow::Result;
    use serial_test::serial;

    const ASSOCIATION: &str = "asset_brp_association";

    /// One asset and one BRP of the demo org, not yet associated.
    async fn asset_and_brp(env: &mut TestEnv) -> Result<(i64, i64)> {
        let asset_id = env.create_asset("test_asset_brp_asset").await?;
        let brp_id = env.create_brp("test_asset_brp_brp").await?;
        Ok((asset_id, brp_id))
    }

    #[tokio::test]
    #[serial]
    async fn assign_then_get_copies_country_from_brp() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let (asset_id, brp_id) = asset_and_brp(&mut env).await?;

        AssetBrpControllers::assign(&env.ctx, &env.mm, asset_id, brp_id).await?;
        let assoc = AssetBrpControllers::get(&env.ctx, &env.mm, asset_id, brp_id).await?;

        assert_eq!(assoc.asset_id, asset_id);
        assert_eq!(assoc.brp_id, brp_id);
        assert_eq!(assoc.org_id, DEMO_ORG_ID);
        assert_eq!(assoc.country_code, COUNTRY);
        env.teardown().await
    }

    #[tokio::test]
    #[serial]
    async fn assign_brp_of_other_org_is_not_found() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let (asset_id, brp_id) = asset_and_brp(&mut env).await?;

        let res =
            AssetBrpControllers::assign(&env.other_ctx()?, &env.mm, asset_id, brp_id)
                .await;

        assert!(is_not_found(&res, "brp", brp_id), "{res:?}");
        env.teardown().await
    }

    #[tokio::test]
    #[serial]
    async fn get_from_other_org_is_not_found() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let (asset_id, brp_id) = asset_and_brp(&mut env).await?;
        AssetBrpControllers::assign(&env.ctx, &env.mm, asset_id, brp_id).await?;

        let res =
            AssetBrpControllers::get(&env.other_ctx()?, &env.mm, asset_id, brp_id).await;

        assert!(is_not_found(&res, ASSOCIATION, asset_id), "{res:?}");
        env.teardown().await
    }

    #[tokio::test]
    #[serial]
    async fn unassign_removes_association_and_is_not_repeatable() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let (asset_id, brp_id) = asset_and_brp(&mut env).await?;
        AssetBrpControllers::assign(&env.ctx, &env.mm, asset_id, brp_id).await?;

        AssetBrpControllers::unassign(&env.ctx, &env.mm, asset_id, brp_id).await?;

        let get_res = AssetBrpControllers::get(&env.ctx, &env.mm, asset_id, brp_id).await;
        assert!(is_not_found(&get_res, ASSOCIATION, asset_id), "{get_res:?}");
        // Entity name not asserted: it is a known TODO in `unassign`.
        let again =
            AssetBrpControllers::unassign(&env.ctx, &env.mm, asset_id, brp_id).await;
        assert!(matches!(again, Err(Error::EntityNotFound { .. })), "{again:?}");
        env.teardown().await
    }

    #[tokio::test]
    #[serial]
    async fn unassign_from_other_org_is_not_found_and_keeps_association() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let (asset_id, brp_id) = asset_and_brp(&mut env).await?;
        AssetBrpControllers::assign(&env.ctx, &env.mm, asset_id, brp_id).await?;

        let res =
            AssetBrpControllers::unassign(&env.other_ctx()?, &env.mm, asset_id, brp_id)
                .await;

        assert!(matches!(res, Err(Error::EntityNotFound { .. })), "{res:?}");
        AssetBrpControllers::get(&env.ctx, &env.mm, asset_id, brp_id).await?;
        env.teardown().await
    }

    #[tokio::test]
    #[serial]
    async fn list_asset_associations_is_scoped_to_brp_and_org() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let (asset_id, brp_id) = asset_and_brp(&mut env).await?;
        let other_asset_id = env.create_asset("test_asset_brp_asset_2").await?;
        let other_brp_id = env.create_brp("test_asset_brp_brp_2").await?;
        AssetBrpControllers::assign(&env.ctx, &env.mm, asset_id, brp_id).await?;
        AssetBrpControllers::assign(&env.ctx, &env.mm, other_asset_id, other_brp_id)
            .await?;

        let own = AssetBrpControllers::list_asset_associations(&env.ctx, &env.mm, brp_id)
            .await?;
        let other = AssetBrpControllers::list_asset_associations(
            &env.other_ctx()?,
            &env.mm,
            brp_id,
        )
        .await?;

        let asset_ids: Vec<i64> = own.iter().map(|assoc| assoc.asset_id).collect();
        assert_eq!(asset_ids, [asset_id]);
        assert!(other.is_empty(), "{other:?}");
        env.teardown().await
    }
}

// endregion:         --- Tests
