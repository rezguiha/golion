use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use derive_more::From;
use serde::Serialize;

use crate::middleware::context::CtxExtError;

// region --- Server error
#[derive(Debug, From)]
pub enum Error {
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
impl core::fmt::Display for Error {
    fn fmt(
        &self,
        fmt: &mut core::fmt::Formatter,
    ) -> core::result::Result<(), core::fmt::Error> {
        write!(fmt, "{self:?}")
    }
}

impl std::error::Error for Error {}
pub type Result<T> = core::result::Result<T, Error>;

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        let client_error = ClientError::from(&self);
        let status_code = client_error.status_code();
        if status_code.is_server_error() {
            tracing::error!("{self:?}");
        } else {
            tracing::info!("{self:?}")
        }
        (status_code, Json(client_error)).into_response()
    }
}

// region --- Server error

// region --- Client error

#[derive(Debug, Serialize)]
#[serde(tag = "message", content = "detail")]
pub enum ClientError {
    NoAuth,
    Conflict(String),
    Validation(String),
    EntityNotFound { entity: &'static str, id: i64 },
    NotImplemented(String),
    ServiceError,
}
impl ClientError {
    fn status_code(&self) -> StatusCode {
        match self {
            ClientError::Conflict(_) => StatusCode::CONFLICT,
            ClientError::EntityNotFound { .. } => StatusCode::NOT_FOUND,
            ClientError::NoAuth => StatusCode::UNAUTHORIZED,
            ClientError::NotImplemented(_) => StatusCode::NOT_IMPLEMENTED,
            ClientError::ServiceError => StatusCode::INTERNAL_SERVER_ERROR,
            ClientError::Validation(_) => StatusCode::UNPROCESSABLE_ENTITY,
        }
    }
}
impl From<&Error> for ClientError {
    fn from(value: &Error) -> Self {
        match value {
            Error::CtxExt(e) => e.into(),
            Error::Contract(e) => e.into(),
            Error::Model(e) => e.into(),
            Error::Optimization(e) => e.into(),
            Error::SpawnedTask(_) => Self::ServiceError,
        }
    }
}
// enregion --- Client error

// region --- Per-crate error mapping
impl From<&lib_core::Error> for ClientError {
    fn from(value: &lib_core::Error) -> Self {
        match value {
            lib_core::Error::Conflict(e) => Self::Conflict(e.to_string()),
            lib_core::Error::EntityNotFound { name, id } => {
                Self::EntityNotFound { entity: name, id: *id }
            }
            lib_core::Error::Validation(e) => Self::Validation(e.clone()),
            lib_core::Error::Context(_)
            | lib_core::Error::Db(_)
            | lib_core::Error::Store(_)
            | lib_core::Error::DuplicateEntity { .. } => Self::ServiceError,
        }
    }
}

impl From<&lib_contract::Error> for ClientError {
    fn from(value: &lib_contract::Error) -> Self {
        match value {
            lib_contract::Error::Domain(e) => Self::Validation(e.to_string()),
            lib_contract::Error::UnsupportedAssetType { asset_id } => {
                ClientError::NotImplemented(format!(
                    "not implemented: the type of asset {asset_id} is not implemented."
                ))
            }
        }
    }
}
impl From<&lib_optimization::Error> for ClientError {
    fn from(value: &lib_optimization::Error) -> Self {
        match value {
            lib_optimization::Error::Domain(e) => Self::Validation(e.to_string()),
            | lib_optimization::Error::Solver(_)
            | lib_optimization::Error::MipGap(_)
            // TODO: Think about reclassifying physical error
            // or better handling when throwing this error.
            | lib_optimization::Error::Physical(_) => Self::ServiceError,
        }
    }
}
impl From<&CtxExtError> for ClientError {
    fn from(value: &CtxExtError) -> Self {
        match value {
            CtxExtError::CtxFailCreate(_) => Self::ServiceError,
            CtxExtError::CtxNotInRequestExt => Self::NoAuth,
        }
    }
}
// endregion --- Crate error mapping
