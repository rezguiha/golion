use crate::Error::{Conflict, Validation};
use derive_more::From;
use sea_orm::error::DbErr;
use sea_orm::error::RuntimeErr;
use sqlx::error::ErrorKind;
#[derive(Debug, From)]
pub enum Error {
    // --- Db Errors
    EntityNotFound {
        name: &'static str,
        id: i64,
    },
    Conflict(String),
    Validation(String),
    DuplicateEntity {
        name: &'static str,
        nb_elements: usize,
    },
    // --- Modules
    #[from]
    Store(crate::model::store::Error),
    #[from]
    Context(crate::ctx::CtxError),
    // --- Externals
    // Remaining unhandled db errors
    Db(sea_orm::DbErr),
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

/// Handle SeaOrm Errors
impl From<sea_orm::DbErr> for Error {
    fn from(value: sea_orm::DbErr) -> Self {
        if let DbErr::Exec(RuntimeErr::SqlxError(e))
        | DbErr::Query(sea_orm::RuntimeErr::SqlxError(e)) = &value
            && let Some(db_error) = e.as_database_error()
        {
            match db_error.kind() {
                ErrorKind::UniqueViolation | ErrorKind::ExclusionViolation => Conflict(
                    db_error.constraint().unwrap_or("unknown_constraint").to_string(),
                ),
                ErrorKind::ForeignKeyViolation => {
                    Conflict(db_error.constraint().unwrap_or("unknown_fk").to_string())
                }
                ErrorKind::CheckViolation => Validation(db_error.to_string()),
                _ => Self::Db(value),
            }
        } else {
            Self::Db(value)
        }
    }
}
