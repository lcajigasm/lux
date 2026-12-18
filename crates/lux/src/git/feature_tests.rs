//! One test per git surface the editor exposes. Each one uses a real
//! temporary repository and the same functions the worker runs.

use std::path::Path;

use lux_core::buffer::Buffer;
use lux_git::gutter::HunkKind;

use super::refresh_git_state;
use super::snapshot::{self, file_shot};
use crate::app::App;

fn note_repo() -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().expect("tempdir");
    lux_git::gix::init(dir.path()).expect("init");
    let config = dir.path().join(".git/config");
    let mut text = std::fs::read_to_string(&config).unwrap();
    text.push_str("[user]\n\tname = Ada Lovelace\n\temail = ada@example.org\n");
    std::fs::write(&config, text).unwrap();
    let repo = lux_git::gix::open(dir.path()).expect("reopen");
    let file = dir.path().join("note.txt");
    std::fs::write(&file, "alpha\n").unwrap();
    lux_git::staging::stage(&repo, Path::new("note.txt")).unwrap();
    lux_git::commit::commit(&repo, "add note", "Lux Test", "lux-test@example.com").unwrap();
    std::fs::write(&file, "alpha\nbeta\n").unwrap();
    (dir, file)
}

fn app() -> App {
    App::new(include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec())
}

#[test]
fn gutter_marks_the_added_line() {
    let (dir, file) = note_repo();
    let shot = file_shot(Some(&file), "alpha\nbeta\n");
    assert_eq!(shot.repo_root.as_deref(), Some(dir.path()));
    assert!(
        shot.markers
            .iter()
            .any(|marker| marker.kind == HunkKind::Added),
        "{:?}",
        shot.markers
    );
}

#[test]
fn status_lists_the_changed_file() {
    let (dir, _) = note_repo();
    let status = snapshot::status_of(dir.path()).expect("status");
    assert!(
        status
            .files
            .iter()
            .any(|file| file.path.ends_with("note.txt")),
        "{:?}",
        status.files
    );
}

#[test]
fn branch_name_is_the_head() {
    let (_dir, file) = note_repo();
    let shot = file_shot(Some(&file), "alpha\nbeta\n");
    let name = shot.branch_name.expect("branch");
    assert!(name == "main" || name == "master", "{name}");
}

#[test]
fn diff_shows_the_added_line() {
    let (dir, _) = note_repo();
    let text = snapshot::diff_text(dir.path(), Path::new("note.txt")).expect("diff");
    assert!(text.lines().any(|line| line == "+beta"), "{text}");
}

#[test]
fn stage_hunk_records_that_hunk() {
    let (dir, file) = note_repo();
    let shot = file_shot(Some(&file), "alpha\nbeta\n");
    let hunk = shot.hunks[0];
    snapshot::stage_hunk_on_disk(dir.path(), &file, &hunk).expect("stage");
    let repo = lux_git::gix::open(dir.path()).unwrap();
    let index = repo.open_index().unwrap();
    let entry = index.entry_by_path("note.txt".into()).unwrap();
    let blob = repo.find_blob(entry.id).unwrap();
    assert_eq!(blob.data, b"alpha\nbeta\n");
}

#[test]
fn commit_writes_the_message() {
    let (dir, _file) = note_repo();
    let repo = lux_git::gix::open(dir.path()).unwrap();
    lux_git::staging::stage(&repo, Path::new("note.txt")).unwrap();
    drop(repo);
    snapshot::commit_index(dir.path(), "second").expect("commit");
    let repo = lux_git::gix::open(dir.path()).unwrap();
    let id = repo.head_id().unwrap();
    let commit = repo.find_commit(id.detach()).unwrap();
    let message = commit.message().unwrap();
    let title = std::str::from_utf8(message.title).unwrap_or("");
    assert!(title.starts_with("second"), "{title}");
    let author = commit.author().unwrap();
    assert_eq!(author.name, "Ada Lovelace");
    assert_eq!(author.email, "ada@example.org");
}

#[test]
fn commit_refuses_an_empty_message() {
    let (dir, _file) = note_repo();
    let error = snapshot::commit_index(dir.path(), "  \n").unwrap_err();
    assert!(error.contains("empty"), "{error}");
}

#[test]
fn blame_attributes_the_line() {
    let (dir, _) = note_repo();
    let text = snapshot::blame_text(dir.path(), Path::new("note.txt")).expect("blame");
    assert!(text.contains("1+"), "{text}");
    assert!(text.chars().next().unwrap().is_ascii_hexdigit());
}

#[test]
fn history_lists_the_commit() {
    let (dir, _) = note_repo();
    let text = snapshot::history_text(dir.path(), Path::new("note.txt")).expect("history");
    assert!(text.contains("add note"), "{text}");
}

