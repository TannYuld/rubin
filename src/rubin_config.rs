use serde::Deserialize;
use toml::{Value, map::Map};

use crate::error::RubinError;

#[derive(Debug, Deserialize)]
pub struct RubinConfig {
    pub supported_platforms: Option<Vec<String>>,
    pub prebuild_platforms: Option<Vec<String>>,
}

impl TryFrom<Map<String, Value>> for RubinConfig {
    type Error = RubinError;

    fn try_from(value: Map<String, Value>) -> Result<Self, Self::Error> {
        let rubin_config = value
            .get("package")
            .map_or(Err(RubinError::ProjectNotRubinProject), |f| Ok(f))?
            .get("metadata")
            .map_or(Err(RubinError::ProjectNotRubinProject), |f| Ok(f))?
            .get("rubin")
            .map_or(Err(RubinError::ProjectNotRubinProject), |f| Ok(f))?;

        let config: RubinConfig = rubin_config.to_owned().try_into().map_err(|_| RubinError::ProjectNotRubinProject)?;
        Ok(config)
    }
}

impl RubinConfig {
    pub fn has_prebuild_for_this_system(&self) -> bool {
        if let Some(prebuild_platforms) = &self.prebuild_platforms {
            return prebuild_platforms.iter().any(|f| f == std::env::consts::OS);
        }

        false
    }
}
