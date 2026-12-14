//! Thorough unit & integration tests for native completion (L-02).

use lux_core::buffer::Buffer;
use lux_core::multicursor::MultiCursor;
use lux_core::position::Position as CorePosition;
use lux_core::selection::Selection;
use lux_lsp::async_lsp::lsp_types::{
    CompletionItem, CompletionItemKind, CompletionTextEdit, Documentation, InsertReplaceEdit,
    InsertTextFormat, MarkupContent, MarkupKind, Position, Range, TextEdit,
};
use lux_platform::dialog::SaveDecision;
use lux_platform::event::{ElementState, KeyEvent};
use lux_platform::{Key, NamedKey, ScrollDelta};

use super::auto_complete::{
    CompletionMode, buffer_word_completion, word_bounds_at, word_prefix_at,
};
use super::completion_accept::{accept_completion, lsp_position_to_char};
use super::*;
use crate::app::App;

fn lsp_range(sl: u32, sc: u32, el: u32, ec: u32) -> Range {
    Range {
        start: Position {
            line: sl,
            character: sc,
        },
        end: Position {
            line: el,
            character: ec,
        },
    }
}

fn test_app(content: &str, cursor_char: usize) -> App {
    let mut app = App::new(include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec());
    app.buffer = Buffer::from_bytes(content.as_bytes()).unwrap();
    let head = CorePosition::from_char(&app.buffer, cursor_char);
    app.cursors = MultiCursor::new(Selection::cursor(head));
    app
}

fn test_ctx() -> crate::document::tests::Context {
    crate::document::tests::Context::new(None, None, SaveDecision::Cancel)
}

fn key_press(key: Key, text: Option<&str>) -> KeyEvent {
    KeyEvent {
        key,
        physical: None,
        text: text.map(String::from),
        state: ElementState::Pressed,
        repeat: false,
    }
}

fn plain_item(label: &str) -> CompletionItem {
    CompletionItem {
        label: label.into(),
        kind: Some(CompletionItemKind::MODULE),
        ..Default::default()
    }
}

#[test]
fn std_col_filters_to_collections_within_one_frame_of_reply() {
    let mut app = test_app("use std::col;", 12);
    let ctx = test_ctx();
    let generation = app.ui.lsp.auto_complete.next_generation();
    app.ui.lsp.auto_complete.mark_pending(9);

    app.ui
        .lsp
        .sender
        .send(LspEvent::CompletionsReady {
            generation,
            items: vec![
                plain_item("cmp"),
                plain_item("collections"),
                plain_item("convert"),
                plain_item("fmt"),
            ],
            is_incomplete: false,
            anchor_char: 9,
        })
        .unwrap();

    poll_lsp_events(&mut app, &ctx);

    let popup = app
        .ui
        .lsp
        .completion_popup
        .as_ref()
        .expect("popup must appear on the first poll after reply");
    assert_eq!(popup.filter, "col");
    assert_eq!(popup.selected_index, 0);
    let (_, top) = popup.selected_item().expect("top item must be selected");
    assert_eq!(top.label, "collections");
    assert!(
        !popup.filtered[0].hits.is_empty(),
        "matched characters must be highlighted"
    );
    assert!(!app.ui.lsp.auto_complete.request_pending);
}

#[test]
fn stale_completion_reply_is_discarded() {
    let mut app = test_app("use std::col;", 12);
    let ctx = test_ctx();
    let old_gen = app.ui.lsp.auto_complete.next_generation();
    let _new_gen = app.ui.lsp.auto_complete.next_generation();

    app.ui
        .lsp
        .sender
        .send(LspEvent::CompletionsReady {
            generation: old_gen,
            items: vec![plain_item("collections")],
            is_incomplete: false,
            anchor_char: 9,
        })
        .unwrap();

    poll_lsp_events(&mut app, &ctx);
    assert!(app.ui.lsp.completion_popup.is_none());
}

#[test]
fn accepting_completion_replaces_prefix_and_is_undoable_in_one_step() {
    let mut app = test_app("use std::col;", 12);
    let item = CompletionItem {
        label: "collections".into(),
        text_edit: Some(CompletionTextEdit::Edit(TextEdit {
            range: lsp_range(0, 9, 0, 12),
            new_text: "collections".into(),
        })),
        ..Default::default()
    };
    app.ui.lsp.completion_popup = Some(CompletionPopupState::showing(vec![item]));

    let handled = handle_completion_popup_key(
        &mut app,
        None,
        &key_press(Key::Named(NamedKey::Enter), None),
    );
    assert!(handled);
    assert!(app.ui.lsp.completion_popup.is_none());
    assert_eq!(app.buffer.text(), "use std::collections;");
    assert_eq!(app.cursors.primary().head.char, 20);

    // A single undo restores both the text and cursor position.
    let restored = app
        .history
        .undo(&mut app.buffer)
        .expect("completion edit must be recorded in undo history");
    assert_eq!(app.buffer.text(), "use std::col;");
    assert_eq!(restored[0].head.char, 12);

    // Redo re-applies cleanly.
    let redone = app
        .history
        .redo(&mut app.buffer)
        .expect("completion edit must be redoable");
    assert_eq!(app.buffer.text(), "use std::collections;");
    assert_eq!(redone[0].head.char, 20);
}

