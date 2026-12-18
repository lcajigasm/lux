//! Shared refusal paths for in-process Git writes. Never run arbitrary
//! repository hooks and never silently bypass a user's commit checks.
use crate::commit::CommitError;
use crate::staging::StagingError;

pub(crate) fn resolved(index: &gix::index::File) -> Result<(), StagingError> {
    if index.entries().iter().any(|entry| entry.stage_raw() != 0) {
        return Err(StagingError::Unmerged);
    }
    Ok(())
}

pub(crate) fn validate_commit(
    repo: &gix::Repository,
    name: &str,
    email: &str,
) -> Result<(), CommitError> {
    if name.trim().is_empty() || email.trim().is_empty() {
        return Err(CommitError::Policy(
            "Configure a Git author name and email before committing",
        ));
    }
    if repo.config_snapshot().string("core.hooksPath").is_some() {
        return Err(CommitError::Policy(
            "Custom Git hooks configured. Commit with Git to run the repository checks",
        ));
    }
    for name in [
        "pre-commit",
        "prepare-commit-msg",
        "commit-msg",
        "post-commit",
        "post-rewrite",
    ] {
        let path = repo.common_dir().join("hooks").join(name);
        let metadata = match std::fs::metadata(path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_) => {
                return Err(CommitError::Policy(
                    "Cannot verify Git hooks. Commit with Git",
                ));
            }
        };
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if metadata.permissions().mode() & 0o111 == 0 {
                continue;
            }
        }
        if metadata.is_file() {
            return Err(CommitError::Policy(
                "Active commit hook. Commit with Git to run the repository checks",
            ));
        }
    }
    if [
        "MERGE_HEAD",
        "CHERRY_PICK_HEAD",
        "REVERT_HEAD",
        "rebase-merge",
        "rebase-apply",
    ]
    .iter()
    .any(|name| repo.git_dir().join(name).try_exists().unwrap_or(true))
    {
        return Err(CommitError::Policy(
            "Finish the current Git operation before committing in Lux",
        ));
    }
    Ok(())
}

pub(crate) fn text(bytes: &[u8]) -> Result<String, StagingError> {
    if bytes.contains(&0) {
        return Err(StagingError::Binary);
    }
    String::from_utf8(bytes.to_vec()).map_err(|_| StagingError::Binary)
}
