use super::*;
use std::fs;

fn temp_dir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "lux-search-find-in-files-test-{:?}-{}-{}",
        std::thread::current().id(),
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    fs::canonicalize(&dir).unwrap()
}

fn run(dir: &Path, pattern: &str, options: &SearchOptions) -> Vec<SearchMatch> {
    let mut stream = find_in_files(dir, pattern, options).unwrap();
    stream.wait_until_done();
    let mut matches = stream.matches().to_vec();
    matches.sort_by(|a, b| (&a.path, a.line_number).cmp(&(&b.path, b.line_number)));
    matches
}

#[test]
fn finds_matches_across_multiple_files_with_columns() {
    let dir = temp_dir();
    fs::write(dir.join("a.txt"), "hello world\nfoo\n").unwrap();
    fs::write(dir.join("b.txt"), "another hello\n").unwrap();

    let matches = run(&dir, "hello", &SearchOptions::default());
    assert_eq!(matches.len(), 2);
    assert_eq!(matches[0].path, dir.join("a.txt"));
    assert_eq!(matches[0].line_number, 1);
    assert_eq!(matches[0].column, 1);
    assert_eq!(matches[0].line, "hello world\n");
    assert_eq!(matches[1].path, dir.join("b.txt"));
    assert_eq!(matches[1].column, 9);

    fs::remove_dir_all(&dir).ok();
}

#[test]
fn respects_gitignore() {
    let dir = temp_dir();
    fs::write(dir.join(".gitignore"), "ignored.txt\n").unwrap();
    fs::write(dir.join("ignored.txt"), "needle\n").unwrap();
    fs::write(dir.join("kept.txt"), "needle\n").unwrap();

    let matches = run(&dir, "needle", &SearchOptions::default());
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].path, dir.join("kept.txt"));

    fs::remove_dir_all(&dir).ok();
}

#[test]
fn include_glob_restricts_to_matching_files() {
    let dir = temp_dir();
    fs::write(dir.join("code.rs"), "needle\n").unwrap();
    fs::write(dir.join("notes.md"), "needle\n").unwrap();

    let options = SearchOptions {
        includes: vec!["*.rs".to_owned()],
        ..Default::default()
    };
    let matches = run(&dir, "needle", &options);
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].path, dir.join("code.rs"));

    fs::remove_dir_all(&dir).ok();
}

#[test]
fn exclude_glob_removes_matching_files() {
    let dir = temp_dir();
    fs::create_dir(dir.join("vendor")).unwrap();
    fs::write(dir.join("vendor/lib.rs"), "needle\n").unwrap();
    fs::write(dir.join("main.rs"), "needle\n").unwrap();

    let options = SearchOptions {
        excludes: vec!["vendor/**".to_owned()],
        ..Default::default()
    };
    let matches = run(&dir, "needle", &options);
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].path, dir.join("main.rs"));

    fs::remove_dir_all(&dir).ok();
}

#[test]
fn regex_patterns_are_real_regex_not_literal_text() {
    let dir = temp_dir();
    fs::write(dir.join("nums.txt"), "id: 42\nid: abc\nid: 7\n").unwrap();

    let matches = run(&dir, r"id: \d+", &SearchOptions::default());
    assert_eq!(matches.len(), 2);
    assert_eq!(matches[0].line, "id: 42\n");
    assert_eq!(matches[1].line, "id: 7\n");

    fs::remove_dir_all(&dir).ok();
}

#[test]
fn case_insensitive_option_matches_regardless_of_case() {
    let dir = temp_dir();
    fs::write(dir.join("a.txt"), "Needle\n").unwrap();

    let options = SearchOptions {
        case_insensitive: true,
        ..Default::default()
    };
    let matches = run(&dir, "needle", &options);
    assert_eq!(matches.len(), 1);

    fs::remove_dir_all(&dir).ok();
}

#[test]
fn whole_word_option_matches_only_word_boundaries() {
    let dir = temp_dir();
    fs::write(
        dir.join("words.txt"),
        "cat\ncaterpillar\nmy cat!\nconcat\n_cat_\n",
    )
    .unwrap();

    let options = SearchOptions {
        whole_word: true,
        ..Default::default()
    };
    let matches = run(&dir, "cat", &options);
    assert_eq!(matches.len(), 2);
    assert_eq!(matches[0].line_number, 1);
    assert_eq!(matches[0].column, 1);
    assert_eq!(matches[1].line_number, 3);
    assert_eq!(matches[1].column, 4);

    fs::remove_dir_all(&dir).ok();
}

#[test]
fn context_lines_capture_before_and_after_lines() {
    let dir = temp_dir();
    fs::write(
        dir.join("ctx.txt"),
        "line 1\nline 2\nline 3 needle\nline 4\nline 5\n",
    )
    .unwrap();

    let options = SearchOptions {
        context_lines: 2,
        ..Default::default()
    };
    let matches = run(&dir, "needle", &options);
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].line_number, 3);
    assert_eq!(matches[0].column, 8);
    assert_eq!(
        matches[0].before_context,
        vec![(1, "line 1\n".to_string()), (2, "line 2\n".to_string())]
    );
    assert_eq!(
        matches[0].after_context,
        vec![(4, "line 4\n".to_string()), (5, "line 5\n".to_string())]
    );

    fs::remove_dir_all(&dir).ok();
}

