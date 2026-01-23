use std::{num::NonZero, path::PathBuf, sync::{LazyLock, atomic::AtomicBool}};

use gix::{progress, protocol::handshake, remote::Direction};
use reqwest::blocking::Client;

use crate::error::{FileSystemError, RepoError, RubinError};

use gix::bstr::ByteSlice;

pub static CLIENT: LazyLock<Client> = LazyLock::new(|| {
    reqwest::blocking::Client::builder()
        .user_agent("rubin/1.0")
        .build()
        .expect("Failed to create reqwest client.")
});

pub fn fetch_from_source(
    url: String
) -> Result<PathBuf, RubinError> {
    let response = CLIENT
        .get(&url)
        .send()
        .map_err(|_| RepoError::CantDownloadFromSource(url))?;
    if response.status().is_success() {}
    todo!();
}

pub fn download_source_code(repo_url: &str, path2save_on_disk: &PathBuf, branch_name: Option<String>) -> Result<(), RubinError> {
    let branch = if let Some(branch) = branch_name {
        format!("refs/heads/{}:refs/remotes/origin/HEAD", branch)
    }else {"HEAD:refs/remotes/origin/HEAD".to_string()};

    let mut prepare: gix::clone::PrepareFetch = gix::prepare_clone(repo_url, path2save_on_disk)
        .map_err(|e| RubinError::GitCloneError(e))?
        .with_shallow(gix::remote::fetch::Shallow::DepthAtRemote(NonZero::new(1).unwrap()))
        .configure_remote(move |remote| {
            Ok(remote
                .with_fetch_tags(gix::remote::fetch::Tags::None)
                .with_refspecs(
                    vec![branch.as_str()],
                    gix::remote::Direction::Fetch,
                )?)
        });

    let can_interrupt = AtomicBool::new(false);
    
    let (mut checkout, _outcome) = prepare.fetch_then_checkout(
        progress::Discard, 
        &can_interrupt
    ).map_err(|e| RubinError::GitFetchError(e))?;

    let (_files, _outcome) = checkout.main_worktree(
        progress::Discard, 
        &can_interrupt
    ).map_err(|e| RubinError::GitCheckoutError(e))?;

    Ok(())
}

pub fn get_default_branch(repo_url: &str) -> Result<String, RubinError> {
    let tmp_dir = tempfile::tempdir().map_err(|e| FileSystemError::CannotCreateTempFile(e))?;
    let repo = gix::init_bare(tmp_dir.path()).map_err(|e| RepoError::CantCreateBareRepo(e))?;

    let mut remote = repo.remote_at(repo_url).map_err(|e| RepoError::CantEstablishRemoteConnection(e))?;
    remote.replace_refspecs(Some("HEAD:refs/remotes/origin/HEAD"), Direction::Fetch).unwrap();

    let connection = remote.connect(Direction::Fetch).unwrap();

    let ref_map = connection.ref_map(gix::progress::Discard, Default::default()).unwrap();

    let head_ref = ref_map.remote_refs.iter().find(|r| extract_ref_name(r) == "HEAD");

    match head_ref {
        Some(r) => {
            match r {
                handshake::Ref::Symbolic { target, .. } => {
                    let target_str = target.as_bstr().to_string();
                    let branch_name = target_str
                        .strip_prefix("refs/heads/")
                        .unwrap_or(&target_str)
                        .to_string();
                    Ok(branch_name)
                }
                _ => Err(RepoError::RemoteHEADIsNotSymbolicRef.into()),
            }
        }
        None => Err(RepoError::RemoteHasNotHEADRef.into()),
    }
}

fn extract_ref_name(r: &handshake::Ref) -> &gix::bstr::BStr {
    match r {
        handshake::Ref::Peeled { full_ref_name, .. } => full_ref_name.as_bstr(),
        handshake::Ref::Direct { full_ref_name, .. } => full_ref_name.as_bstr(),
        handshake::Ref::Symbolic { full_ref_name, .. } => full_ref_name.as_bstr(),
        handshake::Ref::Unborn { full_ref_name, .. } => full_ref_name.as_bstr(),
    }
}