#[test]
fn replace_vs_insert_modes_with_plain_and_insert_replace_edits() {
    // Plain item (no textEdit): cursor in middle of `col|bar`.
    let mut replace_app = test_app("std::colbar", 8);
    accept_completion(
        &mut replace_app,
        &plain_item("collections"),
        CompletionMode::Replace,
    );
    assert_eq!(replace_app.buffer.text(), "std::collections");
    assert_eq!(replace_app.cursors.primary().head.char, 16);

    let mut insert_app = test_app("std::colbar", 8);
    accept_completion(
        &mut insert_app,
        &plain_item("collections"),
        CompletionMode::Insert,
    );
    assert_eq!(insert_app.buffer.text(), "std::collectionsbar");
    assert_eq!(insert_app.cursors.primary().head.char, 16);

    // Explicit LSP InsertReplaceEdit: Shift+Tab toggles Replace -> Insert.
    let ire_item = CompletionItem {
        label: "collections".into(),
        text_edit: Some(CompletionTextEdit::InsertAndReplace(InsertReplaceEdit {
            new_text: "collections".into(),
            insert: lsp_range(0, 5, 0, 8),
            replace: lsp_range(0, 5, 0, 11),
        })),
        ..Default::default()
    };

    let mut app_shift = test_app("std::colbar", 8);
    app_shift
        .ui
        .lsp
        .auto_complete
        .set_mode(CompletionMode::Replace);
    app_shift.ui.lsp.completion_popup = Some(CompletionPopupState::showing(vec![ire_item]));
    app_shift.modifiers.shift = true;
    assert!(handle_completion_popup_key(
        &mut app_shift,
        None,
        &key_press(Key::Named(NamedKey::Tab), None),
    ));
    assert_eq!(app_shift.buffer.text(), "std::collectionsbar");
}

#[test]
fn accepting_item_with_additional_text_edits_is_single_undo_step() {
    let mut app = test_app("\nfn main() { Hash }", 17);
    let item = CompletionItem {
        label: "HashMap".into(),
        text_edit: Some(CompletionTextEdit::Edit(TextEdit {
            range: lsp_range(1, 12, 1, 16),
            new_text: "HashMap".into(),
        })),
        additional_text_edits: Some(vec![TextEdit {
            range: lsp_range(0, 0, 0, 0),
            new_text: "use std::collections::HashMap;\n".into(),
        }]),
        ..Default::default()
    };

    accept_completion(&mut app, &item, CompletionMode::Replace);
    assert_eq!(
        app.buffer.text(),
        "use std::collections::HashMap;\n\nfn main() { HashMap }"
    );
    // Caret shifted forward by the auto-import length and sits right after `HashMap`.
    let caret = app.cursors.primary().head.char;
    assert_eq!(
        &app.buffer.text()[..caret],
        "use std::collections::HashMap;\n\nfn main() { HashMap"
    );

    // One undo reverts both the completion and the auto-import.
    app.history.undo(&mut app.buffer).unwrap();
    assert_eq!(app.buffer.text(), "\nfn main() { Hash }");
}

#[test]
fn snippet_completion_replaces_prefix_and_starts_snippet_session() {
    let mut app = test_app("fn main() { pr }", 14);
    let item = CompletionItem {
        label: "println!".into(),
        insert_text: Some("println!(\"$1\")$0".into()),
        insert_text_format: Some(InsertTextFormat::SNIPPET),
        ..Default::default()
    };

    accept_completion(&mut app, &item, CompletionMode::Replace);
    assert_eq!(app.buffer.text(), "fn main() { println!(\"\") }");
    assert!(app.snippet_session.is_some());

    app.history.undo(&mut app.buffer).unwrap();
    assert_eq!(app.buffer.text(), "fn main() { pr }");
}

