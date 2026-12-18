use super::*;

#[test]
fn goto_state_initializes_empty() {
    let goto = GotoState::default();
    assert!(goto.query.is_empty());
    assert_eq!(goto.selected_index, 0);
    assert!(goto.items.is_empty());
}

#[test]
fn goto_search_matches_query_and_line_number() {
    let goto = GotoState {
        query: crate::field::QueryField::from_text("main.rs:42:10"),
        cached_candidates: vec![
            "src/main.rs".to_string(),
            "src/lib.rs".to_string(),
            "tests/test.rs".to_string(),
        ],
        ..Default::default()
    };
    let query = lux_ui::goto_anything::Query::parse(&goto.query);
    assert_eq!(query.line, Some(42));
    assert_eq!(query.col, Some(10));
}

#[test]
fn goto_navigation_clamps_bounds() {
    let mut goto = GotoState::default();
    assert_eq!(goto.selected_index, 0);
    goto.select_prev();
    assert_eq!(goto.selected_index, 0);
    goto.select_next(3);
    assert_eq!(goto.selected_index, 1);
    goto.select_next(2);
    assert_eq!(goto.selected_index, 1);
}

#[test]
fn file_results_carry_the_ranked_match_positions() {
    let app = crate::app::App::new(
        include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec(),
    );
    let mut goto = GotoState {
        query: crate::field::QueryField::from_text("apprs"),
        cached_candidates: vec!["crates/lux/src/app.rs".to_string()],
        ..Default::default()
    };
    goto.refresh_results(&app);
    let item = &goto.items[0];
    let lit: Vec<&str> = item
        .hits
        .iter()
        .map(|span| &item.label[span.clone()])
        .collect();
    // `a`, `p`, `p` of `app` and `r`, `s` of `rs` — not the `a` of `crates`.
    // The title is the file name; the path line keeps the same hits.
    assert_eq!(item.label, "app.rs");
    assert_eq!(lit, ["a", "p", "p", "r", "s"]);
    assert_eq!(item.hits[0], 0..1);
    assert_eq!(item.hits[4], 5..6);
    assert_eq!(item.subtitle, "crates/lux/src/app.rs");
    assert_eq!(item.subtitle_hits[0], 15..16);
    assert_eq!(item.subtitle_hits[4], 20..21);
    assert!(goto.two_line());
}

#[test]
fn an_open_tab_and_its_folder_entry_are_one_result() {
    let dir = std::env::temp_dir().join(format!("lux-goto-dedupe-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("src")).unwrap();
    let file = dir.join("src/status_bar.rs");
    std::fs::write(&file, "fn main() {}\n").unwrap();
    let mut app = crate::app::App::new(
        include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec(),
    );
    app.ui.sidebar = crate::sidebar::SidebarState::open_folder(dir.clone());
    // The open file spells the folder differently (`/private/var` for
    // `/var` on macOS); a plain prefix would list it twice.
    app.documents.initial_path = Some(dir.canonicalize().unwrap().join("src/status_bar.rs"));
    let mut candidates = search::collect_candidates(&app);
    let index = lux_workspace::WorkspaceIndex::build(&dir).unwrap();
    let files: Vec<PathBuf> = index.files().map(|p| p.to_path_buf()).collect();
    search::merge_workspace_files(&mut candidates, &dir, &files);
    let hits: Vec<_> = candidates
        .iter()
        .filter(|c| c.ends_with("status_bar.rs"))
        .collect();
    assert_eq!(hits, ["src/status_bar.rs"], "{candidates:?}");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn goto_mode_project_symbols_initialization() {
    let goto = GotoState {
        mode: GotoMode::ProjectSymbols,
        ..Default::default()
    };
    assert_eq!(goto.mode, GotoMode::ProjectSymbols);
}
