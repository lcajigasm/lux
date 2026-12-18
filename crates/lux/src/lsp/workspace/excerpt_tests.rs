use super::*;
use crate::{
    document::{DocumentEntry, tests::app},
    project_search::ProjectSearchState,
};
use lux_core::buffer::Buffer;

#[test]
fn three_file_excerpts_avoid_editor_navigation_and_undo_restores_positions() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = app();
    let mut state = ProjectSearchState::new(false);
    for name in ["a.txt", "b.txt", "c.txt"] {
        let path = dir.path().join(name);
        std::fs::write(&path, "top\r\n😀 needle needle\r\nend").unwrap();
        let tab = app.documents.tabs.open(name.to_string());
        app.documents.entries.push(DocumentEntry::new(
            tab,
            Some(path.clone()),
            Buffer::open(&path).unwrap(),
        ));
    }
    state.find_query.push_str("needle");
    state.start_search(dir.path());
    let mut stream = state.stream.take().unwrap();
    stream.wait_until_done();
    state.matches = stream.matches().to_vec();
    assert_eq!(state.matches.len(), 3);
    let mut navigation = 0;
    for hit in &state.matches {
        let prev = app.documents.active_tab;
        crate::find_results::open_match_in_editor(&mut app, None, hit);
        navigation += usize::from(prev != app.documents.active_tab);
        assert_eq!(app.documents.path.as_ref(), Some(&hit.path));
    }
    assert_eq!(navigation, 3);
    app.sync_active_document_to_entry();
    let positions = app
        .documents
        .entries
        .iter()
        .map(|d| d.cursors.primary().head.char)
        .collect::<Vec<_>>();
    assert!(positions.iter().filter(|&&pos| pos > 0).count() >= 3);
    let origin = app.documents.active_tab;
    state.begin_excerpts();
    assert!(state.drafts.is_none());
    state.excerpts_enabled = true;
    state.matches.push(state.matches[0].clone());
    state.begin_excerpts();
    assert_eq!(state.matches.len(), 3);
    for idx in 0..3 {
        state.select_excerpt(idx);
        state.replace_query.push_str(&format!("new {idx}"));
        state.build_replace_preview();
        assert_eq!(app.documents.active_tab, origin);
    }
    assert_eq!(state.changes().len(), 3);
    let root = dir.path().to_owned();
    let changes = state.changes();
    let open = plan::open_files(&app);
    let preview = std::thread::spawn(move || plan::excerpts(root, changes, open))
        .join()
        .unwrap()
        .unwrap();
    assert_eq!(history::apply(&mut app, preview).unwrap(), 3);
    assert_eq!(app.documents.active_tab, origin);
    for (idx, hit) in state.matches.iter().enumerate() {
        let doc = app
            .documents
            .entries
            .iter()
            .find(|d| d.path.as_ref() == Some(&hit.path))
            .unwrap();
        assert_eq!(doc.buffer.line_content(1).unwrap(), format!("new {idx}"));
        assert_eq!(
            std::fs::read_to_string(&hit.path).unwrap(),
            "top\r\n😀 needle needle\r\nend"
        );
    }
    assert!(app.undo_step());
    app.sync_active_document_to_entry();
    for (doc, pos) in app.documents.entries.iter().zip(positions) {
        assert_eq!(doc.cursors.primary().head.char, pos);
        if doc.path.is_some() {
            assert_eq!(doc.buffer.line_content(1).unwrap(), "😀 needle needle");
            assert!(!doc.is_dirty());
        }
    }
    assert!(app.redo_step());
    assert_eq!(
        app.documents
            .entries
            .iter()
            .filter(|d| d.is_dirty())
            .count(),
        3
    );
    // Returning to the same content state through a different redo branch
    // must not bring back the old linked workspace transaction.
    assert!(app.undo_step());
    app.insert_at_cursor("independent");
    assert!(app.undo_step());
    assert!(app.redo_step());
    app.sync_active_document_to_entry();
    assert_eq!(
        app.documents
            .entries
            .iter()
            .filter(|d| d.is_dirty())
            .count(),
        1
    );
    assert!(app.buffer.text().contains("independent"));
}

#[test]
fn stale_or_multiline_excerpts_cannot_change_sources() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.txt");
    std::fs::write(&path, "updated").unwrap();
    for (before, after) in [("obsolete", "edit"), ("updated", "split\nline")] {
        let change = Excerpt {
            path: path.clone(),
            line: 1,
            before: before.into(),
            after: after.into(),
        };
        let root = dir.path().to_owned();
        assert!(
            std::thread::spawn(move || plan::excerpts(root, vec![change], vec![]))
                .join()
                .unwrap()
                .is_err()
        );
    }
    assert_eq!(std::fs::read_to_string(path).unwrap(), "updated");
}

#[test]
fn replacing_a_closed_target_during_review_invalidates_the_whole_plan() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().to_owned();
    let changes = ["first", "second"].map(|name| {
        let path = root.join(name);
        std::fs::write(&path, "source").unwrap();
        Excerpt {
            path,
            line: 1,
            before: "source".into(),
            after: "edited".into(),
        }
    });
    let preview = std::thread::spawn(move || plan::excerpts(root, changes.into(), vec![]))
        .join()
        .unwrap()
        .unwrap();
    std::fs::write(dir.path().join("second"), "external").unwrap();
    assert!(
        std::thread::spawn(move || plan::revalidate(preview))
            .join()
            .unwrap()
            .is_err()
    );
    assert_eq!(
        std::fs::read_to_string(dir.path().join("first")).unwrap(),
        "source"
    );
    assert_eq!(
        std::fs::read_to_string(dir.path().join("second")).unwrap(),
        "external"
    );
}
