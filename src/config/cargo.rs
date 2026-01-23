use crate::config::CargoTomlPackageRoot;

#[derive(Debug)]
pub struct CargoConfig {
    pub version: String,
    pub authors: Vec<String>,
    pub crate_name: String,
    pub crate_desc: String,
    pub edition: String,
}

impl From<CargoTomlPackageRoot> for CargoConfig {
    fn from(value: CargoTomlPackageRoot) -> Self {
        Self {
            version: value.version,
            authors: value.authors,
            crate_name: value.name,
            crate_desc: value.description,
            edition: value.edition,
        }
    }
}
