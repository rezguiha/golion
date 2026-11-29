// region:      --- Modules
pub mod brp;
pub(crate) mod store;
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
