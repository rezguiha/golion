/// Shared fixtures for the model database unit tests.
/// The tests are run also serially to avoid tests running in
/// parallel affecting others as they share same db.
use crate::Error;
use crate::ctx::Ctx;
use crate::entity::asset_brp_association;
use crate::entity::sea_orm_active_enums::AncillaryServiceType;
use crate::model::ModelManager;
use crate::model::asset::{AssetControllers, AssetForCreate};
use crate::model::brp::{BrpControllers, BrpForCreate};
use crate::model::bsp::{BspControllers, BspForCreate};
use anyhow::Result;
use chrono::{DateTime, FixedOffset, TimeDelta};
use sea_orm::{ColumnTrait, DbErr, EntityTrait, QueryFilter, RuntimeErr};

// region:      --- Constants

/// Seeded by the organization migration.
pub(super) const DEMO_ORG_ID: i64 = 1;
pub(super) const OTHER_ORG_ID: i64 = i64::MAX;
/// Seeded by ancillary_market migration.
pub(super) const COUNTRY: &str = "FRA";
pub(super) const SERVICE_TYPE: AncillaryServiceType = AncillaryServiceType::Fcr;

// endregion:   --- Constants

// region:      --- Time

/// n days after a fixed origin (2030-01-01T00:00:00Z),
pub(super) fn day(n: i64) -> DateTime<FixedOffset> {
    let origin = DateTime::parse_from_rfc3339("2030-01-01T00:00:00Z")
        .expect("hard-coded RFC 3339 timestamp");
    origin + TimeDelta::days(n)
}

// endregion:   --- Time

// region:      --- Test Environment

pub(super) struct TestEnv {
    pub(super) mm: ModelManager,
    pub(super) ctx: Ctx,
    brp_ids: Vec<i64>,
    asset_ids: Vec<i64>,
    bsp_ids: Vec<i64>,
}

impl TestEnv {
    pub(super) async fn new() -> Result<Self> {
        Ok(Self {
            mm: ModelManager::try_new().await?,
            ctx: Ctx::new(1, DEMO_ORG_ID)?,
            brp_ids: Vec::new(),
            asset_ids: Vec::new(),
            bsp_ids: Vec::new(),
        })
    }

    /// A tenant that owns nothing.
    pub(super) fn other_ctx(&self) -> Result<Ctx> {
        Ok(Ctx::new(1, OTHER_ORG_ID)?)
    }

    pub(super) async fn create_brp(&mut self, name: &str) -> Result<i64> {
        let brp_c =
            BrpForCreate { name: name.to_string(), country_code: COUNTRY.to_string() };
        let id = BrpControllers::create(&self.ctx, &self.mm, brp_c).await?;
        self.brp_ids.push(id);
        Ok(id)
    }

    pub(super) async fn create_asset(&mut self, name: &str) -> Result<i64> {
        let asset_c =
            AssetForCreate { name: name.to_string(), country_code: COUNTRY.to_string() };
        let id = AssetControllers::create(&self.ctx, &self.mm, asset_c).await?;
        self.asset_ids.push(id);
        Ok(id)
    }

    pub(super) async fn create_bsp(&mut self, name: &str) -> Result<i64> {
        self.create_bsp_for(name, SERVICE_TYPE).await
    }

    /// A BSP of the demo org for `service_type`, which must have a seeded
    /// ancillary market in `COUNTRY`.
    pub(super) async fn create_bsp_for(
        &mut self,
        name: &str,
        service_type: AncillaryServiceType,
    ) -> Result<i64> {
        let bsp_c = BspForCreate {
            name: name.to_string(),
            country_code: COUNTRY.to_string(),
            service_type,
        };
        let id = BspControllers::create(&self.ctx, &self.mm, bsp_c).await?;
        self.bsp_ids.push(id);
        Ok(id)
    }

    /// Deletes every recorded row in FK order: BSPs (cascade to their
    /// associations), BRP associations of recorded assets, then assets,
    /// then BRPs. Rows a test already deleted are skipped.
    pub(super) async fn teardown(self) -> Result<()> {
        let (ctx, mm) = (&self.ctx, &self.mm);
        for id in self.bsp_ids {
            ignore_not_found(BspControllers::delete(ctx, mm, id).await)?;
        }
        // No FK from `asset_brp_association` to asset or brp, so nothing
        // cascades: remove the recorded assets' associations explicitly.
        asset_brp_association::Entity::delete_many()
            .filter(
                asset_brp_association::Column::AssetId
                    .is_in(self.asset_ids.iter().copied()),
            )
            .exec(&mm.db().conn)
            .await?;
        for id in self.asset_ids {
            ignore_not_found(AssetControllers::delete(ctx, mm, id).await)?;
        }
        for id in self.brp_ids {
            ignore_not_found(BrpControllers::delete(ctx, mm, id).await)?;
        }
        Ok(())
    }
}

// endregion:   --- Test Environment

// region:      --- Assertions

pub(super) fn is_not_found(res: &crate::Result<impl Sized>, name: &str, id: i64) -> bool {
    matches!(
        res,
        Err(Error::EntityNotFound { name: n, id: i }) if *n == name && *i == id
    )
}

/// True when `res` failed on the database constraint `constraint`, whichever
/// `Error` variant `From<DbErr>` mapped the violation to.
pub(super) fn violates(res: &crate::Result<impl Sized>, constraint: &str) -> bool {
    match res {
        Err(Error::Conflict(name)) => name == constraint,
        Err(Error::Validation(msg)) => msg.contains(constraint),
        Err(Error::Db(
            DbErr::Exec(RuntimeErr::SqlxError(e))
            | DbErr::Query(RuntimeErr::SqlxError(e)),
        )) => e.as_database_error().and_then(|db| db.constraint()) == Some(constraint),
        _ => false,
    }
}

fn ignore_not_found(res: crate::Result<()>) -> crate::Result<()> {
    match res {
        Err(Error::EntityNotFound { .. }) => Ok(()),
        other => other,
    }
}

// endregion:   --- Assertions
