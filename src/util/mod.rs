use std::{
    fs,
    ops::{Deref, DerefMut},
    path::{Path, PathBuf},
    sync::LazyLock,
};

use directories_next::ProjectDirs;

use crate::config::{self, CargoTomlRoot, cargo::CargoConfig};

pub static CACHE_PATH: LazyLock<PathBuf> = LazyLock::new(|| {
    match ProjectDirs::from("", "", "rubin") {
        Some(dir) => {
            let path = dir.cache_dir();

            match fs::create_dir_all(path) {
                Ok(_) => {
                    return PathBuf::from(path);
                }
                Err(_) => (),
            }
        }
        None => (),
    }
    panic!("Cannot retrive the data directory.");
});

pub static TEMP_PATH: LazyLock<PathBuf> = LazyLock::new(|| {
    let mut path = std::env::temp_dir();
    path.push("rubin");
    path
});

pub static DATA_PATH: LazyLock<PathBuf> = LazyLock::new(|| {
    match ProjectDirs::from("", "", "rubin") {
        Some(dir) => {
            let path = dir.data_dir();

            match fs::create_dir_all(path) {
                Ok(_) => {
                    return PathBuf::from(path);
                }
                Err(_) => (),
            }
        }
        None => (),
    }
    panic!("Cannot retrive the data directory.");
});

#[derive(Debug, Clone)]
#[repr(transparent)]
pub struct SourceCodePath {
    path: PathBuf,
}

impl Deref for SourceCodePath {
    type Target = PathBuf;

    fn deref(&self) -> &Self::Target {
        &self.path
    }
}

impl DerefMut for SourceCodePath {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.path
    }
}

impl AsRef<Path> for SourceCodePath {
    fn as_ref(&self) -> &Path {
        &self.path
    }
}

impl SourceCodePath {
    pub fn new(cargo_config: &CargoConfig) -> Self {
        let source_code_folder_name =
            format!("{}-{}", cargo_config.crate_name, cargo_config.version);
        let mut source_code_path = (&CACHE_PATH).to_path_buf();
        source_code_path.push(source_code_folder_name);
        Self {
            path: source_code_path,
        }
    }

    pub fn exist_match_versions(&self, cargo_config: &CargoConfig) -> bool {
        if self.exists() {
            let mut path = self.clone();
            path.push("Cargo.toml");

            if let Ok(raw_cargo_content) = fs::read_to_string(path.path)
                && let Ok(cargo_toml) = CargoTomlRoot::try_from(raw_cargo_content.as_str())
            {
                let config = CargoConfig::from(cargo_toml);
                return config.version == cargo_config.version;
            }
        }
        false
    }
}

#[derive(Debug, PartialEq, Eq)]
#[repr(transparent)]
pub struct Version(String);

impl Deref for Version {
    type Target = String;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let self_verion_digits = self.0.split(".");
        let other_version_digits = other.0.split(".");

        self_verion_digits.cmp(other_version_digits)
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let self_verion_digits = self.0.split(".");
        let other_version_digits = other.0.split(".");

        self_verion_digits.partial_cmp(other_version_digits)
    }
}

impl Version {
    pub fn new(str: &str) -> Self {
        Self(str.to_owned())
    }
}
