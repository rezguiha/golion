/// Brp related handlers and routes.
use crate::middleware::context::{CtxW, mw_ctx_require};
use axum::{
    Json, Router,
    extract::{Path, State},
    middleware::from_fn,
    routing::{delete, get, post, put},
};
use chrono::{DateTime, FixedOffset};
use lib_core::entity::asset_brp_association::Model as AssetBrpAssociation;
use lib_core::model::{
    ModelManager,
    asset_brp::AssetBrpControllers,
    brp::{Brp, BrpControllers, BrpForCreate},
};
use serde::Deserialize;
use std::sync::Arc;
pub fn router(mm: Arc<ModelManager>) -> Router {
    Router::new()
        .route("/brps", post(create_brp_handler).get(list_brp_handler))
        .route("/brps/{brp_id}", delete(delete_brp_handler).get(get_brp_handler))
        // Asset Bsp Association Operations
        .route(
            "/brps/{brp_id}/assets/{asset_id}",
            put(assign_asset_to_brp_handler)
                .get(get_brp_asset_association_handler)
                .delete(unassign_asset_from_brp_handler),
        )
        .route("/brps/{brp_id}/assets", get(list_associated_assets_for_brp_handler))
        .route_layer(from_fn(mw_ctx_require))
        .with_state(mm)
}

// region: Crud Handlers
async fn create_brp_handler(
    State(mm): State<Arc<ModelManager>>,
    ctx: CtxW,
    Json(brp_c): Json<BrpForCreate>,
) -> crate::Result<Json<i64>> {
    let id = BrpControllers::create(&ctx.0, &mm, brp_c).await?;
    Ok(Json(id))
}

async fn delete_brp_handler(
    State(mm): State<Arc<ModelManager>>,
    ctx: CtxW,
    Path(brp_id): Path<i64>,
) -> crate::Result<()> {
    BrpControllers::delete(&ctx.0, &mm, brp_id).await?;
    Ok(())
}

async fn get_brp_handler(
    State(mm): State<Arc<ModelManager>>,
    ctx: CtxW,
    Path(brp_id): Path<i64>,
) -> crate::Result<Json<Brp>> {
    let brp = BrpControllers::get(&ctx.0, &mm, brp_id).await?;
    Ok(Json(brp))
}
async fn list_brp_handler(
    State(mm): State<Arc<ModelManager>>,
    ctx: CtxW,
) -> crate::Result<Json<Vec<Brp>>> {
    Ok(Json(BrpControllers::list(&ctx.0, &mm).await?))
}
// endregion: Crud Handlers

// region: Asset Brp assignments.
#[derive(Deserialize)]
struct BrpAssetPathParams {
    brp_id: i64,
    asset_id: i64,
}
#[derive(Deserialize)]
struct BrpAssetAssociationParams {
    valid_from: DateTime<FixedOffset>,
    valid_to: Option<DateTime<FixedOffset>>,
}
async fn assign_asset_to_brp_handler(
    State(mm): State<Arc<ModelManager>>,
    ctx: CtxW,
    Path(BrpAssetPathParams { brp_id, asset_id }): Path<BrpAssetPathParams>,
    Json(BrpAssetAssociationParams { valid_from, valid_to }): Json<
        BrpAssetAssociationParams,
    >,
) -> crate::Result<()> {
    AssetBrpControllers::assign(&ctx.0, &mm, asset_id, brp_id, valid_from, valid_to)
        .await?;
    Ok(())
}

async fn unassign_asset_from_brp_handler(
    State(mm): State<Arc<ModelManager>>,
    ctx: CtxW,
    Path(BrpAssetPathParams { brp_id, asset_id }): Path<BrpAssetPathParams>,
) -> crate::Result<()> {
    AssetBrpControllers::unassign(&ctx.0, &mm, asset_id, brp_id).await?;
    Ok(())
}
async fn get_brp_asset_association_handler(
    State(mm): State<Arc<ModelManager>>,
    ctx: CtxW,
    Path(BrpAssetPathParams { brp_id, asset_id, .. }): Path<BrpAssetPathParams>,
) -> crate::Result<Json<AssetBrpAssociation>> {
    Ok(Json(AssetBrpControllers::get(&ctx.0, &mm, asset_id, brp_id).await?))
}
async fn list_associated_assets_for_brp_handler(
    State(mm): State<Arc<ModelManager>>,
    ctx: CtxW,
    Path(brp_id): Path<i64>,
) -> crate::Result<Json<Vec<AssetBrpAssociation>>> {
    Ok(Json(AssetBrpControllers::list_asset_associations(&ctx.0, &mm, brp_id).await?))
}

// endregion: Asset Brp assignments.
