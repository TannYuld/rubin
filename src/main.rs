use std::{
    fmt::format,
    fs::{self, remove_dir_all},
    ops::Deref,
    path::{Path, PathBuf},
    process,
    sync::LazyLock,
};

use clap::{Parser, arg, command};
use console::Term;
use dialoguer::{Confirm, theme::ColorfulTheme};
use directories_next::ProjectDirs;

use crate::{
    config::{CargoTomlRoot, cargo::CargoConfig, rubin::RubinConfig},
    error::{CargoError, RepoError, RubinError},
    git::{GitProvider, Repo, github::GithubProvider},
    util::SourceCodePath,
};

mod config;
mod error;
mod fetch;
mod git;
mod util;

#[derive(Parser)]
#[command(version, about, long_about = None)]
enum Cli {
    Install {
        name: String,

        #[arg(short = 'u', long = "URL", value_name = "URL")]
        force_url: bool,
    },
    Delete,
    List,
    Update,
    Upgrade,
    Clear,
}

fn main() {
    ctrlc::set_handler(move || {})
    .expect("Error setting Ctrl-C handler");

    let cli = Cli::parse();
    let res = match cli {
        Cli::Install { name, force_url } => install_binary_command(name, force_url),
        Cli::Delete => todo!(),
        Cli::List => todo!(),
        Cli::Update => todo!(),
        Cli::Upgrade => todo!(),
        Cli::Clear => todo!(),
    };

    // res.unwrap();

    match res {
        Ok(_) => {
            println!("Operation succesfully finished");
        }
        Err(e) => {
            eprintln!("{e}");
        }
    }
    show_cursor();
    // let mut kaka = (&TEMP_PATH).to_path_buf();
    // kaka.push("bitss-2026-01-21-145149");
    // println!("{:?}", kaka);
    // fetch::download_source_code("https://github.com/tannyuld/bitss", &kaka, None).unwrap();
    // println!("There exist an cached version of this version, ({}{})", console::style(format!("{}-", "bitss")).cyan(), console::style(format!("{}", "0.1.0")).cyan().bold());

    // let kaka = fetch::get_default_branch("https://github.com/tannyuld/bitss").unwrap();
    // println!("{kaka}");
    // println!("Hello, world!");
}

fn show_cursor() {
    let term = Term::stdout();
    let _ = term.show_cursor();
}

fn install_binary_command(name: String, force_url: bool) -> Result<(), RubinError> {
    // Check if given repo a rubin repo
    let url = installation_name2repo_url(name, force_url)?;
    let repo = url2repo(url)?;
    let cargo_contents = repo
        .get_file("Cargo.toml")
        .map_or(Err(RepoError::NotAValidRustProjectDir), |f| Ok(f))?;
    let cargo_toml_root = CargoTomlRoot::try_from(cargo_contents.as_str())?;
    let rubin_config: RubinConfig = cargo_toml_root.clone().into();
    let cargo_config: CargoConfig = cargo_toml_root.into();

    // Check if there is a prebuild binary, if so use it.
    if rubin_config.has_prebuild_for_this_system() {
    } else {
        // Determin the name of the folder for the source code from Cargo.toml with that specific version
        let source_code_path = SourceCodePath::new(&cargo_config);

        // If the soruce code file exist ask if it should be used or be cleared and re-downloaded
        let source_code_exist = source_code_path.exist_match_versions(&cargo_config);

        //Download block
        'download_block: {
            if source_code_exist {
                println!(
                    "There exist an cached version of this version, ({}{}).\n(Y)es: Using cahced one, because source code will not be re-downloaded it performs faster.\n(N)o: Deleting cached one and re-downloading.",
                    console::style(format!("{}-", cargo_config.crate_name)).cyan(),
                    console::style(format!("{}", cargo_config.version))
                        .cyan()
                        .bold()
                );
                let use_cache = Confirm::with_theme(&ColorfulTheme::default())
                    .with_prompt("Do you want to use cached one?")
                    .interact()
                    .map_err(|_| RubinError::Message(String::from("\nOperation aborted")))?;

                if use_cache {
                    break 'download_block;
                } else {
                    std::fs::remove_dir_all(&source_code_path)
                        .map_err(|e| RubinError::IoError(e))?;
                }
            }

            download_source_code(&repo, &source_code_path)?;
        }
    }

    // Compile code

    // delete or not delete source code

    // automaticly make a shortcut to bin so that it can be used in cli

    // create the correct rubin.toml file

    // Inform the user that installation is completed.

    // let url = installation_name2repo_url(name, force_url)?;
    // let repo = url2repo(url);
    // let config = get_rubin_config(&repo)?;

    // let path2binary = if config.has_prebuild_for_this_system() {
    //     todo!("there is a prebuilt binary, download that instead.")
    // } else {
    //     let path2soruce_code: PathBuf = repo.get_source_code((&TEMP_PATH).to_path_buf())?;
    //     let path2compiled_binary = compile_soruce_code(path2soruce_code)?;
    //     path2compiled_binary
    // };

    // println!("path2binary: {:?}", path2binary);

    Ok(())
}

fn download_source_code(repo: &Repo, source_code_path: &SourceCodePath) -> Result<(), RubinError> {
    let clear_after_installation = Confirm::with_theme(&ColorfulTheme::default())
        .with_prompt(
            "Perform auto-clear after installation process? (by removing cached source code)",
        )
        .interact()
        .map_err(|_| RubinError::Message(String::from("\nOperation aborted")))?;

    repo.get_source_code(&source_code_path)?;

    if clear_after_installation {
        remove_dir_all(source_code_path).unwrap();
    }

    Ok(())
}

fn compile_soruce_code(path2soruce_code: PathBuf) -> Result<PathBuf, RubinError> {
    todo!("Source code compliation")
}

fn is_url(str: &str) -> bool {
    str.starts_with("http") || str.contains("github") || str.contains(".com") || str.contains("www")
}

fn url2repo(url: String) -> Result<Repo, RubinError> {
    Ok(if url.contains(GithubProvider::domain()) {
        Repo::<GithubProvider>::try_new(url).expect("This is not a valid github repo")
    } else {
        return Err(RepoError::NotAValidGitProvider(url).into());
    })
}

fn installation_name2repo_url(name: String, force_url: bool) -> Result<String, RubinError> {
    let is_url = is_url(&name) || force_url;

    if is_url {
        return Ok(name);
    }

    todo!("Handle binary database indexing...");
}
