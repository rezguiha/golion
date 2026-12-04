use derive_more::From;
use uuid::Uuid;
#[derive(Debug, From)]
pub enum Error {
    /// The payload contains an asset type the domain cannot model yet,
    /// as the solution only supports batteries for now.
    UnsupportedAssetType { asset_id: Uuid },
    // --- External
    #[from]
    Domain(lib_domain::Error),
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
