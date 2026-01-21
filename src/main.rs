use std::{fs, path::PathBuf, sync::LazyLock};

use clap::{Parser, arg, command};
use directories_next::ProjectDirs;

use crate::{
    error::{CargoError, RepoError, RubinError},
    git::{GitProvider, Repo, github::GithubProvider},
    rubin_config::RubinConfig,
};

mod error;
mod fetch;
mod git;
mod rubin_config;

static TEMP_PATH: LazyLock<PathBuf> = LazyLock::new(|| {
    let mut path = std::env::temp_dir();
    path.push("/rubin");
    path
});

static DATA_PATH: LazyLock<PathBuf> = LazyLock::new(|| {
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

#[derive(Parser)]
#[command(version, about, long_about = None)]
enum Cli {
    Install {
        name: String,

        #[arg(short = 'u', long = "URL", value_name = "URL")]
        force_url: Option<bool>,
    },
    Delete,
    List,
    Update,
    Upgrade,
    Clear,
}

fn main() {
    // let cli = Cli::parse();
    // match cli {
    //     Cli::Install { name, force_url } => {
    //         install_binary_command(name, force_url.unwrap_or_default()).unwrap();
    //     }
    //     Cli::Delete => todo!(),
    //     Cli::List => todo!(),
    //     Cli::Update => todo!(),
    //     Cli::Upgrade => todo!(),
    //     Cli::Clear => todo!(),
    // }

    

    println!("Hello, world!");
}

fn install_binary_command(name: String, force_url: bool) -> Result<(), RubinError> {
    let url = installation_name2repo_url(name, force_url)?;
    let repo = url2repo(url);
    let config = get_rubin_config(&repo)?;

    let path2binary = if config.has_prebuild_for_this_system() {
        todo!("there is a prebuilt binary, download that instead.")
    } else {
        let path2soruce_code: PathBuf = repo.get_source_code((&TEMP_PATH).to_path_buf())?;
        let path2compiled_binary = compile_soruce_code(path2soruce_code)?;
        path2compiled_binary
    };

    println!("path2binary: {:?}", path2binary);

    Ok(())
}

fn compile_soruce_code(path2soruce_code: PathBuf) -> Result<PathBuf, RubinError> {
    todo!("Source code compliation")
}

fn is_url(str: &str) -> bool {
    str.starts_with("http") || str.contains("github") || str.contains(".com") || str.contains("www")
}

fn get_rubin_config(repo: &Repo) -> Result<RubinConfig, RubinError> {
    let cargo_contents = repo
        .get_file("Cargo.toml")
        .map_or(Err(RepoError::NotAValidRustProjectDir), |f| Ok(f))?;
    let cargo_contents = cargo_contents
    .parse::<toml::Table>()
    .map_or(Err(CargoError::CargoFileIsntValidToml), |f| Ok(f))?;
    let conf: RubinConfig = RubinConfig::try_from(cargo_contents)?;
    Ok(conf)
}

fn url2repo(url: String) -> Repo {
    if url.contains(GithubProvider::domain()) {
        Repo::<GithubProvider>::try_new(url).expect("This is not a valid github repo")
    } else {
        panic!("Not a valid git provider url.");
    }
}

fn installation_name2repo_url(name: String, force_url: bool) -> Result<String, RubinError> {
    let is_url = is_url(&name) || force_url;

    if is_url {
        return Ok(name);
    }

    todo!("Handle binary database indexing...");
}
