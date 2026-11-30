/// Asset related handlers and routes.
use crate::{
    error::ServerError,
    middleware::context::{CtxW, mw_ctx_require},
};
use axum::{
    Json, Router,
    extract::{Path, State},
    middleware::from_fn,
    routing::{delete, get, post},
};
use lib_core::model::{
    ModelManager,
    asset::{Asset, AssetControllers, AssetForCreate},
};
use std::sync::Arc;
pub fn router(mm: Arc<ModelManager>) -> Router {
    Router::new()
        .route("/assets", post(create_asset_handler))
        .route("/assets/list", get(list_asset_handler))
        .route("/asset/{asset_id}", delete(delete_asset_handler))
        .route("/asset/{asset_id}", get(get_asset_handler))
        .route_layer(from_fn(mw_ctx_require))
        .with_state(mm)
}

async fn create_asset_handler(
    State(mm): State<Arc<ModelManager>>,
    ctx: CtxW,
    Json(asset_c): Json<AssetForCreate>,
) -> Result<Json<i64>, ServerError> {
    let id = AssetControllers::create(&ctx.0, &mm, asset_c).await?;
    Ok(Json(id))
}

async fn delete_asset_handler(
    State(mm): State<Arc<ModelManager>>,
    ctx: CtxW,
    Path(asset_id): Path<i64>,
) -> Result<(), ServerError> {
    AssetControllers::delete(&ctx.0, &mm, asset_id).await?;
    Ok(())
}

async fn get_asset_handler(
    State(mm): State<Arc<ModelManager>>,
    ctx: CtxW,
    Path(asset_id): Path<i64>,
) -> Result<Json<Asset>, ServerError> {
    let asset = AssetControllers::get(&ctx.0, &mm, asset_id).await?;
    Ok(Json(asset))
}
async fn list_asset_handler(
    State(mm): State<Arc<ModelManager>>,
    ctx: CtxW,
) -> Result<Json<Vec<Asset>>, ServerError> {
    Ok(Json(AssetControllers::list(&ctx.0, &mm).await?))
}
