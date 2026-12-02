use crate::middleware::request_id::propagate_request_id_layer;
use crate::middleware::{context::mw_ctx_resolver, request_id::set_request_id_layer};
use crate::routes;
use axum::{Router, middleware};
use lib_core::model::ModelManager;
use std::sync::Arc;
use tower_http::trace::{
    DefaultMakeSpan, DefaultOnRequest, DefaultOnResponse, TraceLayer,
};
use tracing::Level;
pub fn create_app(mm: Arc<ModelManager>) -> Router {
    Router::new()
        .merge(routes::optimize::router())
        .merge(routes::health::router())
        .merge(routes::brp::router(mm.clone()))
        .merge(routes::asset::router(mm.clone()))
        .merge(routes::bsp::router(mm.clone()))
        // Future auth and context resolve (user and tenant)
        .layer(middleware::from_fn(mw_ctx_resolver))
        // Propagate request id in response.
        .layer(propagate_request_id_layer())
        // Log requests
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(DefaultMakeSpan::new().level(Level::INFO))
                .on_response(DefaultOnResponse::new().level(Level::INFO))
                .on_request(DefaultOnRequest::new().level(Level::INFO)),
        )
        // Sets request id header
        .layer(set_request_id_layer())
}
