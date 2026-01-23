use serde::Deserialize;

use crate::error::RubinError;

pub mod rubin;
pub mod cargo;

#[derive(Deserialize, Clone)]
pub struct CargoTomlPackageRoot{
    name: String,
    version: String,
    edition: String,
    authors: Vec<String>,
    description: String,
    metadata: ManifestMetadata
}

#[derive(Deserialize, Clone)]
struct ManifestMetadata{
    rubin: RubinConfigManifest,
}

#[derive(Deserialize, Clone)]
struct RubinConfigManifest {
    supported_platforms: Option<Vec<String>>,
    prebuild_platforms: Option<Vec<String>>,
    disable_git_based_update: Option<bool>,
}

impl TryFrom<&str> for CargoTomlPackageRoot {
    type Error = RubinError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        toml::from_str::<CargoTomlPackageRoot>(value).map_err(|e| RubinError::CargoTomlFault(e))
    }
}
