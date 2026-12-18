//! Worker-side two-phase project replacement. Validate every selected line,
//! stage siblings, then install them. Restore committed siblings if a later
//! write fails. A concurrent external edit always takes precedence on rollback.
use super::{ReplacementHunk, ReplacementPreview};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use tempfile::NamedTempFile;

const LIMIT: u64 = 10 * 1024 * 1024;
const BATCH_LIMIT: usize = 128 * 1024 * 1024;

struct Staged {
    path: PathBuf,
    before: String,
    after: String,
    file: NamedTempFile,
}

fn read(path: &Path) -> io::Result<String> {
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.is_file() || metadata.permissions().readonly() || metadata.len() >= LIMIT {
        return Err(io::Error::other(
            "expected a writable regular file under 10 MiB",
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if metadata.nlink() != 1 {
            return Err(io::Error::other("cannot replace a hard-linked file"));
        }
    }
    let mut text = String::new();
    fs::File::open(path)?
        .take(LIMIT)
        .read_to_string(&mut text)?;
    if text.len() as u64 != metadata.len() || text.contains('\0') {
        return Err(io::Error::other("binary file or size changed"));
    }
    Ok(text)
}

fn stage(path: &Path, content: &str) -> io::Result<NamedTempFile> {
    let parent = path.parent().ok_or_else(|| io::Error::other("no parent"))?;
    let mut tmp = NamedTempFile::new_in(parent)?;
    tmp.write_all(content.as_bytes())?;
    tmp.as_file()
        .set_permissions(fs::metadata(path)?.permissions())?;
    tmp.as_file().sync_all()?;
    Ok(tmp)
}

fn install(path: &Path, expected: &str, tmp: NamedTempFile) -> io::Result<()> {
    if read(path)? != expected {
        return Err(io::Error::other("changed after preview"));
    }
    tmp.persist(path).map_err(|e| e.error)?;
    Ok(())
}

impl ReplacementPreview {
    /// Reject the entire selection on a conflict, including dirty editor tabs.
    /// Call on an I/O worker with the paths captured at confirmation.
    pub fn apply_checked(&self, dirty: &[PathBuf]) -> Result<usize, String> {
        self.commit_with(dirty, install)
    }

    fn commit_with(
        &self,
        dirty: &[PathBuf],
        mut commit: impl FnMut(&Path, &str, NamedTempFile) -> io::Result<()>,
    ) -> Result<usize, String> {
        let dirty: HashSet<_> = dirty
            .iter()
            .map(|p| p.canonicalize().unwrap_or_else(|_| p.clone()))
            .collect();
        let mut files: BTreeMap<&Path, BTreeMap<u64, &ReplacementHunk>> = BTreeMap::new();
        for h in self.accepted_hunks() {
            if h.line_number == 0
                || files
                    .entry(&h.path)
                    .or_default()
                    .insert(h.line_number, h)
                    .is_some()
            {
                return Err(format!("Invalid or repeated line in {}", h.path.display()));
            }
        }
        let mut staged = Vec::new();
        let mut total = 0;
        for (path, mut changes) in files {
            let fail = |e: io::Error| format!("{}: {e}", path.display());
            if dirty.contains(&path.canonicalize().map_err(fail)?) {
                return Err(format!(
                    "Save or revert {} before replacing",
                    path.display()
                ));
            }
            let before = read(path).map_err(fail)?;
            let mut after = String::with_capacity(before.len());
            for (idx, line) in before.split_inclusive('\n').enumerate() {
                if let Some(h) = changes.remove(&(idx as u64 + 1)) {
                    if line != h.before {
                        return Err(format!("{} changed on line {}", path.display(), idx + 1));
                    }
                    after.push_str(&h.after);
                } else {
                    after.push_str(line);
                }
                if after.len() as u64 >= LIMIT {
                    return Err(format!(
                        "Replacement exceeds size limit in {}",
                        path.display()
                    ));
                }
            }
            if !changes.is_empty() {
                return Err(format!("Missing line in {}", path.display()));
            }
            if after == before {
                continue;
            }
            total += before.len() + after.len();
            if total > BATCH_LIMIT {
                return Err("Selection too large. Narrow the search.".into());
            }
            let file = stage(path, &after).map_err(fail)?;
            staged.push(Staged {
                path: path.to_owned(),
                before,
                after,
                file,
            });
        }
        let mut done: Vec<(PathBuf, String, String)> = Vec::new();
        for Staged {
            path,
            before,
            after,
            file,
        } in staged
        {
            if let Err(e) = commit(&path, &before, file) {
                let mut error = format!("Could not replace {}: {e}", path.display());
                for (p, old, new) in done.into_iter().rev() {
                    if let Err(e) = stage(&p, &old).and_then(|tmp| install(&p, &new, tmp)) {
                        error.push_str(&format!("; rollback failed for {}: {e}", p.display()));
                    }
                }
                return Err(error);
            }
            done.push((path, before, after));
        }
        Ok(done.len())
    }
}

#[cfg(test)]
mod tests {
    use super::super::HunkId;
    use super::*;
    #[test]
    fn preflight_and_rollback_preserve_unsaved_and_external_work() {
        let dir = tempfile::tempdir().unwrap();
        let mut p = ReplacementPreview::default();
        for (id, name) in ["a", "b"].into_iter().enumerate() {
            let path = dir.path().join(name);
            fs::write(&path, "old\r\n").unwrap();
            p.hunks.push(ReplacementHunk {
                id: HunkId(id),
                path,
                line_number: 1,
                before: "old\r\n".into(),
                after: "new\r\n".into(),
                accepted: true,
            });
        }
        let a = &p.hunks[0].path;
        let b = &p.hunks[1].path;
        assert!(p.apply_checked(std::slice::from_ref(b)).is_err());
        assert_eq!(read(a).unwrap(), "old\r\n");
        let failure = p.commit_with(&[], |path, expected, tmp| {
            if path == b {
                assert_eq!(read(a)?, "new\r\n");
                fs::write(b, "external")?;
            }
            install(path, expected, tmp)
        });
        assert!(failure.unwrap_err().contains("changed after preview"));
        assert_eq!(read(a).unwrap(), "old\r\n");
        assert_eq!(read(b).unwrap(), "external");
        assert!(p.apply_checked(&[]).is_err());
        fs::write(b, "old\r\n").unwrap();
        assert_eq!(p.apply_checked(&[]).unwrap(), 2);
        assert_eq!(read(b).unwrap(), "new\r\n");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
    }
}