#[test]
fn max_results_caps_matches_and_sets_capped_flag() {
    let dir = temp_dir();
    for i in 0..20 {
        fs::write(dir.join(format!("f{i}.txt")), "hit\nhit\nhit\n").unwrap();
    }

    let options = SearchOptions {
        max_results: Some(5),
        ..Default::default()
    };
    let mut stream = find_in_files(&dir, "hit", &options).unwrap();
    stream.wait_until_done();
    assert_eq!(stream.matches().len(), 5);
    assert!(stream.is_capped());
    assert!(stream.is_finished());

    fs::remove_dir_all(&dir).ok();
}

#[test]
fn unsaved_buffers_override_disk_and_include_untitled() {
    let dir = temp_dir();
    let on_disk = dir.join("edited.rs");
    fs::write(&on_disk, "old_disk_token\n").unwrap();
    fs::write(dir.join("clean.rs"), "new_unsaved_token\n").unwrap();

    let options = SearchOptions {
        unsaved_buffers: vec![
            UnsavedBuffer {
                path: on_disk.clone(),
                text: "    new_unsaved_token\n".to_string(),
            },
            UnsavedBuffer {
                path: PathBuf::from("Untitled"),
                text: "hi new_unsaved_token\n".to_string(),
            },
        ],
        ..Default::default()
    };
    // Old disk text of edited.rs must NOT match because the unsaved buffer supersedes it.
    let stale = run(&dir, "old_disk_token", &options);
    assert!(stale.is_empty());

    let matches = run(&dir, "new_unsaved_token", &options);
    assert_eq!(matches.len(), 3);
    let edited_match = matches.iter().find(|m| m.path == on_disk).unwrap();
    assert_eq!(edited_match.column, 5);
    let untitled_match = matches
        .iter()
        .find(|m| m.path == Path::new("Untitled"))
        .unwrap();
    assert_eq!(untitled_match.column, 4);

    fs::remove_dir_all(&dir).ok();
}

#[test]
fn non_utf8_and_binary_files_are_reported_not_silently_skipped() {
    let dir = temp_dir();
    let bin = dir.join("binary.bin");
    let latin1 = dir.join("latin1.txt");
    fs::write(&bin, [0x00, 0x01, 0xFF, 0x02]).unwrap();
    fs::write(&latin1, b"caf\xe9 without nul\n").unwrap();
    fs::write(dir.join("text.txt"), "needle\n").unwrap();

    let mut stream = find_in_files(&dir, "needle", &SearchOptions::default()).unwrap();
    stream.wait_until_done();
    assert_eq!(stream.matches().len(), 1);
    assert_eq!(stream.matches()[0].path, dir.join("text.txt"));

    let mut reported: Vec<_> = stream.non_utf8_files().to_vec();
    reported.sort();
    assert_eq!(reported.len(), 2);
    assert!(reported.contains(&bin));
    assert!(reported.contains(&latin1));

    fs::remove_dir_all(&dir).ok();
}

#[test]
fn poll_budgeted_respects_batch_limit_and_reports_more_pending() {
    let dir = temp_dir();
    for i in 0..30 {
        fs::write(dir.join(format!("b{i}.txt")), "budget_hit\n").unwrap();
    }
    let mut stream = find_in_files(&dir, "budget_hit", &SearchOptions::default()).unwrap();
    // Wait briefly so batches accumulate, then drain with max_batches = 2.
    let mut drained_rounds = 0;
    while !stream.is_finished() {
        let (_fresh, more) = stream.poll_budgeted(2, Duration::from_millis(50));
        drained_rounds += 1;
        if !more && !stream.is_finished() {
            std::thread::sleep(Duration::from_millis(2));
        }
    }
    assert_eq!(stream.matches().len(), 30);
    assert!(drained_rounds >= 2);

    fs::remove_dir_all(&dir).ok();
}

#[test]
fn invalid_pattern_is_a_search_error() {
    let dir = temp_dir();
    let err = find_in_files(&dir, "(unclosed", &SearchOptions::default()).unwrap_err();
    assert!(matches!(err, SearchError::InvalidPattern(_)));
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn no_matches_yields_an_empty_finished_stream() {
    let dir = temp_dir();
    fs::write(dir.join("a.txt"), "nothing relevant\n").unwrap();

    let mut stream = find_in_files(&dir, "needle", &SearchOptions::default()).unwrap();
    stream.wait_until_done();
    assert!(stream.matches().is_empty());
    assert!(stream.is_finished());
    assert_eq!(stream.current(), None);

    fs::remove_dir_all(&dir).ok();
}

#[test]
fn navigation_wraps_around() {
    let dir = temp_dir();
    fs::write(dir.join("a.txt"), "needle\nneedle\nneedle\n").unwrap();

    let mut stream = find_in_files(&dir, "needle", &SearchOptions::default()).unwrap();
    stream.wait_until_done();
    assert_eq!(stream.matches().len(), 3);

    let first = stream.current().unwrap();
    let second = stream.next_match().unwrap();
    let third = stream.next_match().unwrap();
    let wrapped = stream.next_match().unwrap();
    assert_eq!(wrapped, first);

    let back = stream.previous_match().unwrap();
    assert_eq!(back, third);
    assert_ne!(second, third);

    fs::remove_dir_all(&dir).ok();
}

#[test]
fn poll_returns_only_newly_arrived_matches() {
    let dir = temp_dir();
    fs::write(dir.join("a.txt"), "needle\n").unwrap();

    let mut stream = find_in_files(&dir, "needle", &SearchOptions::default()).unwrap();
    stream.wait_until_done();
    let first_poll_count = stream.matches().len();
    assert_eq!(first_poll_count, 1);
    let second_poll = stream.poll();
    assert!(second_poll.is_empty());

    fs::remove_dir_all(&dir).ok();
}
