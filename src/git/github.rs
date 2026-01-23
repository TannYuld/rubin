use crate::{fetch, git::GitProvider};

// static GITHUB_API_ENDPOINT: &'static str = "api.github.com";
static RAW_GITHUB_ENDPOINT: &'static str = "raw.githubusercontent.com";
static RAW_GITHUB_EXTRAS: &'static str = "refs/heads";
static GITHUB_DOMAIN: &'static str = "github.com";

#[derive(Debug)]
pub struct GithubProvider {}

impl GitProvider for GithubProvider {
    fn raw_src_endpoint() -> &'static str {
        RAW_GITHUB_ENDPOINT
    }

    fn domain() -> &'static str {
        GITHUB_DOMAIN
    }

    fn url2raw_src_url(url: &str, branch: &str) -> Option<String> {
        let mut info = get_info(url)?;
        let username = info.next()?;
        let repo = info.next()?;

        Some(format!(
            "https://{}/{}/{}/{}/{}",
            RAW_GITHUB_ENDPOINT, username, repo, RAW_GITHUB_EXTRAS, branch
        ))
    }

    fn get_branch_from_url(url: &str) -> Option<String> {
        let mut info = get_info(url)?.skip(3);
        info.next().map(|f| f.to_string())
        .or_else(|| {
            fetch::get_default_branch(url).map_or(None, |f| Some(f))
        })
    }
    
    fn repo_name(url: &str) -> Option<String> {
        let mut info = get_info(url)?.skip(1);
        info.next().map(|f| f.to_string())
    }
    
    fn repo_url(mut url: &str) -> String {
        if url.starts_with("https://") {
            let (_, res) = url.split_at(8);
            url = res;
        }
        if url.starts_with("http://") {
            let (_, res) = url.split_at(7);
            url = res;
        }
        let mut res = url.split('/').take(3).collect::<Vec<_>>().join("/");
        res.insert_str(0, "https://");
        res
    }
}

fn get_info<'a>(url: &'a str) -> Option<std::iter::Skip<std::str::Split<'a, &'a str>>> {
    let url_lowercase = url.to_lowercase();
    let git_index = url_lowercase.find(GITHUB_DOMAIN)? + GITHUB_DOMAIN.len();

    let (_, res) = url.split_at(git_index);

    Some(res.split("/").skip(1))
}
