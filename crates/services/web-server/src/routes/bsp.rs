/// Bsp related handlers and routes.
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
    bsp::{Bsp, BspControllers, BspForCreate},
};
use std::sync::Arc;
pub fn router(mm: Arc<ModelManager>) -> Router {
    Router::new()
        .route("/bsps", post(create_bsp_handler))
        .route("/bsps/list", get(list_bsp_handler))
        .route("/bsp/{bsp_id}", delete(delete_bsp_handler))
        .route("/bsp/{bsp_id}", get(get_bsp_handler))
        .route_layer(from_fn(mw_ctx_require))
        .with_state(mm)
}

async fn create_bsp_handler(
    State(mm): State<Arc<ModelManager>>,
    ctx: CtxW,
    Json(bsp_c): Json<BspForCreate>,
) -> Result<Json<i64>, ServerError> {
    let id = BspControllers::create(&ctx.0, &mm, bsp_c).await?;
    Ok(Json(id))
}

async fn delete_bsp_handler(
    State(mm): State<Arc<ModelManager>>,
    ctx: CtxW,
    Path(bsp_id): Path<i64>,
) -> Result<(), ServerError> {
    BspControllers::delete(&ctx.0, &mm, bsp_id).await?;
    Ok(())
}

async fn get_bsp_handler(
    State(mm): State<Arc<ModelManager>>,
    ctx: CtxW,
    Path(bsp_id): Path<i64>,
) -> Result<Json<Bsp>, ServerError> {
    let bsp = BspControllers::get(&ctx.0, &mm, bsp_id).await?;
    Ok(Json(bsp))
}
async fn list_bsp_handler(
    State(mm): State<Arc<ModelManager>>,
    ctx: CtxW,
) -> Result<Json<Vec<Bsp>>, ServerError> {
    Ok(Json(BspControllers::list(&ctx.0, &mm).await?))
}
