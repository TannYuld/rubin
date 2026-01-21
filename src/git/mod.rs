use std::{borrow::Cow, fmt::Debug, marker::PhantomData, path::PathBuf};

use chrono::Local;

use crate::{TEMP_PATH, error::RubinError, fetch, git::github::GithubProvider};

pub mod github;

pub trait GitProvider: Debug {
    fn get_branch_from_url(url: &str) -> Option<String>;
    fn raw_src_endpoint() -> &'static str;
    fn domain() -> &'static str;

    fn url2raw_src_url(url: &str, branch: &str) -> Option<String>;
    fn repo_name(url: &str) -> Option<String>;
    // fn branch_exist(branch: &str) -> bool;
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
        let url = url;

        let branch = T::get_branch_from_url(&url)?;
        let raw_src_url = T::url2raw_src_url(&url, &branch)?;

        Some(Repo {
            branch,
            name,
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

    pub fn get_file(&self, file_name: &str) -> Option<String> {
        let res = fetch::CLIENT
            .get(format!("{}/{}", &self.raw_src_url, file_name))
            .send()
            .map_or(None, |res| Some(res))?;

        res.text().map_or(None, |res| Some(res))
    }

    pub fn get_source_code(&self, download_path: PathBuf) -> Result<PathBuf, RubinError> {
        let download_adress = format!("{}.zip", self.raw_src_url);
        let download_name = format!(
            "{}-{}-{}.zip",
            self.name,
            self.branch,
            Local::now().format("%Y-%m-%d-%H%M%S")
        );

        let mut download_path: PathBuf = (&TEMP_PATH).to_path_buf();
        download_path.push(download_name);

        let zipped_source_code = fetch::download_from_soruce(download_adress, download_path)?;

        todo!("sd");

        // Ok(download_path)
    }
}
