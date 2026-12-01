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
