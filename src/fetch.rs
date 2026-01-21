use std::{path::PathBuf, sync::LazyLock};

use reqwest::blocking::Client;

use crate::error::{RepoError, RubinError};

pub static CLIENT: LazyLock<Client> = LazyLock::new(|| {
    reqwest::blocking::Client::builder()
        .user_agent("rubin/1.0")
        .build()
        .expect("Failed to create reqest client")
});

pub fn download_from_soruce(url: String, path2save_on_disk: PathBuf) -> Result<PathBuf, RubinError> {
    let mut response = CLIENT.get(&url).send().map_err(|_| RepoError::CantDownloadFromSource(url))?;
    if response.status().is_success() {
    }
    todo!();
}