#[test]
fn lazy_doc_resolution_updates_selected_item_and_ignores_stale_generation() {
    let mut app = test_app("std::col", 8);
    let ctx = test_ctx();
    let generation = app.ui.lsp.auto_complete.next_generation();
    app.ui.lsp.completion_popup = Some(CompletionPopupState::new(
        vec![plain_item("collections"), plain_item("convert")],
        "col".into(),
        generation,
        false,
        CompletionSource::Lsp,
        5,
    ));
    assert!(
        app.ui
            .lsp
            .completion_popup
            .as_ref()
            .unwrap()
            .selected_documentation()
            .is_none()
    );

    // Stale resolve is ignored.
    let mut resolved = plain_item("collections");
    resolved.documentation = Some(Documentation::MarkupContent(MarkupContent {
        kind: MarkupKind::Markdown,
        value: "Collection types.".into(),
    }));
    app.ui
        .lsp
        .sender
        .send(LspEvent::CompletionItemResolved {
            generation: generation + 99,
            item_index: 0,
            item: Box::new(resolved.clone()),
        })
        .unwrap();
    poll_lsp_events(&mut app, &ctx);
    assert!(
        app.ui
            .lsp
            .completion_popup
            .as_ref()
            .unwrap()
            .selected_documentation()
            .is_none()
    );

    // Matching generation populates documentation.
    app.ui
        .lsp
        .sender
        .send(LspEvent::CompletionItemResolved {
            generation,
            item_index: 0,
            item: Box::new(resolved),
        })
        .unwrap();
    poll_lsp_events(&mut app, &ctx);
    assert_eq!(
        app.ui
            .lsp
            .completion_popup
            .as_ref()
            .unwrap()
            .selected_documentation()
            .as_deref(),
        Some("Collection types.")
    );
}

#[test]
fn offline_buffer_word_fallback_preserves_case_and_replaces_prefix() {
    let mut app = test_app("let HashMap_entry = collections;\nlet x = col", 44);
    let ctx = test_ctx();

    // No LSP server active: buffer-word fallback powers completion offline.
    actions::request_completion(&mut app, &ctx);
    let popup = app
        .ui
        .lsp
        .completion_popup
        .as_ref()
        .expect("offline buffer words must populate popup");
    assert_eq!(popup.source, CompletionSource::BufferWords);
    let (_, top) = popup.selected_item().unwrap();
    assert_eq!(top.label, "collections");

    // Case preservation check.
    let words = buffer_word_completion(&app.buffer, 44, "Hash");
    assert_eq!(words.len(), 1);
    assert_eq!(words[0].label, "HashMap_entry");

    // Accepting offline completion replaces `col` cleanly through undo history.
    assert!(handle_completion_popup_key(
        &mut app,
        Some(&ctx),
        &key_press(Key::Named(NamedKey::Tab), None),
    ));
    assert_eq!(
        app.buffer.text(),
        "let HashMap_entry = collections;\nlet x = collections"
    );
    app.history.undo(&mut app.buffer).unwrap();
    assert_eq!(
        app.buffer.text(),
        "let HashMap_entry = collections;\nlet x = col"
    );
}

#[test]
fn typing_and_backspace_live_filter_without_swallowing_characters() {
    let mut app = test_app("std::", 5);
    app.ui.lsp.completion_popup = Some(CompletionPopupState::new(
        vec![
            plain_item("cmp"),
            plain_item("collections"),
            plain_item("convert"),
        ],
        String::new(),
        1,
        false,
        CompletionSource::Lsp,
        5,
    ));

    // Character key must NOT be swallowed by the popup handler.
    let c_key = key_press(Key::Character("c".into()), Some("c"));
    assert!(!handle_completion_popup_key(&mut app, None, &c_key));
    app.insert_at_cursor("c");
    on_char_inserted(&mut app, None, 'c');
    assert_eq!(app.buffer.text(), "std::c");
    assert_eq!(
        app.ui.lsp.completion_popup.as_ref().unwrap().filtered_len(),
        3
    );

    // Typing `o` then `l` narrows to `collections`.
    app.insert_at_cursor("o");
    on_char_inserted(&mut app, None, 'o');
    app.insert_at_cursor("l");
    on_char_inserted(&mut app, None, 'l');
    assert_eq!(app.buffer.text(), "std::col");
    let popup = app.ui.lsp.completion_popup.as_ref().unwrap();
    assert_eq!(popup.filtered_len(), 1);
    assert_eq!(popup.selected_item().unwrap().1.label, "collections");

    // Backspace widens back to `co` (`collections`, `convert`).
    app.delete_at_cursors(true);
    on_backspace(&mut app, None);
    assert_eq!(app.buffer.text(), "std::co");
    assert_eq!(
        app.ui.lsp.completion_popup.as_ref().unwrap().filtered_len(),
        2
    );

    // Non-identifier punctuation dismisses popup.
    app.insert_at_cursor(";");
    on_char_inserted(&mut app, None, ';');
    assert!(app.ui.lsp.completion_popup.is_none());
}

