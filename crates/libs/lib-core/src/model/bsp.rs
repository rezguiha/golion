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
        bsp.set(bsp::Column::CreatedBy, ctx.user_id().into());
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

// region:         --- Tests

#[cfg(test)]
mod tests {
    use super::BspControllers;
    use crate::model::test_utils::{COUNTRY, SERVICE_TYPE, TestEnv, is_not_found};
    use anyhow::Result;
    use serial_test::serial;

    #[tokio::test]
    #[serial]
    async fn create_then_get_returns_bsp() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let id = env.create_bsp("test_bsp_create_get").await?;

        let bsp = BspControllers::get(&env.ctx, &env.mm, id).await?;

        assert_eq!(bsp.id, id);
        assert_eq!(bsp.name, "test_bsp_create_get");
        assert_eq!(bsp.country_code, COUNTRY);
        assert_eq!(bsp.service_type, SERVICE_TYPE);
        env.teardown().await
    }

    #[tokio::test]
    #[serial]
    async fn get_from_other_org_is_not_found() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let id = env.create_bsp("test_bsp_get_other_org").await?;

        let res = BspControllers::get(&env.other_ctx()?, &env.mm, id).await;

        assert!(is_not_found(&res, "bsp", id), "{res:?}");
        env.teardown().await
    }

    #[tokio::test]
    #[serial]
    async fn delete_removes_bsp_and_is_not_repeatable() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let id = env.create_bsp("test_bsp_delete").await?;

        BspControllers::delete(&env.ctx, &env.mm, id).await?;

        let get_res = BspControllers::get(&env.ctx, &env.mm, id).await;
        assert!(is_not_found(&get_res, "bsp", id), "{get_res:?}");
        let delete_res = BspControllers::delete(&env.ctx, &env.mm, id).await;
        assert!(is_not_found(&delete_res, "bsp", id), "{delete_res:?}");
        env.teardown().await
    }

    #[tokio::test]
    #[serial]
    async fn delete_from_other_org_is_not_found_and_keeps_bsp() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let id = env.create_bsp("test_bsp_delete_other_org").await?;

        let res = BspControllers::delete(&env.other_ctx()?, &env.mm, id).await;

        assert!(is_not_found(&res, "bsp", id), "{res:?}");
        let bsp = BspControllers::get(&env.ctx, &env.mm, id).await?;
        assert_eq!(bsp.id, id);
        env.teardown().await
    }

    #[tokio::test]
    #[serial]
    async fn list_returns_only_ctx_org_bsps() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let ids = [
            env.create_bsp("test_bsp_list_1").await?,
            env.create_bsp("test_bsp_list_2").await?,
        ];

        let own = BspControllers::list(&env.ctx, &env.mm).await?;
        let other = BspControllers::list(&env.other_ctx()?, &env.mm).await?;

        for id in ids {
            assert!(own.iter().any(|bsp| bsp.id == id), "missing {id}");
            assert!(other.iter().all(|bsp| bsp.id != id), "leaked {id}");
        }
        env.teardown().await
    }
}

// endregion:         --- Tests
