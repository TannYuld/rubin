use serde::Deserialize;

use crate::{
    error::RubinError,
};

pub mod cargo;
pub mod rubin;

#[derive(Deserialize, Clone, Debug)]
pub struct CargoTomlRoot {
    package: CargoTomlPackageRoot,
}

#[derive(Deserialize, Clone, Debug)]
struct CargoTomlPackageRoot {
    name: String,
    version: String,
    edition: String,
    authors: Vec<String>,
    description: String,
    metadata: ManifestMetadata,
}

#[derive(Deserialize, Clone, Debug)]
struct ManifestMetadata {
    rubin: RubinConfigManifest,
}

#[derive(Deserialize, Clone, Debug)]
struct RubinConfigManifest {
    supported_platforms: Option<Vec<String>>,
    prebuild_platforms: Option<Vec<String>>,
    disable_git_based_update: Option<bool>,
}

impl TryFrom<&str> for CargoTomlRoot {
    type Error = RubinError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        toml::from_str::<CargoTomlRoot>(value).map_err(|e| RubinError::CargoTomlFault(e))
    }
}
