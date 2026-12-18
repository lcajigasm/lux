use super::{App, Buffer, ConflictMarkerBlock, Resolution, refresh_git_state};

pub(crate) fn find_conflict_blocks(buffer: &Buffer) -> Vec<ConflictMarkerBlock> {
    // A 100 MB file of short lines is tens of millions of lines. Walking
    // each one allocates a string and holds the first frame. Conflict
    // markers always contain `<`, so a chunk scan is enough to skip that
    // walk. A file that does contain `<` still uses the line walk below.
    if !buffer.rope().chunks().any(|chunk| chunk.contains('<')) {
        return Vec::new();
    }
    let mut blocks = Vec::new();
    let total_lines = buffer.len_lines();

    let mut current_start = None;
    let mut current_sep = None;
    let mut base = None;

    for line_idx in 0..total_lines {
        let line = buffer.line_content(line_idx).unwrap_or_default();
        let trimmed = line.trim_start();
        if trimmed.starts_with("<<<<<<<") {
            current_start = Some(line_idx);
            base = None;
            current_sep = None;
        } else if trimmed.starts_with("|||||||") && current_sep.is_none() {
            base = Some(line_idx);
        } else if trimmed.starts_with("=======") && current_start.is_some() {
            current_sep = Some(line_idx);
        } else if trimmed.starts_with(">>>>>>>")
            && let (Some(start), Some(sep)) = (current_start, current_sep)
        {
            let end = line_idx;
            let rope = buffer.rope();
            let source = rope
                .slice(rope.line_to_char(start)..rope.line_to_char(end + 1))
                .to_string();
            blocks.push(ConflictMarkerBlock {
                start_line: start,
                sep_line: sep,
                end_line: end,
                ours_end: base.unwrap_or(sep),
                source,
                accept_ours_rect: [0.0; 4],
                accept_theirs_rect: [0.0; 4],
                accept_both_rect: [0.0; 4],
            });

            current_start = None;
            current_sep = None;
        }
    }

    blocks
}

/// Resolves the conflict block that contains 0-based `line`.
/// Returns false when the caret is not inside a marker block.
pub(crate) fn resolve_conflict_at_line(app: &mut App, line: usize, resolution: Resolution) -> bool {
    app.ui.git.conflict_blocks = find_conflict_blocks(&app.buffer);
    let Some(index) = app
        .ui
        .git
        .conflict_blocks
        .iter()
        .position(|block| line >= block.start_line && line <= block.end_line)
    else {
        app.ui.announcement = Some("No conflict on this line".into());
        return false;
    };
    resolve_conflict(app, index, resolution)
}

pub(crate) fn resolve_conflict(app: &mut App, block_index: usize, resolution: Resolution) -> bool {
    let Some(block) = app.ui.git.conflict_blocks.get(block_index) else {
        return false;
    };
    if app.buffer.is_huge_file_mode() || app.editing_blocked() {
        return false;
    }
    // A click can refer to an earlier frame. Check the complete source,
    // including the diff3 base, before using any saved line offsets.
    let rope = app.buffer.rope();
    if block.end_line >= rope.len_lines()
        || rope.slice(rope.line_to_char(block.start_line)..rope.line_to_char(block.end_line + 1))
            != block.source.as_str()
    {
        app.ui.git.conflict_blocks = find_conflict_blocks(&app.buffer);
        app.ui.announcement = Some("Conflict changed. Review it before resolving.".into());
        app.scheduler.invalidate_all();
        return false;
    }
    let start = rope.line_to_char(block.start_line);
    let end = rope.line_to_char(block.end_line + 1);
    let ours =
        rope.slice(rope.line_to_char(block.start_line + 1)..rope.line_to_char(block.ours_end));
    let theirs =
        rope.slice(rope.line_to_char(block.sep_line + 1)..rope.line_to_char(block.end_line));
    let replacement = match resolution {
        Resolution::Ours => ours.to_string(),
        Resolution::Theirs => theirs.to_string(),
        Resolution::Both => format!("{ours}{theirs}"),
    };
    let range = lux_core::selection::Selection::new(
        lux_core::position::Position::from_char(&app.buffer, start),
        lux_core::position::Position::from_char(&app.buffer, end),
    );
    app.apply_edit_operation(
        lux_core::multicursor::MultiCursor::new(range),
        |buffer, selection| lux_core::edit_ops::insert_text(buffer, selection, &replacement),
    );
    app.sync_active_document_to_entry();
    refresh_git_state(app);
    app.scheduler.invalidate_all();
    if let Some(gpu) = &app.gpu_window {
        gpu.window.request_redraw();
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stale_click_keeps_edited_or_shortened_document() {
        let mut app =
            App::new(include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec());
        for changed in ["x", "a\nb\n<<<<<<<\nnew\n=======\ntheirs\n>>>>>>>"] {
            app.buffer =
                Buffer::from_bytes(b"a\nb\n<<<<<<<\nold\n=======\ntheirs\n>>>>>>>").unwrap();
            app.ui.git.conflict_blocks = find_conflict_blocks(&app.buffer);
            app.buffer = Buffer::from_bytes(changed.as_bytes()).unwrap();
            assert!(!resolve_conflict(&mut app, 0, Resolution::Ours));
            assert_eq!(app.buffer.text(), changed);
        }
    }

    #[test]
    fn diff3_both_skips_base_and_preserves_crlf() {
        let mut app =
            App::new(include_bytes!("../../../lux-render/tests/fixtures/ahem.ttf").to_vec());
        app.buffer = Buffer::from_bytes(b"<<<<<<< HEAD\r\nours\r\n||||||| parent\r\nbase\r\n=======\r\ntheirs\r\n>>>>>>> branch").unwrap();
        assert!(resolve_conflict_at_line(&mut app, 3, Resolution::Both));
        assert_eq!(app.buffer.text(), "ours\r\ntheirs\r\n");
    }
}
