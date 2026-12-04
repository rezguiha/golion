// region:      --- Modules
mod app;
mod error;
mod middleware;
mod routes;
pub use self::error::{Error, Result};
// endregion:      --- Modules
use lib_core::model::ModelManager;
use std::sync::Arc;
use tracing::info;
use tracing_subscriber::EnvFilter;
#[tokio::main]
async fn main() -> crate::Result<()> {
    tracing_subscriber::fmt()
        .with_target(false)
        .with_env_filter(EnvFilter::from_default_env())
        .init();
    // Create Model Manager
    let mm = Arc::new(ModelManager::try_new().await?);
    // Create application (routes and layers of middleware)
    let app = app::create_app(mm);
    // Expose on port 8080
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();

    info!("{:<12} - {:?}\n", "LISTENING", listener.local_addr());

    axum::serve(listener, app).await.unwrap();
    Ok(())
}
