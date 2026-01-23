use crate::config::CargoTomlRoot;

#[derive(Debug)]
pub struct CargoConfig {
    pub version: String,
    pub authors: Vec<String>,
    pub crate_name: String,
    pub crate_desc: String,
    pub edition: String,
}

impl From<CargoTomlRoot> for CargoConfig {
    fn from(value: CargoTomlRoot) -> Self {
        Self {
            version: value.package.version,
            authors: value.package.authors,
            crate_name: value.package.name,
            crate_desc: value.package.description,
            edition: value.package.edition,
        }
    }
}
