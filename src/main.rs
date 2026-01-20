use clap::{Parser, arg, command};

use crate::git::{GitProvider, Repo, github::GithubProvider};

mod git;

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
    let cli = Cli::parse();
    match cli {
        Cli::Install { name, force_url } => {
            install_binary(name, force_url.unwrap_or_default());
        },
        Cli::Delete => todo!(),
        Cli::List => todo!(),
        Cli::Update => todo!(),
        Cli::Upgrade => todo!(),
        Cli::Clear => todo!(),
    }

    println!("Hello, world!");
}

fn install_binary(name: String, force_url: bool) {
    let is_url = is_url(&name) || force_url;

    if is_url {
        install_binary_via_url(name);
    }
}

fn install_binary_via_url(url: String) {
    let repo = url2repo(url);
    println!("{:?}", repo.get_file("LICENSE"));
}

fn is_url(str: &str) -> bool {
    str.starts_with("http") || str.contains("github") || str.contains(".com") || str.contains("www")
}

fn url2repo(url: String) -> Repo {
    if url.contains(GithubProvider::domain()) {
        Repo::<GithubProvider>::try_new(url).expect("This is not a valid github repo")
    } else {
        panic!("Not a valid git provider url.");
    }
}
