/// Model operations module.
/// Important :  Make sure to scope to org_id by filtering or setting it
/// to make sure that each tenant can query only the data that it owns.
/// A future improvement would be to set a row level security policy in postgres
/// and a more robust way to prevent it in code.
// region:      --- Modules
pub mod asset;
pub mod asset_brp;
pub mod asset_bsp;
pub mod brp;
pub mod bsp;
pub(crate) mod store;
#[cfg(test)]
mod test_utils;
// endregion:      --- Modules

use crate::model::store::Db;

#[derive(Clone)]
pub struct ModelManager {
    db: Db,
}

impl ModelManager {
    pub async fn try_new() -> crate::Result<Self> {
        Ok(Self { db: Db::new().await? })
    }
    pub(in crate::model) fn db(&self) -> &Db {
        &self.db
    }
}