#[test]
fn create_branch_keeps_a_dirty_file_and_moves_head() {
    let (dir, file) = note_repo();
    std::fs::write(&file, "alpha\nbeta\n").unwrap();
    let name = snapshot::create_branch(dir.path(), "topic").expect("create");
    assert_eq!(name, "topic");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "alpha\nbeta\n");
    let repo = lux_git::gix::open(dir.path()).unwrap();
    let head = repo.head_name().unwrap().unwrap();
    assert_eq!(head.shorten().to_string(), "topic");
}

#[test]
fn create_branch_keeps_a_dot_and_rejects_a_space() {
    let (dir, _) = note_repo();
    let name = snapshot::create_branch(dir.path(), "release-1.2").expect("dot");
    assert_eq!(name, "release-1.2");
    let error = snapshot::create_branch(dir.path(), "bad name").unwrap_err();
    assert!(!error.is_empty(), "{error}");
}

#[test]
fn switch_branch_refuses_a_dirty_worktree() {
    let (dir, file) = note_repo();
    let repo = lux_git::gix::open(dir.path()).unwrap();
    let initial = repo.head_name().unwrap().unwrap().shorten().to_string();
    drop(repo);
    snapshot::create_branch(dir.path(), "topic").unwrap();
    std::fs::write(&file, "alpha\nbeta\n").unwrap();
    let error = snapshot::switch_branch(dir.path(), &initial).unwrap_err();
    assert!(error.contains("Commit or discard"), "{error}");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "alpha\nbeta\n");
}

#[test]
fn switch_branch_checks_out_a_clean_tree() {
    let (dir, file) = note_repo();
    std::fs::write(&file, "alpha\n").unwrap();
    let repo = lux_git::gix::open(dir.path()).unwrap();
    let initial = repo.head_name().unwrap().unwrap().shorten().to_string();
    drop(repo);
    snapshot::create_branch(dir.path(), "topic").unwrap();
    std::fs::write(&file, "alpha\nonly-topic\n").unwrap();
    let repo = lux_git::gix::open(dir.path()).unwrap();
    lux_git::staging::stage(&repo, Path::new("note.txt")).unwrap();
    lux_git::commit::commit(&repo, "topic text", "Lux Test", "lux-test@example.com").unwrap();
    drop(repo);
    snapshot::switch_branch(dir.path(), &initial).expect("switch");
    let text = std::fs::read_to_string(&file).unwrap();
    assert_eq!(text, "alpha\n");
    snapshot::switch_branch(dir.path(), "topic").expect("back");
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        "alpha\nonly-topic\n"
    );
}

#[test]
fn a_modified_file_marks_itself_and_its_parent() {
    let files = vec![lux_git::diff_panel::ChangedFile {
        path: Path::new("src/note.txt").into(),
        status: lux_git::diff_panel::ChangeStatus::Modified,
    }];
    let marks = super::marks::tree_marks(Path::new("/repo"), &files, &[], &[]).marks;
    assert_eq!(
        marks.get(Path::new("/repo/src/note.txt")),
        Some(&super::marks::GitMark::Modified)
    );
    assert_eq!(
        marks.get(Path::new("/repo/src")),
        Some(&super::marks::GitMark::Modified)
    );
    assert!(!marks.contains_key(Path::new("/repo")));
    assert_eq!(super::git_marks_label(&files, &[]), "src/note.txt:M");
}

#[test]
fn status_copies_the_mark_onto_the_sidebar() {
    let (dir, file) = note_repo();
    let mut app = app();
    app.ui.sidebar = crate::sidebar::SidebarState::open_folder(dir.path().to_path_buf());
    app.ui.git.repo_root = Some(dir.path().to_path_buf());
    app.ui.git.changed_files = vec![lux_git::diff_panel::ChangedFile {
        path: Path::new("note.txt").into(),
        status: lux_git::diff_panel::ChangeStatus::Modified,
    }];
    super::publish_git_marks(&mut app);
    let marks = &app.ui.sidebar.as_ref().unwrap().git_marks;
    assert_eq!(
        marks.mark_for(file.as_path()),
        Some(super::marks::GitMark::Modified)
    );
}

