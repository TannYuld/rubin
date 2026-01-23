use std::{borrow::Cow, fmt::Debug, marker::PhantomData, path::PathBuf};

use chrono::Local;

use crate::{error::RubinError, fetch, git::github::GithubProvider};

pub mod github;

pub trait GitProvider: Debug {
    fn get_branch_from_url(url: &str) -> Option<String>;
    fn raw_src_endpoint() -> &'static str;
    fn domain() -> &'static str;

    fn url2raw_src_url(url: &str, branch: &str) -> Option<String>;
    fn repo_name(url: &str) -> Option<String>;
    fn repo_url(url: &str) -> String;
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Repo<T = GithubProvider>
where
    T: GitProvider,
{
    branch: String,
    name: String,
    url: String,
    raw_src_url: String,
    _phantom: PhantomData<T>,
}

impl<T> Repo<T>
where
    T: GitProvider,
{
    pub fn try_new(url: String) -> Option<Repo> {
        let name = T::repo_name(&url)?;
        let repo_url = T::repo_url(&url);

        let branch = T::get_branch_from_url(&url)?;
        let raw_src_url = T::url2raw_src_url(&url, &branch)?;

        Some(Repo {
            url: repo_url,
            branch,
            name,
            raw_src_url,
            _phantom: PhantomData,
        })
    }

    pub fn get_file(&self, file_name: &str) -> Option<String> {
        let res = fetch::CLIENT
            .get(format!("{}/{}", &self.raw_src_url, file_name))
            .send()
            .map_or(None, |res| Some(res))?;

        res.text().map_or(None, |res| Some(res))
    }

    pub fn get_source_code(&self, download_path: &PathBuf) -> Result<(), RubinError> {
        fetch::download_source_code(&self.url, download_path, Some(&self.branch))?;
        Ok(())
    }
}
