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

// This will generate the `impl AssetControllers {...}` with the default CRUD functions.

impl AssetControllers {
    pub async fn create(
        ctx: &Ctx,
        mm: &ModelManager,
        asset_c: AssetForCreate,
    ) -> crate::Result<i64> {
        let mut asset = asset_c.into_active_model();
        asset.set(asset::Column::OrgId, ctx.org_id().into());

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
