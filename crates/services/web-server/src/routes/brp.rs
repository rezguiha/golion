use axum::{
    Json, Router,
    extract::{Path, State},
    middleware::from_fn,
    routing::{delete, get, post},
};
use lib_core::model::{
    ModelManager,
    brp::{Brp, BrpControllers, BrpForCreate},
};

use crate::{
    error::ServerError,
    middleware::context::{CtxW, mw_ctx_require},
};
pub fn router(mm: ModelManager) -> Router {
    Router::new()
        .route("/brps", post(create_brp_handler))
        .route("/brp/{brp_id}", delete(delete_brp_handler))
        .route("/brp/{brp_id}", get(get_brp_handler))
        .route_layer(from_fn(mw_ctx_require))
        .with_state(mm)
}

async fn create_brp_handler(
    State(mm): State<ModelManager>,
    ctx: CtxW,
    Json(brp_c): Json<BrpForCreate>,
) -> Result<Json<i64>, ServerError> {
    let id = BrpControllers::create(&ctx.0, &mm, brp_c).await?;
    Ok(Json(id))
}

async fn delete_brp_handler(
    State(mm): State<ModelManager>,
    ctx: CtxW,
    Path(brp_id): Path<i64>,
) -> Result<(), ServerError> {
    BrpControllers::delete(&ctx.0, &mm, brp_id).await?;
    Ok(())
}

async fn get_brp_handler(
    State(mm): State<ModelManager>,
    ctx: CtxW,
    Path(brp_id): Path<i64>,
) -> Result<Json<Brp>, ServerError> {
    let brp = BrpControllers::get(&ctx.0, &mm, brp_id).await?;
    Ok(Json(brp))
}
