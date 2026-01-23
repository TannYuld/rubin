use std::{
    fs,
    num::NonZero,
    path::PathBuf,
    sync::{LazyLock, atomic::AtomicBool},
};

use gix::{
    Repository,
    bstr::BString,
    progress,
    protocol::handshake,
    refspec::RefSpec,
    remote::{
        Direction,
        fetch::{Outcome, Shallow},
        ref_map::Options,
    },
};
use reqwest::blocking::Client;

use crate::error::{FileSystemError, RepoError, RubinError};

use gix::bstr::ByteSlice;

pub static CLIENT: LazyLock<Client> = LazyLock::new(|| {
    reqwest::blocking::Client::builder()
        .user_agent("rubin/1.0")
        .build()
        .expect("Failed to create reqwest client.")
});

// pub fn fetch_from_source(
//     url: String
// ) -> Result<PathBuf, RubinError> {
//     let response = CLIENT
//         .get(&url)
//         .send()
//         .map_err(|_| RepoError::CantDownloadFromSource(url))?;
//     if response.status().is_success() {}
//     todo!();
// }

// pub fn download_source_code(
//     repo_url: &str,
//     path2save_on_disk: &PathBuf,
//     branch_name: Option<String>,
// ) -> Result<(), RubinError> {
//     // 1. Prepare the Clone
//     let mut prepare = gix::prepare_clone(repo_url, path2save_on_disk)
//         .map_err(|e| RubinError::GitCloneError(e))?
//         .with_shallow(gix::remote::fetch::Shallow::DepthAtRemote(
//             std::num::NonZero::new(1).unwrap(),
//         ));

//     // 2. Configure Remote & Refspecs
//     prepare = prepare.configure_remote(move |remote| {
//         let refspec = if let Some(ref branch) = branch_name {
//             // Map remote branch to a local tracking ref
//             format!("refs/heads/{0}:refs/remotes/origin/{0}", branch)
//         } else {
//             // Default behavior: map remote HEAD to local origin/HEAD
//             "HEAD:refs/remotes/origin/HEAD".to_string()
//         };
//         let bs:BString = refspec.into();

//         Ok(remote
//             .with_fetch_tags(gix::remote::fetch::Tags::None)
//             .with_refspecs(vec![bs], gix::remote::Direction::Fetch)?)
//     });

//     let can_interrupt = std::sync::atomic::AtomicBool::new(false);

//     // 3. FETCH ONLY (Break the chain here)
//     // We fetch the data, but we don't let gix try to checkout 'main' automatically.
//     let (mut checkout, _outcome): (Repository, Outcome) = prepare
//         .fetch_only(progress::Discard, &can_interrupt)
//         .map_err(|e| RubinError::GitFetchError(e))?;

//     // 4. POINT HEAD TO THE CORRECT COMMIT
//     if let Some(branch) = branch_name {
//         let repo = checkout.main_repo().unwrap();

//         // Construct the reference name we just fetched (e.g., refs/remotes/origin/my-branch)
//         let remote_ref_name = format!("refs/remotes/origin/{}", branch);

//         // Find the commit ID that this reference points to
//         let commit_id = repo
//             .find_reference(&remote_ref_name)
//             .map_err(|_| {
//                 RepoError::RemoteRefError(format!("Could not find fetched branch: {}", branch))
//             })?
//             .target()
//             .id();

//         // Set HEAD to this commit (Detached HEAD state)
//         // This tells the checkout operation "This is the commit I want on disk"
//         use gix::head::Kind;
//         repo.head(Kind::Detached {
//             target: commit_id.into(),
//             peeled: todo!(),
//         }).unwrap();
//     }

//     // 5. CHECKOUT
//     // Now that HEAD points to the right commit, checkout will extract the correct files.
//     let (_files, _outcome) = checkout
//         .(progress::Discard, &can_interrupt)
//         .map_err(|e| RubinError::GitCheckoutError(e))?;

//     // 6. Cleanup .git folder
//     let git_dir = path2save_on_disk.join(".git");
//     if git_dir.exists() {
//         std::fs::remove_dir_all(git_dir).map_err(|e| RubinError::IoError(e))?;
//     }

//     Ok(())
// }

// pub fn download_source_code(repo_url: &str, path2save_on_disk: &PathBuf, branch_name: Option<String>) -> Result<(), RubinError> {
//     let branch = branch_name;

//     let mut prepare = gix::prepare_clone(repo_url, path2save_on_disk)
//         .map_err(|e| RubinError::GitCloneError(e))?
//         .with_shallow(gix::remote::fetch::Shallow::DepthAtRemote(NonZero::new(1).unwrap()));

//     // If a specific branch is requested, configure it
//     if let Some(branch_ref) = branch {
//         prepare = prepare.configure_remote(move |remote| {
//             Ok(remote
//                 .with_fetch_tags(gix::remote::fetch::Tags::None)
//                 .with_refspecs(
//                     vec![format!("+refs/heads/{0}:refs/remotes/origin/{0}", branch_ref).as_str()],
//                     gix::remote::Direction::Fetch,
//                 )?)
//         });
//     }

