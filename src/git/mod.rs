use std::{borrow::Cow, fmt::Debug, marker::PhantomData, sync::LazyLock};

use reqwest::blocking::Client;

use crate::git::github::GithubProvider;

pub mod github;

static CLIENT: LazyLock<Client> = LazyLock::new(|| {
    reqwest::blocking::Client::builder()
        .user_agent("rubin/1.0")
        .build()
        .expect("Failed to create reqest client")
});

pub trait GitProvider: Debug {
    fn default_branch(url: &str) -> Option<String>;
    fn get_branch_from_url(url: &str) -> Option<String>;

    fn api_endpoint() -> &'static str;
    fn raw_src_endpoint() -> &'static str;
    fn domain() -> &'static str;

    fn url2raw_src_url(url: &str, branch: &str) -> Option<String>;
    // fn branch_exist(branch: &str) -> bool;
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Repo<T = GithubProvider>
where
    T: GitProvider,
{
    branch: String,
    url: String,
    raw_src_url: String,
    _phantom: PhantomData<T>,
}

impl<T> Repo<T>
where
    T: GitProvider,
{
    pub fn try_new(url: String) -> Option<Repo> {
        let branch = if let Some(branch) = T::get_branch_from_url(&url) {
            branch
        } else if let Some(branch) = T::default_branch(&url) {
            branch
        } else {
            panic!("Cannot determine branch from given url.");
        };

        let url = url;
        let raw_src_url = T::url2raw_src_url(&url, &branch)?;
        Some(Repo {
            branch,
            url,
            raw_src_url,
            _phantom: PhantomData,
        })
    }

    // pub fn switch_branch(&mut self, branch: Cow<'static, str>) -> bool {
    //     if T::branch_exist(&branch) {
    //         self.branch = branch.to_string();

    //         // If a Repo object could be created, that means that
    //         // endpoint match to be able to create a raw source url. So unwraping is safe
    //         self.raw_src_url = T::url2raw_src_url(&self.url, &self.branch).unwrap();
    //         return true;
    //     }

    //     false
    // }

    pub fn get_file<'a, F: Into<Cow<'a, str>>>(&self, file_name: F) -> Option<String> {
        let res = CLIENT
            .get(format!("{}{}", &self.raw_src_url, file_name.into()))
            .send()
            .map_or(None, |res| Some(res))?;

        res.text().map_or(None, |res| Some(res))
    }
}
