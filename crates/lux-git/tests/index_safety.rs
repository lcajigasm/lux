//! Exercise real on-disk index writes and verify rejected requests leave
//! the working file, index and HEAD unchanged.
use gix::index::entry::{Flags, Mode, Stage, Stat};
use lux_git::{commit, gix, staging};
use std::{fs, path::Path};

fn fixture() -> (tempfile::TempDir, gix::Repository) {
    let dir = tempfile::tempdir().unwrap();
    let repo = gix::init(dir.path()).unwrap();
    fs::write(dir.path().join("a"), b"a\r\nb\r\nc").unwrap();
    staging::stage(&repo, Path::new("a")).unwrap();
    commit::commit(&repo, "base", "Test", "test@example.org").unwrap();
    (dir, repo)
}

fn index_bytes(repo: &gix::Repository) -> Vec<u8> {
    let index = repo.open_index().unwrap();
    let entry = index.entry_by_path("a".into()).unwrap();
    repo.find_blob(entry.id).unwrap().data.clone()
}

#[test]
fn partial_stage_and_unstage_preserve_crlf_and_unterminated_last_line() {
    let (dir, repo) = fixture();
    let path = Path::new("a");
    fs::write(dir.path().join(path), b"A\r\nb\r\nC").unwrap();
    let changes = staging::unstaged_hunks(&repo, path).unwrap();
    assert_eq!(changes.len(), 2);
    staging::stage_hunk(&repo, path, &changes[0]).unwrap();
    assert_eq!(index_bytes(&repo), b"A\r\nb\r\nc");
    assert!(staging::stage_hunk(&repo, path, &changes[0]).is_err());
    staging::unstage_hunk(&repo, path, &changes[0]).unwrap();
    assert_eq!(index_bytes(&repo), b"a\r\nb\r\nc");
    staging::stage(&repo, path).unwrap();
    staging::unstage(&repo, path).unwrap();
    assert_eq!(index_bytes(&repo), b"a\r\nb\r\nc");
    assert_eq!(fs::read(dir.path().join(path)).unwrap(), b"A\r\nb\r\nC");
}

#[test]
fn staged_deletion_survives_commit_and_amend() {
    let (_dir, repo) = fixture();
    let mut index = repo.open_index().unwrap();
    index.remove_entries(|_, _, _| true);
    index.remove_tree();
    index.write(Default::default()).unwrap();
    let id = commit::commit(&repo, "remove a", "Test", "test@example.org").unwrap();
    assert!(
        repo.find_commit(id)
            .unwrap()
            .tree()
            .unwrap()
            .lookup_entry_by_path("a")
            .unwrap()
            .is_none()
    );
    let id = commit::amend(&repo, Some("delete a"), "Editor", "editor@example.org").unwrap();
    let amended = repo.find_commit(id).unwrap();
    assert_eq!(amended.author().unwrap().name, "Test");
    assert!(
        amended
            .tree()
            .unwrap()
            .lookup_entry_by_path("a")
            .unwrap()
            .is_none()
    );
}

#[test]
fn unresolved_rename_delete_and_binary_entries_are_never_flattened() {
    for paths in [
        vec![("a", Stage::Base), ("b", Stage::Ours), ("c", Stage::Theirs)],
        vec![("a", Stage::Base), ("a", Stage::Theirs)],
        vec![("a", Stage::Base), ("a", Stage::Ours), ("a", Stage::Theirs)],
    ] {
        let (dir, repo) = fixture();
        let mut index = repo.open_index().unwrap();
        index.remove_entries(|_, _, _| true);
        for (path, stage) in paths {
            let id = repo.write_blob([0, stage as u8]).unwrap().detach();
            index.dangerously_push_entry(
                Stat::default(),
                id,
                Flags::from_stage(stage),
                Mode::FILE,
                path.into(),
            );
        }
        index.sort_entries();
        index.remove_tree();
        index.write(Default::default()).unwrap();
        let before = fs::read(repo.index_path()).unwrap();
        let head = repo.head_id().unwrap().detach();
        assert!(staging::stage(&repo, Path::new("a")).is_err());
        assert!(staging::unstage(&repo, Path::new("a")).is_err());
        assert!(commit::commit(&repo, "refuse", "Test", "test@example.org").is_err());
        assert!(commit::amend(&repo, None, "Test", "test@example.org").is_err());
        assert_eq!(fs::read(repo.index_path()).unwrap(), before);
        assert_eq!(repo.head_id().unwrap().detach(), head);
        assert_eq!(fs::read(dir.path().join("a")).unwrap(), b"a\r\nb\r\nc");
    }
}

#[test]
fn missing_identity_and_active_hooks_block_writes() {
    let (_dir, repo) = fixture();
    let head = repo.head_id().unwrap().detach();
    assert!(commit::commit(&repo, "test", " ", "test@example.org").is_err());
    assert!(commit::amend(&repo, None, "Example", "").is_err());
    let hook = repo.common_dir().join("hooks/pre-commit");
    fs::create_dir_all(hook.parent().unwrap()).unwrap();
    fs::write(&hook, b"#!/bin/sh\nexit 1\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let error = commit::commit(&repo, "test", "Example", "test@example.org").unwrap_err();
    assert!(error.to_string().contains("hook"));
    assert!(commit::amend(&repo, None, "Example", "test@example.org").is_err());
    assert_eq!(repo.head_id().unwrap().detach(), head);
}
