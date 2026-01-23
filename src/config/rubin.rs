use crate::config::CargoTomlPackageRoot;

#[derive(Debug)]
pub struct RubinConfig {
    pub supported_platforms: Option<Vec<String>>,
    pub prebuild_platforms: Vec<String>,
    pub disable_git_based_update: bool,
}

impl From<CargoTomlPackageRoot> for RubinConfig {
    fn from(value: CargoTomlPackageRoot) -> Self {
        Self {
            supported_platforms: value.metadata.rubin.supported_platforms,
            prebuild_platforms: value
                .metadata
                .rubin
                .prebuild_platforms
                .map_or(vec![], |f| f),
            disable_git_based_update: value
                .metadata
                .rubin
                .disable_git_based_update
                .unwrap_or_default(),
        }
    }
}

impl RubinConfig {
    pub fn has_prebuild_for_this_system(&self) -> bool {
        return self
            .prebuild_platforms
            .iter()
            .any(|f| f == std::env::consts::OS);
    }
}
