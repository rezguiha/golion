use crate::ctx::Ctx;
use crate::entity::asset;
use crate::model::ModelManager;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DeriveIntoActiveModel, DerivePartialModel,
    EntityTrait, IntoActiveModel, QueryFilter,
};
use serde::{Deserialize, Serialize};
// region:      --- Asset Types
#[derive(Debug, Serialize, DerivePartialModel)]
#[sea_orm(entity = "asset::Entity")]
pub struct Asset {
    pub id: i64,
    pub name: String,
    pub country_code: String,
    pub brp_id: i64,
    pub org_id: i64,
}

#[derive(Deserialize, DeriveIntoActiveModel, Serialize)]
#[sea_orm(active_model = "asset::ActiveModel")]
pub struct AssetForCreate {
    pub name: String,
    pub country_code: String,
    pub brp_id: i64,
}

#[derive(Deserialize, DeriveIntoActiveModel)]
#[sea_orm(active_model = "asset::ActiveModel")]
pub struct AssetForUpdate {
    pub name: Option<String>,
}
// endregion:      --- Asset Types

// region:         --- Asset Controllers

pub struct AssetControllers;

impl AssetControllers {
    pub async fn create(
        ctx: &Ctx,
        mm: &ModelManager,
        asset_c: AssetForCreate,
    ) -> crate::Result<i64> {
        let mut asset = asset_c.into_active_model();
        asset.set(asset::Column::OrgId, ctx.org_id().into());
        asset.set(asset::Column::CreatedBy, ctx.user_id().into());

        let asset = asset.insert(&mm.db().conn).await?;
        Ok(asset.id)
    }
    pub async fn get(ctx: &Ctx, mm: &ModelManager, id: i64) -> crate::Result<Asset> {
        asset::Entity::find_by_id(id)
            .filter(asset::Column::OrgId.eq(ctx.org_id()))
            .into_partial_model::<_>()
            .one(&mm.db().conn)
            .await?
            .ok_or(crate::Error::EntityNotFound { name: "asset", id })
    }
    pub async fn delete(ctx: &Ctx, mm: &ModelManager, id: i64) -> crate::Result<()> {
        let rows = asset::Entity::delete_by_id(id)
            .filter(asset::Column::OrgId.eq(ctx.org_id()))
            .exec(&mm.db().conn)
            .await?
            .rows_affected;
        if rows == 0 {
            Err(crate::Error::EntityNotFound { name: "asset", id })
        } else {
            Ok(())
        }
    }
    pub async fn list(ctx: &Ctx, mm: &ModelManager) -> crate::Result<Vec<Asset>> {
        Ok(asset::Entity::find()
            .filter(asset::Column::OrgId.eq(ctx.org_id()))
            .into_partial_model::<_>()
            .all(&mm.db().conn)
            .await?)
    }
}

// endregion:         --- Asset Controllers

// region:         --- Tests

#[cfg(test)]
mod tests {
    use super::{AssetControllers, AssetForCreate};
    use crate::Error;
    use crate::model::test_utils::{COUNTRY, DEMO_ORG_ID, TestEnv, is_not_found};
    use anyhow::Result;
    use serial_test::serial;

    #[tokio::test]
    #[serial]
    async fn create_then_get_returns_asset_scoped_to_ctx_org() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let brp_id = env.create_brp("test_asset_brp").await?;
        let id = env.create_asset("test_create_get", brp_id).await?;

        let asset = AssetControllers::get(&env.ctx, &env.mm, id).await?;

        assert_eq!(asset.id, id);
        assert_eq!(asset.name, "test_create_get");
        assert_eq!(asset.country_code, COUNTRY);
        assert_eq!(asset.brp_id, brp_id);
        assert_eq!(asset.org_id, DEMO_ORG_ID, "org_id must be set from ctx");
        env.teardown().await
    }

    #[tokio::test]
    #[serial]
    async fn get_from_other_org_is_not_found() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let brp_id = env.create_brp("test_asset_brp").await?;
        let id = env.create_asset("test_get_other_org", brp_id).await?;

        let res = AssetControllers::get(&env.other_ctx()?, &env.mm, id).await;

        assert!(is_not_found(&res, "asset", id), "{res:?}");
        env.teardown().await
    }

    #[tokio::test]
    #[serial]
    async fn delete_removes_asset_and_is_not_repeatable() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let brp_id = env.create_brp("test_asset_brp").await?;
        let id = env.create_asset("test_delete", brp_id).await?;

        AssetControllers::delete(&env.ctx, &env.mm, id).await?;

        let get_res = AssetControllers::get(&env.ctx, &env.mm, id).await;
        assert!(is_not_found(&get_res, "asset", id), "{get_res:?}");
        let delete_res = AssetControllers::delete(&env.ctx, &env.mm, id).await;
        assert!(is_not_found(&delete_res, "asset", id), "{delete_res:?}");
        env.teardown().await
    }

    #[tokio::test]
    #[serial]
    async fn delete_from_other_org_is_not_found_and_keeps_asset() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let brp_id = env.create_brp("test_asset_brp").await?;
        let id = env.create_asset("test_delete_other_org", brp_id).await?;

        let res = AssetControllers::delete(&env.other_ctx()?, &env.mm, id).await;

        assert!(is_not_found(&res, "asset", id), "{res:?}");
        let asset = AssetControllers::get(&env.ctx, &env.mm, id).await?;
        assert_eq!(asset.id, id);
        env.teardown().await
    }

    #[tokio::test]
    #[serial]
    async fn list_returns_only_ctx_org_assets() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let brp_id = env.create_brp("test_asset_brp").await?;
        let ids = [
            env.create_asset("test_list_1", brp_id).await?,
            env.create_asset("test_list_2", brp_id).await?,
        ];

        let own = AssetControllers::list(&env.ctx, &env.mm).await?;
        let other = AssetControllers::list(&env.other_ctx()?, &env.mm).await?;

        assert!(own.iter().all(|asset| asset.org_id == DEMO_ORG_ID));
        for id in ids {
            assert!(own.iter().any(|asset| asset.id == id), "missing {id}");
            assert!(other.iter().all(|asset| asset.id != id), "leaked {id}");
        }
        env.teardown().await
    }

    #[tokio::test]
    #[serial]
    async fn create_with_brp_of_other_org_is_rejected() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let brp_id = env.create_brp("test_asset_brp").await?;
        let asset_c = AssetForCreate {
            name: "test_cross_org_brp".to_string(),
            country_code: COUNTRY.to_string(),
            brp_id,
        };
        let res = AssetControllers::create(&env.other_ctx()?, &env.mm, asset_c).await;

        assert!(matches!(res, Err(Error::Conflict(_))), "{res:?}");
        env.teardown().await
    }
}

// endregion:         --- Tests
