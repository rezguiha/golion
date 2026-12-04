use derive_more::From;
#[derive(Debug, From)]
pub enum Error {
    // Any other solve failure.
    #[from]
    Physical(crate::physical::PhysicalError),
    // External
    #[from]
    Domain(lib_domain::Error),
    #[from]
    MipGap(good_lp::solvers::MipGapError),
    #[from]
    // Remaining non handled resolution errors that will
    // not appear in failure result of success with optimality status.
    Solver(good_lp::ResolutionError),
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
