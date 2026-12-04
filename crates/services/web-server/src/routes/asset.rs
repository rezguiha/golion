/// Asset related handlers and routes.
use crate::middleware::context::{CtxW, mw_ctx_require};
use axum::{
    Json, Router,
    extract::{Path, State},
    middleware::from_fn,
    routing::{get, post},
};
use lib_core::model::{
    ModelManager,
    asset::{Asset, AssetControllers, AssetForCreate},
};
use std::sync::Arc;
pub fn router(mm: Arc<ModelManager>) -> Router {
    Router::new()
        .route("/assets", post(create_asset_handler).get(list_asset_handler))
        .route("/assets/{asset_id}", get(get_asset_handler).delete(delete_asset_handler))
        .route_layer(from_fn(mw_ctx_require))
        .with_state(mm)
}

async fn create_asset_handler(
    State(mm): State<Arc<ModelManager>>,
    ctx: CtxW,
    Json(asset_c): Json<AssetForCreate>,
) -> crate::Result<Json<i64>> {
    let id = AssetControllers::create(&ctx.0, &mm, asset_c).await?;
    Ok(Json(id))
}

async fn delete_asset_handler(
    State(mm): State<Arc<ModelManager>>,
    ctx: CtxW,
    Path(asset_id): Path<i64>,
) -> crate::Result<()> {
    AssetControllers::delete(&ctx.0, &mm, asset_id).await?;
    Ok(())
}

async fn get_asset_handler(
    State(mm): State<Arc<ModelManager>>,
    ctx: CtxW,
    Path(asset_id): Path<i64>,
) -> crate::Result<Json<Asset>> {
    let asset = AssetControllers::get(&ctx.0, &mm, asset_id).await?;
    Ok(Json(asset))
}
async fn list_asset_handler(
    State(mm): State<Arc<ModelManager>>,
    ctx: CtxW,
) -> crate::Result<Json<Vec<Asset>>> {
    Ok(Json(AssetControllers::list(&ctx.0, &mm).await?))
}
