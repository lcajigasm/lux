//! Keyboard and mouse interaction for the integrated terminal dock.

use lux_platform::event::KeyEvent;
use lux_platform::{ElementState, Key, NamedKey, PlatformContext};
use lux_term::SourceLocation;

use crate::app::App;

pub(crate) fn handle_term_key(app: &mut App, ctx: &dyn PlatformContext, event: &KeyEvent) -> bool {
    if event.state != ElementState::Pressed {
        return false;
    }

    // Ctrl+` / Cmd+` toggles the dock. A Spanish Shift+Command+[ can report
    // the same grave character while the physical key is the bracket, and
    // that chord switches tabs.
    let is_grave = match event.physical {
        Some(lux_platform::event::PhysicalKey::Backquote) => true,
        Some(_) => false,
        None => matches!(&event.key, Key::Character(c) if c == "`" || c == "~"),
    };
    let is_toggle = is_grave && (app.modifiers.control || app.modifiers.meta);

    if is_toggle {
        app.ui.term.visible = !app.ui.term.visible;
        if app.ui.term.visible {
            app.chrome
                .focus
                .set_focus(lux_ui::focus::FocusTarget::Terminal);
            crate::focus::sync_surface_focus(app, lux_ui::focus::FocusTarget::Terminal);
            let root = app.workspace_root();
            if let Err(error) = app.ui.term.ensure_session(root.as_deref()) {
                app.ui.announcement = Some(format!("Cannot open terminal: {error}"));
            }
        } else {
            crate::focus::focus_editor(app);
        }
        app.update_viewport_dimensions();
        app.scheduler.invalidate_all();
        if let Some(gpu) = &app.gpu_window {
            gpu.window.request_redraw();
        }
        return true;
    }

    if !app.ui.term.visible || !app.ui.term.focused {
        return false;
    }

    // 2. Escape: unfocus terminal and return to editor
    if matches!(&event.key, Key::Named(NamedKey::Escape)) {
        crate::focus::focus_editor(app);
        app.scheduler.invalidate_all();
        if let Some(gpu) = &app.gpu_window {
            gpu.window.request_redraw();
        }
        return true;
    }

    if matches!(&event.key, Key::Character(c) if c.eq_ignore_ascii_case("v"))
        && (app.modifiers.meta || (app.modifiers.control && app.modifiers.shift))
    {
        return paste(app, ctx);
    }

    // 3. Write input to the visible PTY, never an obscured shell.
    let bytes: Option<Vec<u8>> = match &event.key {
        Key::Named(NamedKey::Enter) => Some(vec![b'\r']),
        Key::Named(NamedKey::Space) => Some(vec![b' ']),
        Key::Named(NamedKey::Backspace) => Some(vec![0x7f]),
        Key::Named(NamedKey::Tab) => Some(vec![b'\t']),
        Key::Named(NamedKey::ArrowUp) => Some(b"\x1b[A".to_vec()),
        Key::Named(NamedKey::ArrowDown) => Some(b"\x1b[B".to_vec()),
        Key::Named(NamedKey::ArrowRight) => Some(b"\x1b[C".to_vec()),
        Key::Named(NamedKey::ArrowLeft) => Some(b"\x1b[D".to_vec()),
        Key::Named(NamedKey::Home) => Some(b"\x1b[H".to_vec()),
        Key::Named(NamedKey::End) => Some(b"\x1b[F".to_vec()),
        Key::Named(NamedKey::PageUp) => Some(b"\x1b[5~".to_vec()),
        Key::Named(NamedKey::PageDown) => Some(b"\x1b[6~".to_vec()),
        Key::Named(NamedKey::Delete) => Some(b"\x1b[3~".to_vec()),
        Key::Character(c) => {
            if app.modifiers.control {
                match c.chars().next() {
                    Some('c' | 'C') => Some(vec![0x03]),
                    Some('d' | 'D') => Some(vec![0x04]),
                    Some('z' | 'Z') => Some(vec![0x1a]),
                    Some('l' | 'L') => Some(vec![0x0c]),
                    Some('a' | 'A') => Some(vec![0x01]),
                    Some('e' | 'E') => Some(vec![0x05]),
                    Some('k' | 'K') => Some(vec![0x0b]),
                    Some('u' | 'U') => Some(vec![0x15]),
                    Some('w' | 'W') => Some(vec![0x17]),
                    Some('r' | 'R') => Some(vec![0x12]),
                    _ => None,
                }
            } else if !app.modifiers.meta {
                Some(c.as_bytes().to_vec())
            } else {
                None
            }
        }
        _ => None,
    };

    if let Some(bytes) = bytes {
        let result = visible_pty(app).map(|pty| pty.enqueue_input(bytes));
        report_input(app, result);
        return true;
    }

    false
}

fn visible_pty(app: &mut App) -> Option<&mut lux_term::Pty> {
    let term = &mut app.ui.term;
    if term.show_tasks {
        term.tasks.get_mut(term.active_task?)
    } else {
        term.active_pty_mut()
    }
}

