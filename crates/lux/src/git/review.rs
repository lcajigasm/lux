//! Review views are calculated on the Git worker. Their UI receives a
//! result only if the tab and original buffer revision still match.
use super::{discover_repo, snapshot::head_blob};
use lux_git::diff_view::{SideBySideLineKind, side_by_side};
use std::fmt::Write as _;
use std::path::Path;

pub(super) fn split_diff(
    root: &Path,
    file: &Path,
    working: &str,
) -> Result<(String, String), String> {
    let repo = discover_repo(root).ok_or("Not a Git repository")?;
    let head = head_blob(&repo, file)?;
    if working.contains('\0') {
        return Err("Cannot display a binary file as a text diff".into());
    }
    let mut left = String::new();
    let mut right = String::new();
    for row in side_by_side(&head, working) {
        for (line, dst, sign) in [(row.before, &mut left, '-'), (row.after, &mut right, '+')] {
            if let Some(line) = line {
                let mark = if line.kind == SideBySideLineKind::Changed {
                    sign
                } else {
                    ' '
                };
                let _ = writeln!(dst, "{mark}{:>5}  {}", line.number, line.text);
            } else {
                dst.push('\n');
            }
        }
    }
    Ok((left, right))
}

/// Map a working-copy line back to HEAD. A new or modified line has no
/// committed author, even when it occupies a previous line's position.
pub(super) fn blame_line(
    root: &Path,
    file: &Path,
    working: &str,
    line: u32,
) -> Result<String, String> {
    let repo = discover_repo(root).ok_or("Not a Git repository")?;
    let head = head_blob(&repo, file)?;
    let mut original = i64::from(line);
    for hunk in lux_git::gutter::diff_hunks(&head, working) {
        if line < hunk.after_start {
            break;
        }
        if line < hunk.after_start + hunk.after_len {
            return Ok("Uncommitted change".into());
        }
        original += i64::from(hunk.before_len) - i64::from(hunk.after_len);
    }
    let id = repo.head_id().map_err(|e| e.to_string())?.detach();
    let hunks = lux_git::blame::blame_by_commit(&repo, file, id).map_err(|e| e.to_string())?;
    let hunk = hunks
        .iter()
        .find(|h| (i64::from(h.start_line)..i64::from(h.start_line + h.len)).contains(&original))
        .ok_or("No committed line at this position")?;
    let commit = repo
        .find_commit(hunk.commit_id)
        .map_err(|e| e.to_string())?;
    let author = commit.author().map_err(|e| e.to_string())?;
    let message = commit.message().map_err(|e| e.to_string())?;
    Ok(format!(
        "{} · {} · {}",
        &hunk.commit_id.to_string()[..7],
        author.name,
        message.title
    ))
}

/// URLs and authentication diagnostics can contain credentials. Never
/// forward a raw transport failure to an announcement, status or log.
pub(super) fn safe_error(message: String) -> String {
    let lower = message.to_ascii_lowercase();
    if [
        "authentication",
        "permission denied",
        "unauthorized",
        "forbidden",
        "credential",
        "token=",
        "authorization:",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
    {
        return "Git access denied. Check repository permissions and your credential manager"
            .into();
    }
    if [
        "could not resolve",
        "timed out",
        "connection refused",
        "network is unreachable",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
    {
        return "Git connection failed. Check your network and the remote host".into();
    }
    if lower.contains("://")
        || lower.contains('@')
        || lower.contains("remote:")
        || lower.contains("bearer ")
    {
        return "Git operation failed. Check the configured remote and repository access".into();
    }
    message
}
