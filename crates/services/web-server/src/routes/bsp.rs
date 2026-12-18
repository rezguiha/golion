/// Bsp related handlers and routes.
use crate::middleware::context::{CtxW, mw_ctx_require};
use axum::{
    Json, Router,
    extract::{Path, State},
    middleware::from_fn,
    routing::{get, post, put},
};
use chrono::{DateTime, FixedOffset};
use lib_core::entity::asset_bsp_association::Model as AssetBspAssociation;
use lib_core::model::{
    ModelManager,
    asset_bsp::AssetBspControllers,
    bsp::{Bsp, BspControllers, BspForCreate},
};
use serde::Deserialize;
use std::sync::Arc;

pub fn router(mm: Arc<ModelManager>) -> Router {
    Router::new()
        // Bsp Crud Operations
        .route("/bsps", post(create_bsp_handler).get(list_bsp_handler))
        .route("/bsps/{bsp_id}", get(get_bsp_handler).delete(delete_bsp_handler))
        // Asset Bsp Association Operations
        .route(
            "/bsps/{bsp_id}/assets/{asset_id}",
            put(assign_asset_to_bsp_handler)
                .get(get_bsp_asset_association_handler)
                .delete(unassign_asset_from_bsp_handler),
        )
        .route("/bsps/{bsp_id}/assets", get(list_associated_assets_for_bsp_handler))
        .route_layer(from_fn(mw_ctx_require))
        .with_state(mm)
}
// region: Crud Handlers
async fn create_bsp_handler(
    State(mm): State<Arc<ModelManager>>,
    ctx: CtxW,
    Json(bsp_c): Json<BspForCreate>,
) -> crate::Result<Json<i64>> {
    let id = BspControllers::create(&ctx.0, &mm, bsp_c).await?;
    Ok(Json(id))
}

async fn delete_bsp_handler(
    State(mm): State<Arc<ModelManager>>,
    ctx: CtxW,
    Path(bsp_id): Path<i64>,
) -> crate::Result<()> {
    BspControllers::delete(&ctx.0, &mm, bsp_id).await?;
    Ok(())
}

async fn get_bsp_handler(
    State(mm): State<Arc<ModelManager>>,
    ctx: CtxW,
    Path(bsp_id): Path<i64>,
) -> crate::Result<Json<Bsp>> {
    let bsp = BspControllers::get(&ctx.0, &mm, bsp_id).await?;
    Ok(Json(bsp))
}
async fn list_bsp_handler(
    State(mm): State<Arc<ModelManager>>,
    ctx: CtxW,
) -> crate::Result<Json<Vec<Bsp>>> {
    Ok(Json(BspControllers::list(&ctx.0, &mm).await?))
}
// endregion: Crud Handlers

// region: Asset Bsp assignments.
#[derive(Deserialize)]
struct BspAssetPathParams {
    bsp_id: i64,
    asset_id: i64,
}
#[derive(Deserialize)]
struct BspAssetAssociationParams {
    valid_from: DateTime<FixedOffset>,
    valid_to: Option<DateTime<FixedOffset>>,
}
async fn assign_asset_to_bsp_handler(
    State(mm): State<Arc<ModelManager>>,
    ctx: CtxW,
    Path(BspAssetPathParams { bsp_id, asset_id }): Path<BspAssetPathParams>,
    Json(BspAssetAssociationParams { valid_from, valid_to }): Json<
        BspAssetAssociationParams,
    >,
) -> crate::Result<()> {
    AssetBspControllers::assign(&ctx.0, &mm, asset_id, bsp_id, valid_from, valid_to)
        .await?;
    Ok(())
}

async fn unassign_asset_from_bsp_handler(
    State(mm): State<Arc<ModelManager>>,
    ctx: CtxW,
    Path(BspAssetPathParams { bsp_id, asset_id }): Path<BspAssetPathParams>,
) -> crate::Result<()> {
    AssetBspControllers::unassign(&ctx.0, &mm, asset_id, bsp_id).await?;
    Ok(())
}
async fn get_bsp_asset_association_handler(
    State(mm): State<Arc<ModelManager>>,
    ctx: CtxW,
    Path(BspAssetPathParams { bsp_id, asset_id, .. }): Path<BspAssetPathParams>,
) -> crate::Result<Json<AssetBspAssociation>> {
    Ok(Json(AssetBspControllers::get(&ctx.0, &mm, asset_id, bsp_id).await?))
}
async fn list_associated_assets_for_bsp_handler(
    State(mm): State<Arc<ModelManager>>,
    ctx: CtxW,
    Path(bsp_id): Path<i64>,
) -> crate::Result<Json<Vec<AssetBspAssociation>>> {
    Ok(Json(AssetBspControllers::list_asset_associations(&ctx.0, &mm, bsp_id).await?))
}

// endregion: Asset Bsp assignments.
