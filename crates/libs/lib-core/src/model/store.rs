use crate::{config::DB_CONFIG, model::store::Error::MigrationFailure};
use migration::{Migrator, MigratorTrait};
use sea_orm::DatabaseConnection;
use sqlx::postgres::PgPoolOptions;
use tracing::info;
#[derive(Debug, Clone)]
pub enum Error {
    FailToConnectToDb(String),
    MigrationFailure(String),
}

#[derive(Clone)]
pub struct Db {
    pub conn: DatabaseConnection,
}
impl Db {
    pub async fn new() -> crate::Result<Self> {
        info!("Connecting to database...");
        let pool = PgPoolOptions::new()
            .max_connections(DB_CONFIG.max_connections)
            .min_connections(1)
            .connect_with(DB_CONFIG.connect_options())
            .await
            .map_err(|err| Error::FailToConnectToDb(err.to_string()))?;
        Ok(Self { conn: pool.into() })
    }
    pub async fn run_migrations(&self) -> crate::Result<()> {
        Migrator::up(&self.conn, None)
            .await
            .map_err(|err| MigrationFailure(err.to_string()).into())
    }
}