fn report_input(app: &mut App, result: Option<Result<(), lux_term::PtyError>>) {
    match result {
        Some(Ok(())) => {}
        Some(Err(error)) => app.ui.announcement = Some(format!("Terminal input failed: {error}")),
        None => app.ui.announcement = Some("No active terminal".into()),
    }
    app.scheduler.invalidate_all();
    if let Some(gpu) = &app.gpu_window {
        gpu.window.request_redraw();
    }
}

/// A terminal paste must not fall through to the document on failure.
pub(crate) fn paste(app: &mut App, ctx: &dyn PlatformContext) -> bool {
    if !app.ui.term.visible || !app.ui.term.focused || crate::modal::is_any_modal_open(app) {
        return false;
    }
    match ctx.clipboard().read_text() {
        Ok(text) => {
            let result = visible_pty(app).map(|pty| pty.paste(&text));
            report_input(app, result);
        }
        Err(error) => app.ui.announcement = Some(format!("Cannot paste: {error}")),
    }
    true
}

/// Handles mouse clicks in the bottom terminal panel.
pub(crate) fn handle_term_click(app: &mut App, ctx: &dyn PlatformContext, x: f32, y: f32) -> bool {
    // The painter draws the dock in this same rectangle.
    let Some(dock_rect) = app.frame_layout().dock.filter(|_| app.ui.term.visible) else {
        return false;
    };
    let [dock_x, term_top, dock_w, term_h] = dock_rect;
    if y < term_top || y >= term_top + term_h || x < dock_x || x >= dock_x + dock_w {
        return false;
    }

    let scale = app.scale_factor;
    let header_h = super::dock::HEADER_HEIGHT * scale;
    if y < term_top + header_h {
        // Same slots the painter draws.
        let slots = super::dock::header_slots(dock_rect, app.ui.term.session_ids.len(), scale);
        match super::dock::header_hit(&slots, scale, x) {
            super::dock::HeaderHit::CloseTab(i) => {
                app.ui.term.close_session(i);
            }
            super::dock::HeaderHit::Tab(i) => {
                app.ui.term.active_tab = i;
                app.ui.term.show_tasks = false;
                app.ui.term.focused = true;
            }
            super::dock::HeaderHit::NewTab => {
                let root = app.workspace_root();
                if let Err(error) = app.ui.term.spawn_session(None, None, root.as_deref()) {
                    app.ui.announcement = Some(format!("Cannot open terminal: {error}"));
                }
                app.ui.term.focused = true;
            }
            super::dock::HeaderHit::Tasks => {
                app.ui.term.show_tasks = !app.ui.term.show_tasks;
            }
            super::dock::HeaderHit::ClosePanel => {
                app.ui.term.visible = false;
                app.ui.term.focused = false;
                app.update_viewport_dimensions();
            }
            super::dock::HeaderHit::Nothing => return true,
        }
        app.scheduler.invalidate_all();
        return true;
    }

    // Clicked in grid area: focus terminal and check for link jumps
    app.ui.term.focused = true;

    // Detect clickable error links on the clicked line of the shell or, in
    // the Tasks view, of the task's output. (A click used to cancel the
    // task; Cancel Build is `Cmd+Alt+C` / palette "Build: Cancel Build".)
    let row_h = 18.0 * scale;
    let grid_y = y - (term_top + header_h);
    let clicked_row = (grid_y / row_h).floor() as usize;

    let pty = if app.ui.term.show_tasks {
        app.ui.term.active_task_pty()
    } else {
        app.ui.term.active_pty()
    };
    if let Some(pty) = pty
        && let Some(link) = link_at_row(&pty.snapshot(), clicked_row)
    {
        jump_to_link(app, ctx, &link);
    }

    app.scheduler.invalidate_all();
    true
}

fn link_at_row(snapshot: &str, row: usize) -> Option<SourceLocation> {
    lux_term::detect_links(snapshot.lines().nth(row)?)
        .into_iter()
        .next()
}

fn jump_to_link(app: &mut App, ctx: &dyn PlatformContext, link: &SourceLocation) {
    if app.ui.term.show_tasks && app.ui.term.active_task == app.ui.build.task_id {
        // Use the same path normalization, line and column as F4.
        app.jump_to_source_location(link, Some(ctx));
    } else {
        let mut location = link.clone();
        if !location.path.is_absolute()
            && let Some(root) = app.workspace_root()
        {
            location.path = root.join(location.path);
        }
        app.jump_to_source_location(&location, Some(ctx));
    }
    app.ui.term.focused = false;
}

#[test]
fn duplicate_basenames_jump_to_the_clicked_diagnostic() {
    let lines = "src/lib.rs:3:4: first\nother/lib.rs:8:5: next\nlib.rs is mentioned";
    let link = link_at_row(lines, 1).unwrap();
    assert_eq!(link.path, std::path::Path::new("other/lib.rs"));
    assert_eq!(link.line, 8);
    assert!(link_at_row(lines, 2).is_none());
}
