use crate::ctx::Ctx;
use crate::entity::brp;
use crate::model::ModelManager;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DeriveIntoActiveModel, EntityTrait, IntoActiveModel,
    QueryFilter,
};
use serde::{Deserialize, Serialize};
// region:      --- Brp Types
#[derive(Debug, Serialize)]
pub struct Brp {
    pub id: i64,
    pub name: String,
    pub country_code: String,
}

impl From<brp::Model> for Brp {
    fn from(value: brp::Model) -> Self {
        Self { id: value.id, name: value.name, country_code: value.country_code }
    }
}
#[derive(Deserialize, DeriveIntoActiveModel, Serialize)]
#[sea_orm(active_model = "brp::ActiveModel")]
pub struct BrpForCreate {
    pub name: String,
    pub country_code: String,
}

#[derive(Deserialize, DeriveIntoActiveModel)]
#[sea_orm(active_model = "brp::ActiveModel")]
pub struct BrpForUpdate {
    pub name: Option<String>,
}
// endregion:      --- Brp Types

// region:         --- Brp Controllers

pub struct BrpControllers;

// This will generate the `impl BrpControllers {...}` with the default CRUD functions.

impl BrpControllers {
    pub async fn create(
        ctx: &Ctx,
        mm: &ModelManager,
        brp_c: BrpForCreate,
    ) -> crate::Result<i64> {
        let mut brp = brp_c.into_active_model();
        brp.set(brp::Column::OrgId, ctx.org_id().into());

        let brp = brp.insert(&mm.db().conn).await?;
        Ok(brp.id)
    }
    pub async fn get(ctx: &Ctx, mm: &ModelManager, id: i64) -> crate::Result<Brp> {
        brp::Entity::find_by_id(id)
            .filter(brp::Column::OrgId.eq(ctx.org_id()))
            .one(&mm.db().conn)
            .await?
            .map(Brp::from)
            .ok_or(crate::Error::EntityNotFound { name: "brp", id })
    }
    pub async fn delete(ctx: &Ctx, mm: &ModelManager, id: i64) -> crate::Result<()> {
        let rows = brp::Entity::delete_by_id(id)
            .filter(brp::Column::OrgId.eq(ctx.org_id()))
            .exec(&mm.db().conn)
            .await?
            .rows_affected;
        if rows == 0 {
            Err(crate::Error::EntityNotFound { name: "brp", id })
        } else {
            Ok(())
        }
    }
}

// endregion:         --- Brp Controllers