#[test]
fn wheel_and_keyboard_navigation_clamp_to_filtered_list() {
    let mut app = test_app("col", 3);
    app.ui.lsp.completion_popup = Some(CompletionPopupState::new(
        vec![
            plain_item("alpha"),
            plain_item("collections"),
            plain_item("color"),
            plain_item("column"),
        ],
        "col".into(),
        1,
        false,
        CompletionSource::Lsp,
        0,
    ));
    assert_eq!(
        app.ui.lsp.completion_popup.as_ref().unwrap().filtered_len(),
        3
    );

    // Scroll down via wheel past the end: clamped to index 2 (not 3).
    assert!(crate::overlay_wheel::scroll_open_overlay(
        &mut app,
        ScrollDelta::Lines { x: 0.0, y: -10.0 },
    ));
    assert_eq!(
        app.ui.lsp.completion_popup.as_ref().unwrap().selected_index,
        2
    );

    // ArrowUp moves back to 1.
    assert!(handle_completion_popup_key(
        &mut app,
        None,
        &key_press(Key::Named(NamedKey::ArrowUp), None),
    ));
    assert_eq!(
        app.ui.lsp.completion_popup.as_ref().unwrap().selected_index,
        1
    );

    // Escape dismisses.
    assert!(handle_completion_popup_key(
        &mut app,
        None,
        &key_press(Key::Named(NamedKey::Escape), None),
    ));
    assert!(app.ui.lsp.completion_popup.is_none());
}

#[test]
fn lsp_position_to_char_handles_utf16_surrogate_pairs_and_bounds() {
    let buf = Buffer::from_bytes("a😀b\ncd".as_bytes()).unwrap();
    // "😀" is 2 UTF-16 units, so character 3 on line 0 is 'b' (char index 2).
    assert_eq!(
        lsp_position_to_char(
            &buf,
            Position {
                line: 0,
                character: 3
            }
        ),
        2
    );
    assert_eq!(word_prefix_at(&buf, 2), (2, String::new()));
    assert_eq!(word_bounds_at(&buf, 5), (4, 6));
    assert_eq!(
        CompletionMode::from_setting("insert"),
        CompletionMode::Insert
    );
    assert_eq!(
        CompletionMode::from_setting("replace"),
        CompletionMode::Replace
    );
}

#[test]
fn render_completion_popup_clamps_to_viewport_and_draws_doc_card() {
    let mut app = test_app("std::col", 8);
    let mut item = plain_item("collections");
    item.detail = Some("mod std::collections".into());
    item.documentation = Some(Documentation::String("Collection types in std.".into()));
    app.ui.lsp.completion_popup = Some(CompletionPopupState::new(
        vec![item],
        "col".into(),
        1,
        false,
        CompletionSource::Lsp,
        5,
    ));

    let font_bytes = include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf");
    let mut quads = Vec::new();
    let mut glyphs = Vec::new();
    let mut atlas = lux_render::GlyphAtlas::new(512);
    let mut atlas_dirty = false;
    let mut scale_cx = swash::scale::ScaleContext::new();
    let font = swash::FontRef::from_index(font_bytes, 0).unwrap();

    // Place cursor near bottom-right corner to verify clamping & upward flip.
    crate::render::lsp::render_lsp(
        &mut app.ui.lsp,
        &mut quads,
        &mut glyphs,
        &mut app.editor_view,
        &mut atlas,
        &mut atlas_dirty,
        &mut scale_cx,
        font,
        0.0,
        40.0,
        1000.0,
        600.0,
        32.0,
        20.0,
        0.0,
        0.0,
        1.0,
        920.0,
        590.0,
        640.0,
    );

    let popup = app.ui.lsp.completion_popup.as_ref().unwrap();
    assert!(!quads.is_empty());
    assert!(!glyphs.is_empty());
    assert!(
        popup.rect[0] + popup.rect[2] <= 1000.0,
        "popup must stay inside right edge: {:?}",
        popup.rect
    );
    assert!(
        popup.rect[1] < 590.0,
        "popup near bottom edge must flip above cursor: {:?}",
        popup.rect
    );
    assert!(
        popup.doc_rect[2] > 0.0 && popup.doc_rect[3] > 0.0,
        "documentation card must render when item has docs: {:?}",
        popup.doc_rect
    );
}
