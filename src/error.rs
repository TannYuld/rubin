use thiserror::Error;

use crate::error;

#[derive(Debug, Error)]
pub enum RubinError{
    #[error("{0}")]
    RepoError(#[from] RepoError),
    #[error("{0}")]
    CargoError(#[from] CargoError),
    #[error("{0}")]
    FileSystemError(#[from] FileSystemError),
    #[error("{0}")]
    IoError(#[from] std::io::Error),
    #[error("{0}")]
    Message(String),

    #[error("This project is not a valid rubin project. ([package.metadata.rubin] key cannot found in Cargo.toml)")]
    ProjectNotRubinProject,
    #[error("Git clone error occured: {0}")]
    GitCloneError(#[from] gix::clone::Error),
    #[error("Git fetch error occured: {0}")]
    GitFetchError(#[from] gix::clone::fetch::Error),
    #[error("Git checkout error occured: {0}")]
    GitCheckoutError(#[from] gix::clone::checkout::main_worktree::Error),
    #[error("Cargo.toml has not correct structure: {0}")]
    CargoTomlFault(#[from] toml::de::Error),
}

#[derive(Debug, Error)]
pub enum RepoError{
    #[error("Not a valid ruts project directory. (Cargo.toml cannot found.)")]
    NotAValidRustProjectDir,
    #[error("Cannot download from source ({0}).")]
    CantDownloadFromSource(String),
    #[error("Given repository url ({0}) does not match with any supported git provider.")]
    NotAValidGitProvider(String),
    #[error("Cannot initialize a empty repo. ({0})")]
    CantCreateBareRepo(gix::init::Error),
    #[error("Cannot establish a remote connection to repo. ({0})")]
    CantEstablishRemoteConnection(gix::remote::init::Error),
    #[error("Remote repo has no HEAD ref.")]
    RemoteHasNotHEADRef,
    #[error("Remote HEAD is not a symbolic reference. server might not support this capability.")]
    RemoteHEADIsNotSymbolicRef,
    #[error("Remote reference error. ({0})")]
    RemoteRefError(String),
    #[error("Cannot validate ref. {0}")]
    CantValidateRef(#[from] gix::validate::reference::name::Error),
}

#[derive(Debug, Error)]
pub enum CargoError{
    #[error("Cargo.toml is not valid or corrupted.")]
    CargoFileIsntValidToml
}

#[derive(Debug, Error)]
pub enum FileSystemError{
    #[error("Cannot initialize a temp file. ({0})")]
    CannotCreateTempFile(#[from] std::io::Error)
}