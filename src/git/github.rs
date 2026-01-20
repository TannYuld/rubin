use crate::git::{CLIENT, GitProvider};

static GITHUB_API_ENDPOINT: &'static str = "api.github.com";
static RAW_GITHUB_ENDPOINT: &'static str = "raw.githubusercontent.com";
static RAW_GITHUB_EXTRAS: &'static str = "refs/heads";
static GITHUB_DOMAIN: &'static str = "github.com";

#[derive(Debug)]
pub struct GithubProvider {}

impl GitProvider for GithubProvider {
    fn api_endpoint() -> &'static str {
        GITHUB_API_ENDPOINT
    }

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
            "https://{}/{}/{}/{}/{}/",
            RAW_GITHUB_ENDPOINT, username, repo, RAW_GITHUB_EXTRAS, branch
        ))
    }

    fn get_branch_from_url(url: &str) -> Option<String> {
        let mut info = get_info(url)?.skip(3);
        info.next().map(|f| f.to_string())
    }

    fn default_branch(url: &str) -> Option<String> {
        let mut info = get_info(url)?;
        let username = info.next()?;
        let repo = info.next()?;

        let res = CLIENT
            .get(format!(
                "https://{}/repos/{}/{}",
                GITHUB_API_ENDPOINT, username, repo
            ))
            .send()
            .map_or(None, |f| Some(f))?
            .text()
            .map_or(None, |f| Some(f))?;

        let parsed_json = json::parse(&res).map_or(None, |f| Some(f))?;

        Some(parsed_json["default_branch"].to_string())
    }
}

fn get_info<'a>(url: &'a str) -> Option<std::iter::Skip<std::str::Split<'a, &'a str>>> {
    let url_lowercase = url.to_lowercase();
    let git_index = url_lowercase.find(GITHUB_DOMAIN)? + GITHUB_DOMAIN.len();

    let (_, res) = url.split_at(git_index);

    Some(res.split("/").skip(1))
}
