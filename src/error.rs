use thiserror::Error;

#[derive(Debug, Error)]
pub enum RubinError{
    #[error("{0}")]
    RepoError(#[from] RepoError),
    #[error("{0}")]
    CargoError(#[from] CargoError),
    #[error("This project is not a valid rubin project. ([package.metadata.rubin] key cannot found in Cargo.toml)")]
    ProjectNotRubinProject
}

#[derive(Debug, Error)]
pub enum RepoError{
    #[error("Not a valid ruts project directory. (Cargo.toml cannot found.)")]
    NotAValidRustProjectDir,
    #[error("Cannot download from source ({0}).")]
    CantDownloadFromSource(String)
}

#[derive(Debug, Error)]
pub enum CargoError{
    #[error("Cargo.toml is not valid or corrupted.")]
    CargoFileIsntValidToml
}