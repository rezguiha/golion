use crate::ctx::Ctx;
use crate::entity::bsp;
use crate::entity::sea_orm_active_enums::AncillaryServiceType;
use crate::model::ModelManager;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DeriveIntoActiveModel, DerivePartialModel,
    EntityTrait, IntoActiveModel, QueryFilter,
};
use serde::{Deserialize, Serialize};
// region:      --- Bsp Types

#[derive(Debug, Serialize, DerivePartialModel)]
#[sea_orm(entity = "bsp::Entity")]
pub struct Bsp {
    pub id: i64,
    pub name: String,
    pub country_code: String,
    pub service_type: AncillaryServiceType,
}
#[derive(Deserialize, DeriveIntoActiveModel, Serialize)]
#[sea_orm(active_model = "bsp::ActiveModel")]
pub struct BspForCreate {
    pub name: String,
    pub country_code: String,
    pub service_type: AncillaryServiceType,
}

#[derive(Deserialize, DeriveIntoActiveModel)]
#[sea_orm(active_model = "bsp::ActiveModel")]
pub struct BspForUpdate {
    pub name: Option<String>,
}
// endregion:      --- Bsp Types

// region:         --- Bsp Controllers

pub struct BspControllers;

impl BspControllers {
    pub async fn create(
        ctx: &Ctx,
        mm: &ModelManager,
        bsp_c: BspForCreate,
    ) -> crate::Result<i64> {
        let mut bsp = bsp_c.into_active_model();
        bsp.set(bsp::Column::OrgId, ctx.org_id().into());

        let bsp = bsp.insert(&mm.db().conn).await?;
        Ok(bsp.id)
    }
    pub async fn get(ctx: &Ctx, mm: &ModelManager, id: i64) -> crate::Result<Bsp> {
        bsp::Entity::find_by_id(id)
            .filter(bsp::Column::OrgId.eq(ctx.org_id()))
            .into_partial_model::<_>()
            .one(&mm.db().conn)
            .await?
            .ok_or(crate::Error::EntityNotFound { name: "bsp", id })
    }
    pub async fn delete(ctx: &Ctx, mm: &ModelManager, id: i64) -> crate::Result<()> {
        let rows = bsp::Entity::delete_by_id(id)
            .filter(bsp::Column::OrgId.eq(ctx.org_id()))
            .exec(&mm.db().conn)
            .await?
            .rows_affected;
        if rows == 0 {
            Err(crate::Error::EntityNotFound { name: "bsp", id })
        } else {
            Ok(())
        }
    }
    pub async fn list(ctx: &Ctx, mm: &ModelManager) -> crate::Result<Vec<Bsp>> {
        Ok(bsp::Entity::find()
            .filter(bsp::Column::OrgId.eq(ctx.org_id()))
            .into_partial_model::<_>()
            .all(&mm.db().conn)
            .await?)
    }
}

// endregion:         --- Bsp Controllers
