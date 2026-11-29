use axum::{
    extract::{FromRequestParts, Request},
    middleware::Next,
    response::Response,
};
use lib_core::ctx::Ctx;
use tracing::debug;

use crate::error::ServerError;
pub(crate) async fn mw_ctx_resolver(mut req: Request, next: Next) -> Response {
    // Temporary dummy ctx waiting implementation of authentication
    // and authorization implementation
    let demo_ctx =
        Ctx::new(1, 1).map_err(|err| CtxExtError::CtxFailCreate(err.to_string()));
    req.extensions_mut().insert(demo_ctx.clone());
    debug!("Context Resolved: {:?}", demo_ctx);
    next.run(req).await
}

pub(crate) async fn mw_ctx_require(
    ctx: core::result::Result<CtxW, ServerError>,
    req: Request,
    next: Next,
) -> Result<Response, ServerError> {
    ctx?;
    Ok(next.run(req).await)
}

#[derive(Debug, Clone)]
pub struct CtxW(pub Ctx);
impl<S: Send + Sync> FromRequestParts<S> for CtxW {
    type Rejection = ServerError;
    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        _state: &S,
    ) -> Result<Self, Self::Rejection> {
        debug!("{:<12} - Ctx ", "Extractor");
        parts
            .extensions
            .get::<Result<Ctx, CtxExtError>>()
            .ok_or(CtxExtError::CtxNotInRequestExt)?
            .clone()
            .map(CtxW)
            .map_err(ServerError::CtxExt)
    }
}
#[derive(Debug, Clone)]
pub enum CtxExtError {
    CtxFailCreate(String),
    CtxNotInRequestExt,
}
