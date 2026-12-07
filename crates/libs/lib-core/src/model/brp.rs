use crate::ctx::Ctx;
use crate::entity::brp;
use crate::model::ModelManager;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DeriveIntoActiveModel, DerivePartialModel,
    EntityTrait, IntoActiveModel, QueryFilter,
};
use serde::{Deserialize, Serialize};
// region:      --- Brp Types
#[derive(Debug, Serialize, DerivePartialModel)]
#[sea_orm(entity = "brp::Entity")]
pub struct Brp {
    pub id: i64,
    pub name: String,
    pub country_code: String,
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

impl BrpControllers {
    pub async fn create(
        ctx: &Ctx,
        mm: &ModelManager,
        brp_c: BrpForCreate,
    ) -> crate::Result<i64> {
        let mut brp = brp_c.into_active_model();
        brp.set(brp::Column::OrgId, ctx.org_id().into());
        brp.set(brp::Column::CreatedBy, ctx.user_id().into());
        let brp = brp.insert(&mm.db().conn).await?;
        Ok(brp.id)
    }
    pub async fn get(ctx: &Ctx, mm: &ModelManager, id: i64) -> crate::Result<Brp> {
        brp::Entity::find_by_id(id)
            .filter(brp::Column::OrgId.eq(ctx.org_id()))
            .into_partial_model::<_>()
            .one(&mm.db().conn)
            .await?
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
    pub async fn list(ctx: &Ctx, mm: &ModelManager) -> crate::Result<Vec<Brp>> {
        Ok(brp::Entity::find()
            .filter(brp::Column::OrgId.eq(ctx.org_id()))
            .into_partial_model::<_>()
            .all(&mm.db().conn)
            .await?)
    }
}

// endregion:         --- Brp Controllers

// region:         --- Tests

#[cfg(test)]
mod tests {
    use super::BrpControllers;
    use crate::model::test_utils::{COUNTRY, TestEnv, is_not_found};
    use anyhow::Result;
    use serial_test::serial;

    #[tokio::test]
    #[serial]
    async fn create_then_get_returns_brp() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let id = env.create_brp("test_brp_create_get").await?;

        let brp = BrpControllers::get(&env.ctx, &env.mm, id).await?;

        assert_eq!(brp.id, id);
        assert_eq!(brp.name, "test_brp_create_get");
        assert_eq!(brp.country_code, COUNTRY);
        env.teardown().await
    }

    #[tokio::test]
    #[serial]
    async fn get_from_other_org_is_not_found() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let id = env.create_brp("test_brp_get_other_org").await?;

        let res = BrpControllers::get(&env.other_ctx()?, &env.mm, id).await;

        assert!(is_not_found(&res, "brp", id), "{res:?}");
        env.teardown().await
    }

    #[tokio::test]
    #[serial]
    async fn delete_removes_brp_and_is_not_repeatable() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let id = env.create_brp("test_brp_delete").await?;

        BrpControllers::delete(&env.ctx, &env.mm, id).await?;

        let get_res = BrpControllers::get(&env.ctx, &env.mm, id).await;
        assert!(is_not_found(&get_res, "brp", id), "{get_res:?}");
        let delete_res = BrpControllers::delete(&env.ctx, &env.mm, id).await;
        assert!(is_not_found(&delete_res, "brp", id), "{delete_res:?}");
        env.teardown().await
    }

    #[tokio::test]
    #[serial]
    async fn delete_from_other_org_is_not_found_and_keeps_brp() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let id = env.create_brp("test_brp_delete_other_org").await?;

        let res = BrpControllers::delete(&env.other_ctx()?, &env.mm, id).await;

        assert!(is_not_found(&res, "brp", id), "{res:?}");
        let brp = BrpControllers::get(&env.ctx, &env.mm, id).await?;
        assert_eq!(brp.id, id);
        env.teardown().await
    }

    #[tokio::test]
    #[serial]
    async fn list_returns_only_ctx_org_brps() -> Result<()> {
        let mut env = TestEnv::new().await?;
        let ids = [
            env.create_brp("test_brp_list_1").await?,
            env.create_brp("test_brp_list_2").await?,
        ];

        let own = BrpControllers::list(&env.ctx, &env.mm).await?;
        let other = BrpControllers::list(&env.other_ctx()?, &env.mm).await?;

        for id in ids {
            assert!(own.iter().any(|brp| brp.id == id), "missing {id}");
            assert!(other.iter().all(|brp| brp.id != id), "leaked {id}");
        }
        env.teardown().await
    }
}

// endregion:         --- Tests