//     let can_interrupt = AtomicBool::new(false);

//     let mut fetch_options = Options::default();
//     fetch_options.extra_refspecs.push(...);

//     let (mut checkout, _outcome) = prepare
//         .with_fetch_options(fetch_options)
//         // .fetch_only(progress::Discard, &can_interrupt)
//         .fetch_then_checkout(progress::Discard, &can_interrupt)
//         .map_err(|e| RubinError::GitFetchError(e))?;

//     let (_files, _outcome) = checkout
//         .main_worktree(progress::Discard, &can_interrupt)
//         .map_err(|e| RubinError::GitCheckoutError(e))?;

//     let git_dir = path2save_on_disk.join(".git");
//     if git_dir.exists() {
//         std::fs::remove_dir_all(git_dir).map_err(|e| RubinError::IoError(e))?;
//     }

//     Ok(())
// }

pub fn download_source_code(
    repo_url: &str,
    path2save_on_disk: &PathBuf,
    branch_name: Option<&str>,
) -> Result<(), RubinError> {
    let mut prepare = gix::prepare_clone(repo_url, path2save_on_disk)?
        .with_ref_name(branch_name)
        .map_err(|e| RepoError::CantValidateRef(e))?
        .with_shallow(Shallow::DepthAtRemote(NonZero::new(1).unwrap()));

    let (mut checkout, _outcome) = prepare
        .fetch_then_checkout(gix::progress::Discard, &gix::interrupt::IS_INTERRUPTED)
        .map_err(|e| RubinError::GitFetchError(e))?;

    let (_repo, _outcome) = checkout
        .main_worktree(gix::progress::Discard, &gix::interrupt::IS_INTERRUPTED)
        .map_err(|e| RubinError::GitCheckoutError(e))?;

    let git_dir = path2save_on_disk.join(".git");
    if git_dir.exists() {
        std::fs::remove_dir_all(git_dir).map_err(|e| RubinError::IoError(e))?;
    }

    Ok(())
}

// pub fn download_source_code(repo_url: &str, path2save_on_disk: &PathBuf, branch_name: Option<String>) -> Result<(), RubinError> {
//     let branch = if let Some(branch) = branch_name {
//         format!("refs/heads/{0}:refs/remotes/origin/{0}", branch)
//     }else {"HEAD:refs/remotes/origin/HEAD".to_string()};

//     let mut prepare: gix::clone::PrepareFetch = gix::prepare_clone(repo_url, path2save_on_disk)
//         .map_err(|e| RubinError::GitCloneError(e))?
//         .with_shallow(gix::remote::fetch::Shallow::DepthAtRemote(NonZero::new(1).unwrap()))
//         .configure_remote(move |remote| {
//             Ok(remote
//                 .with_fetch_tags(gix::remote::fetch::Tags::None)
//                 .with_refspecs(
//                     vec![branch.as_str()],
//                     gix::remote::Direction::Fetch,
//                 )?)
//         });

//     let can_interrupt = AtomicBool::new(false);

//     let (mut checkout, _outcome) = prepare.fetch_then_checkout(
//         progress::Discard,
//         &can_interrupt
//     ).map_err(|e| RubinError::GitFetchError(e))?;

//     let (_files, _outcome) = checkout.main_worktree(
//         progress::Discard,
//         &can_interrupt
//     ).map_err(|e| RubinError::GitCheckoutError(e))?;

//     let git_dir = path2save_on_disk.join(".git");
//     if git_dir.exists() {
//         std::fs::remove_dir_all(git_dir).map_err(|e| RubinError::IoError(e))?;
//     }

//     Ok(())
// }

pub fn get_default_branch(repo_url: &str) -> Result<String, RubinError> {
    let tmp_dir = tempfile::tempdir().map_err(|e| FileSystemError::CannotCreateTempFile(e))?;
    let repo = gix::init_bare(tmp_dir.path()).map_err(|e| RepoError::CantCreateBareRepo(e))?;

    let mut remote = repo
        .remote_at(repo_url)
        .map_err(|e| RepoError::CantEstablishRemoteConnection(e))?;
    remote
        .replace_refspecs(Some("HEAD:refs/remotes/origin/HEAD"), Direction::Fetch)
        .unwrap();

    let connection = remote.connect(Direction::Fetch).unwrap();

    let ref_map = connection
        .ref_map(gix::progress::Discard, Default::default())
        .unwrap();

    let head_ref = ref_map
        .remote_refs
        .iter()
        .find(|r| extract_ref_name(r) == "HEAD");

    match head_ref {
        Some(r) => match r {
            handshake::Ref::Symbolic { target, .. } => {
                let target_str = target.as_bstr().to_string();
                let branch_name = target_str
                    .strip_prefix("refs/heads/")
                    .unwrap_or(&target_str)
                    .to_string();
                Ok(branch_name)
            }
            _ => Err(RepoError::RemoteHEADIsNotSymbolicRef.into()),
        },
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