#[test]
fn the_worker_applies_gutter_markers() {
    let _mailbox = super::MAILBOX_TEST_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let (_dir, file) = note_repo();
    let mut app = app();
    app.documents.path = Some(file);
    app.buffer = Buffer::from_bytes(b"alpha\nbeta\n").unwrap();
    refresh_git_state(&mut app);
    let mut saw = false;
    for _ in 0..100 {
        super::poll(&mut app);
        if app.ui.git.branch_name.is_some() && !app.ui.git.markers.is_empty() {
            saw = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(saw, "branch {:?}", app.ui.git.branch_name);
}

#[test]
fn compare_and_inline_blame_use_the_buffer_without_touching_the_worktree() {
    let (dir, file) = note_repo();
    let path = Path::new("note.txt");
    let working = "extra\nalpha\nbeta\n";
    let (before, after) = super::review::split_diff(dir.path(), path, working).unwrap();
    assert_eq!(before.lines().count(), after.lines().count());
    assert_eq!(before.lines().next(), Some(""));
    assert!(after.lines().next().unwrap().starts_with('+'));
    let author = super::review::blame_line(dir.path(), path, working, 2).unwrap();
    assert!(
        author.contains("Lux Test") && author.contains("add note"),
        "{author}"
    );
    assert_eq!(
        super::review::blame_line(dir.path(), path, working, 1).unwrap(),
        "Uncommitted change"
    );
    assert_eq!(std::fs::read_to_string(file).unwrap(), "alpha\nbeta\n");
}

#[test]
fn binary_diffs_refuse_lossy_output_in_both_directions() {
    let (dir, file) = note_repo();
    let path = Path::new("note.txt");
    std::fs::write(&file, b"raw\0data").unwrap();
    assert!(
        snapshot::diff_text(dir.path(), path)
            .unwrap_err()
            .contains("binary")
    );
    let repo = lux_git::gix::open(dir.path()).unwrap();
    lux_git::staging::stage(&repo, path).unwrap();
    snapshot::commit_or_amend(dir.path(), "binary", true).unwrap();
    std::fs::write(&file, b"new text").unwrap();
    assert!(snapshot::diff_text(dir.path(), path).is_err());
    assert!(super::review::split_diff(dir.path(), path, "new text").is_err());
    assert_eq!(std::fs::read(&file).unwrap(), b"new text");
}

#[test]
fn amendment_requires_confirmation_again_after_edit_and_esc_cancels() {
    let mut editor = app();
    super::open_amend_prompt(&mut editor);
    let picker = editor.ui.git.branch_picker.as_mut().unwrap();
    picker.query.push_str("edited");
    let key = |code| lux_platform::KeyEvent {
        key: lux_platform::Key::Named(code),
        text: None,
        state: lux_platform::ElementState::Pressed,
        repeat: false,
        physical: None,
    };
    for _ in 0..2 {
        super::handle_branch_picker_key(&mut editor, &key(lux_platform::NamedKey::Enter));
        let picker = editor.ui.git.branch_picker.as_mut().unwrap();
        assert!(picker.rows()[0].contains("Confirm rewriting HEAD"));
        picker.query.push_str(" again");
    }
    super::handle_branch_picker_key(&mut editor, &key(lux_platform::NamedKey::Escape));
    assert!(editor.ui.git.branch_picker.is_none());
}

#[test]
fn transport_diagnostics_do_not_echo_secret_material() {
    for text in [
        "authentication failed: secret123",
        "remote: secret123",
        "https://name:secret123@host/path",
        "could not resolve secret123",
        "Authorization: Bearer secret123",
    ] {
        let safe = super::review::safe_error(text.into());
        assert!(!safe.contains("secret123"));
        assert!(safe.contains("Check"));
    }
}

#[test]
fn conflict_choice_is_one_undoable_change_and_preserves_crlf() {
    let mut editor = app();
    let original = "first\r\n<<<<<<<\r\nours\r\n=======\r\ntheirs\r\n>>>>>>>\r\nlast";
    editor.buffer = Buffer::from_bytes(original.as_bytes()).unwrap();
    assert!(super::resolve_conflict_at_line(
        &mut editor,
        2,
        lux_git::merge_conflicts::Resolution::Both
    ));
    assert_eq!(editor.buffer.text(), "first\r\nours\r\ntheirs\r\nlast");
    assert!(editor.undo_step());
    assert_eq!(editor.buffer.text(), original);
}

#[test]
fn restored_worktree_cannot_hide_staged_content_during_checkout() {
    let (dir, file) = note_repo();
    let repo = lux_git::gix::open(dir.path()).unwrap();
    let initial = repo.head_name().unwrap().unwrap().shorten().to_string();
    snapshot::create_branch(dir.path(), "topic").unwrap();
    lux_git::staging::stage(&repo, Path::new("note.txt")).unwrap();
    std::fs::write(&file, "alpha\n").unwrap();
    let before = std::fs::read(repo.index_path()).unwrap();
    assert!(snapshot::switch_branch(dir.path(), &initial).is_err());
    assert_eq!(std::fs::read(repo.index_path()).unwrap(), before);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "alpha\n");
}

#[test]
fn split_diff_opens_both_columns_and_ignores_outdated_results() {
    let _guard = super::MAILBOX_TEST_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let mut editor = app();
    let revision = editor.buffer.revision();
    let result = |revision| super::job::Event::SplitDiff {
        revision,
        before: "old".into(),
        after: "new".into(),
    };
    super::job::deliver(result(revision.wrapping_add(1)));
    super::job::poll(&mut editor);
    assert!(!editor.ui.split.is_active());
    super::job::deliver(result(revision));
    super::job::poll(&mut editor);
    assert_eq!(editor.ui.split.panes.len(), 2);
    assert_eq!(editor.buffer.text(), "new");
    editor.focus_group(0);
    assert_eq!(editor.buffer.text(), "old");
}
