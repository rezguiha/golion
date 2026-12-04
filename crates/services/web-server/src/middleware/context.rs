use axum::{
    extract::{FromRequestParts, Request},
    middleware::Next,
    response::Response,
};
use lib_core::ctx::Ctx;
use tracing::debug;

/// Middleware that extracts the authentication context need such as user and organization ids.
pub(crate) async fn mw_ctx_resolver(mut req: Request, next: Next) -> Response {
    // Temporary dummy ctx waiting implementation of authentication
    // and authorization implementation
    let demo_ctx =
        Ctx::new(1, 1).map_err(|err| CtxExtError::CtxFailCreate(err.to_string()));
    req.extensions_mut().insert(demo_ctx.clone());
    debug!("Context Resolved: {:?}", demo_ctx);
    next.run(req).await
}
/// Middleware on routes that require being authenticated.
pub(crate) async fn mw_ctx_require(
    ctx: crate::Result<CtxW>,
    req: Request,
    next: Next,
) -> crate::Result<Response> {
    ctx?;
    Ok(next.run(req).await)
}

#[derive(Debug, Clone)]
pub struct CtxW(pub Ctx);
impl<S: Send + Sync> FromRequestParts<S> for CtxW {
    type Rejection = crate::Error;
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
            .map_err(crate::Error::CtxExt)
    }
}
#[derive(Debug, Clone)]
pub enum CtxExtError {
    CtxFailCreate(String),
    CtxNotInRequestExt,
}
