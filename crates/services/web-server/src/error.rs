use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use derive_more::From;
#[derive(Debug, From)]
pub enum ServerError {
    // -- CtxExtError
    #[from]
    CtxExt(crate::middleware::context::CtxExtError),
    #[from]
    Model(lib_core::Error),
    #[from]
    Contract(lib_contract::Error),
    #[from]
    Optimization(lib_optimization::Error),
    // --- External
    #[from]
    SpawnedTask(tokio::task::JoinError),
}

impl IntoResponse for ServerError {
    fn into_response(self) -> Response {
        let status = match &self {
            Self::CtxExt(_) => StatusCode::FORBIDDEN,
            Self::Contract(lib_contract::Error::UnsupportedAssetType { .. }) => {
                StatusCode::NOT_IMPLEMENTED
            }
            Self::Optimization(lib_optimization::Error::MipGap(_))
            | Self::Optimization(lib_optimization::Error::Solver(_))
            | Self::Model(_)
            | Self::SpawnedTask(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::Contract(_) | Self::Optimization(_) => StatusCode::BAD_REQUEST,
        };
        (status, format!("{self:?}")).into_response()
    }
}
