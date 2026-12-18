//! Palette commands execution.

use lux_platform::PlatformContext;

use crate::app::App;

pub(crate) fn execute_command(app: &mut App, ctx: &dyn PlatformContext, command_id: &str) {
    // Keys, menus and macros reach here without the palette's filter.
    if let Some(flag) = lux_config::experimental::flag_for_command(command_id)
        && !app.ui.settings.experimental_flags().contains(&flag.key)
    {
        app.ui.announcement = Some(format!("{command_id} needs \"{}\": true", flag.key));
        app.scheduler.invalidate_all();
        return;
    }
    match command_id {
        "workspaceEdit.rename" => {
            app.open_palette_prompt(crate::palette::PalettePrompt::Rename, "")
        }
        "workspaceEdit.quickFix" => {
            crate::lsp::workspace::request(app, ctx, None);
        }
        "file.new" => app.request_document(ctx, crate::document::Request::New),
        "file.new_window" => crate::menu::file::open_new_window(app),
        "file.open" => app.request_document(ctx, crate::document::Request::Open(None)),
        "file.save" => app.request_document(ctx, crate::document::Request::Save { save_as: false }),
        "file.save_all" => app.save_all(ctx),
        "file.save_as" => {
            app.request_document(ctx, crate::document::Request::Save { save_as: true })
        }
        "file.trim_trailing_whitespace" => app.trim_trailing_whitespace(),
        "file.ensure_final_newline" => app.ensure_final_newline(),
        "file.close_tab" => app.request_document(ctx, crate::document::Request::Close),
        "cli.install" => {
            app.ui.announcement = Some(match crate::cli::install_command() {
                Ok(message) => message,
                Err(message) => message,
            });
        }
        "cli.uninstall" => {
            app.ui.announcement = Some(match crate::cli::uninstall_command() {
                Ok(message) => message,
                Err(message) => message,
            });
        }
        "file.reopen_closed_tab" => {
            app.reopen_last_closed_tab();
        }
        "file.clone_view_to_group" => {
            app.clone_view_to_group(None);
        }
        "file.new_view_into_file" => {
            app.new_view_into_file();
        }
        "edit.undo" => {
            if app.undo_step() {
                crate::split::clone_view::clamp_cloned_panes_after_undo(app);
            }
        }
        "edit.redo" => {
            if app.redo_step() {
                crate::split::clone_view::clamp_cloned_panes_after_undo(app);
            }
        }
        "edit.cut" => app.cut_to_clipboard(Some(ctx.clipboard())),
        "edit.copy" => {
            app.copy_to_clipboard(Some(ctx.clipboard()));
        }
        "edit.paste" => app.paste_from_clipboard(Some(ctx.clipboard())),
        "edit.select_all" => {
            app.cursors =
                lux_core::multicursor::MultiCursor::new(lux_core::selection::Selection::new(
                    lux_core::position::Position::document_start(),
                    lux_core::position::Position::document_end(&app.buffer),
                ));
            app.reset_goal_columns();
        }
        "edit.soft_undo" => app.soft_undo(),
        "edit.soft_redo" => app.soft_redo(),
        "edit.transpose" => {
            if !app.editing_blocked() {
                let op = lux_core::edit_ops::transpose_op(&app.buffer, &app.cursors);
                app.apply_edit_operation(app.cursors.clone(), op);
            }
        }
        "edit.duplicate_line" => {
            app.apply_edit_operation(app.cursors.clone(), lux_core::edit_ops::duplicate_line);
        }
        "edit.insert_line_after" => {
            app.apply_edit_operation(app.cursors.clone(), lux_core::edit_ops::insert_line_after);
        }
        "edit.insert_line_before" => {
            app.apply_edit_operation(app.cursors.clone(), lux_core::edit_ops::insert_line_before);
        }
        "edit.delete_line" => {
            app.apply_edit_operation(app.cursors.clone(), lux_core::edit_ops::delete_line);
        }
        "edit.swap_line_up" => {
            app.apply_edit_operation(app.cursors.clone(), lux_core::edit_ops::move_line_up);
        }
        "edit.swap_line_down" => {
            app.apply_edit_operation(app.cursors.clone(), lux_core::edit_ops::move_line_down);
        }
        "edit.join_lines" => {
            app.apply_edit_operation(app.cursors.clone(), lux_core::edit_ops::join_lines);
        }
        "edit.indent" => {
            app.apply_edit_operation(app.cursors.clone(), lux_core::edit_ops::indent);
        }
        "edit.reindent" => app.reindent(),
        "edit.dedent" => {
            app.apply_edit_operation(app.cursors.clone(), lux_core::edit_ops::dedent);
        }
        "markdown.toggle_preview" => {
            crate::markdown_preview::toggle(app);
        }
        "edit.toggle_comment" => crate::input::comment::toggle_line_or_block(app),
        "edit.toggle_block_comment" => crate::input::comment::toggle_block(app),
        "edit.upper_case" | "edit.lower_case" | "edit.toggle_case" => {
            use lux_core::edit_ops::{CaseChange, change_case};
            let case = match command_id {
                "edit.upper_case" => CaseChange::Upper,
                "edit.lower_case" => CaseChange::Lower,
                _ => CaseChange::Toggle,
            };
            app.apply_edit_operation(app.cursors.clone(), |buffer, selection| {
                change_case(buffer, selection, case)
            });
        }
        "edit.sort_lines" | "edit.sort_lines_descending" => {
            let ascending = command_id == "edit.sort_lines";
            let selections = if app.cursors.cursors().iter().all(|s| s.is_empty()) {
                lux_core::multicursor::MultiCursor::new(lux_core::selection::Selection::new(
                    lux_core::position::Position::document_start(),
                    lux_core::position::Position::document_end(&app.buffer),
                ))
            } else {
                app.cursors.clone()
            };
            app.apply_edit_operation(selections, |buffer, selection| {
                lux_core::edit_ops::sort_lines(buffer, selection, ascending)
            });
        }
        "goto.back" => crate::goto::history::travel(app, false),
        "goto.forward" => crate::goto::history::travel(app, true),
        "goto.set_mark" => crate::goto::history::set_mark(app),
        "goto.mark" => crate::goto::history::visit_mark(app, false),
        "goto.select_to_mark" => crate::goto::history::select_to_mark(app),
        "goto.swap_mark" => crate::goto::history::visit_mark(app, true),
        "find" => crate::search::open_find(app, false),
        "find.use_selection" => crate::search::use_selection_for_find(app),
        "find.replace" => crate::search::open_find(app, true),
        "find.next" => crate::search::find_next(app),
        "find.prev" => crate::search::find_prev(app),
        "find.all" => crate::search::find_all(app),
        "selection.expand_to_word" => app.expand_to_word(),

        "selection.next_occurrence" => app.select_next_occurrence(),
        "selection.skip_occurrence" => app.skip_current_occurrence(),
        "selection.all_occurrences" => app.select_all_occurrences(),
        "selection.split_into_lines" => app.split_selection_into_lines(),
        "selection.add_cursor_above" => app.add_cursor_above(),
        "selection.add_cursor_below" => app.add_cursor_below(),
        "selection.expand_to_line" => app.expand_to_line(),
        "selection.shrink_scope" => app.shrink_to_scope(),
        "goto.breadcrumbs" => app.show_breadcrumbs(),
        "selection.expand_to_scope" => app.expand_to_scope(),
        "selection.expand_to_tag" => app.expand_to_tag(),
        "selection.jump_to_matching_bracket" => app.jump_to_matching_bracket(),
        "bookmark.toggle" => app.toggle_bookmark(),
        "bookmark.next" => app.next_bookmark(),
        "bookmark.prev" => app.prev_bookmark(),
        "bookmark.clear" => app.clear_bookmarks(),
        "bookmark.select_all" => app.select_all_bookmarks(),
        "code.fold" => app.fold_at_cursor(),
        "code.unfold" => app.unfold_at_cursor(),
        "code.fold_all" => app.fold_all(),
        "code.unfold_all" => app.unfold_all(),
        "code.fold_level_1" => app.fold_by_level(1),
        "code.fold_level_2" => app.fold_by_level(2),
        "code.fold_level_3" => app.fold_by_level(3),
        "code.fold_level_4" => app.fold_by_level(4),
        "code.fold_level_5" => app.fold_by_level(5),
        "view.next_tab" => {
            app.cycle_tab(true);
        }
        "view.prev_tab" => {
            app.cycle_tab(false);
        }
        "view.toggle_line_endings" | lux_ui::status_bar::CHANGE_EOL_COMMAND => {
            crate::status_bar::toggle_eol(&mut app.buffer);
        }
        "view.toggle_indentation" | lux_ui::status_bar::CHANGE_INDENTATION_COMMAND => {
            crate::status_bar::toggle_indent(&mut app.buffer);
        }
        "view.toggle_encoding" | lux_ui::status_bar::CHANGE_ENCODING_COMMAND => {
            crate::status_bar::toggle_encoding(&mut app.buffer);
        }
        lux_ui::status_bar::SHOW_BRANCH_COMMAND | "git.switch_branch" => {
            crate::git::request_branch_list(app, false);
        }
        "git.create_branch" => crate::git::request_branch_list(app, true),
        "view.change_language_mode" | lux_ui::status_bar::CHANGE_LANGUAGE_COMMAND => {
            app.open_language_picker();
        }
        "view.toggle_side_bar" => {
            app.toggle_sidebar();
        }
        "view.reveal_active_file" => {
            crate::sidebar::reveal_open_document(app);
            app.chrome
                .focus
                .set_focus(lux_ui::focus::FocusTarget::FileTree);
            crate::focus::sync_surface_focus(app, lux_ui::focus::FocusTarget::FileTree);
            app.scheduler.invalidate_all();
        }
        "view.toggle_minimap" => {
            app.toggle_minimap();
        }
        "view.toggle_word_wrap" => {
            app.toggle_word_wrap();
            #[cfg(target_os = "macos")]
            crate::menu::macos::update_view_checkmarks(app);
        }
        "view.toggle_full_screen" => {
            app.toggle_full_screen();
        }
        "view.toggle_distraction_free" => {
            app.toggle_distraction_free();
            #[cfg(target_os = "macos")]
            crate::menu::macos::update_view_checkmarks(app);
        }
        "view.split_right" => {
            app.split_editor_right();
        }
        "view.split_down" => {
            app.split_editor_down();
        }
        "view.close_split" => {
            app.close_active_split();
        }
        "view.focus_next_split" => {
            app.focus_next_split();
        }
        "view.layout_single" => {
            app.set_layout(crate::split::LayoutPreset::Single);
        }
        "view.layout_columns_2" => {
            app.set_layout(crate::split::LayoutPreset::Columns2);
        }
        "view.layout_columns_3" => {
            app.set_layout(crate::split::LayoutPreset::Columns3);
        }
        "view.layout_columns_4" => {
            app.set_layout(crate::split::LayoutPreset::Columns4);
        }
        "view.layout_rows_2" => {
            app.set_layout(crate::split::LayoutPreset::Rows2);
        }
        "view.layout_rows_3" => {
            app.set_layout(crate::split::LayoutPreset::Rows3);
        }
        "view.layout_grid_2x2" => {
            app.set_layout(crate::split::LayoutPreset::Grid2x2);
        }
        "view.focus_group_1" => {
            app.focus_group(0);
        }
        "view.focus_group_2" => {
            app.focus_group(1);
        }
        "view.focus_group_3" => {
            app.focus_group(2);
        }
        "view.focus_group_4" => {
            app.focus_group(3);
        }
        "view.move_to_group_1" => {
            app.move_to_group(0);
        }
        "view.move_to_group_2" => {
            app.move_to_group(1);
        }
        "view.move_to_group_3" => {
            app.move_to_group(2);
        }
        "view.move_to_group_4" => {
            app.move_to_group(3);
        }
        "find.find_in_files" => {
            app.open_project_find();
        }

        "find.replace_in_files" => {
            app.open_project_replace();
        }
        "find.next_result" => {
            app.next_result(Some(ctx));
        }
        "find.prev_result" => {
            app.prev_result(Some(ctx));
        }
        "goto.anything" => {
            app.toggle_goto_anything();
        }
        "goto.line" | lux_ui::status_bar::GOTO_LINE_COMMAND => {
            app.open_goto_anything(":");
        }
        "goto.symbol" => {
            app.open_goto_anything("@");
        }
        "goto.symbol_in_project" => {
            app.open_goto_project_symbols();
        }
        "goto.word" => {
            app.open_goto_anything("#");
        }
        "file.open_folder" => {
            app.open_folder_dialog(ctx);
        }
        "git.view_diff" => crate::git::request_diff(app),
        "git.stage_file" => crate::git::request_stage_file(app, true),
        "git.unstage_file" => crate::git::request_stage_file(app, false),
        "git.stage_hunk" => crate::git::request_stage_cursor_hunk(app),
        "git.unstage_hunk" => crate::git::request_unstage_cursor_hunk(app),
        "git.accept_current" => {
            let line = app.cursors.primary().head.line;
            crate::git::resolve_conflict_at_line(
                app,
                line,
                lux_git::merge_conflicts::Resolution::Ours,
            );
        }
        "git.accept_incoming" => {
            let line = app.cursors.primary().head.line;
            crate::git::resolve_conflict_at_line(
                app,
                line,
                lux_git::merge_conflicts::Resolution::Theirs,
            );
        }
        "git.accept_both" => {
            let line = app.cursors.primary().head.line;
            crate::git::resolve_conflict_at_line(
                app,
                line,
                lux_git::merge_conflicts::Resolution::Both,
            );
        }
        "git.amend" => crate::git::open_amend_prompt(app),
        "git.blame_line" => crate::git::request_review(app, true),
        "git.diff_side_by_side" => crate::git::request_review(app, false),
        "git.commit_staged" => crate::git::open_commit_prompt(app),
        "git.status" => crate::git::request_status(app),
        "git.blame" => crate::git::request_blame(app),
        "git.history" => crate::git::request_history(app),
        "lsp.restart" => crate::lsp::management::restart(app, ctx),
        "lsp.logs" => crate::lsp::management::logs(app),
        "lsp.goto_definition" => {
            crate::lsp::goto_definition(app, ctx);
        }
        "lsp.find_references" => {
            crate::lsp::find_references(app, ctx);
        }
        "lsp.format_document" => {
            crate::lsp::format_document(app, ctx);
        }
        "lsp.toggle_problems" => {
            app.ui.lsp.problems.visible = !app.ui.lsp.problems.visible;
            app.scheduler.invalidate_all();
        }
        "lsp.hover" => {
            crate::lsp::request_hover(app, ctx);
        }
        "terminal.toggle" => {
            app.ui.term.visible = !app.ui.term.visible;
            if app.ui.term.visible {
                app.ui.term.focused = true;
                let root = app.workspace_root();
                if let Err(error) = app.ui.term.ensure_session(root.as_deref()) {
                    app.ui.announcement = Some(format!("Cannot open terminal: {error}"));
                }
            } else {
                app.ui.term.focused = false;
            }
            app.update_viewport_dimensions();
            app.scheduler.invalidate_all();
        }
        "terminal.new" => {
            app.ui.term.visible = true;
            app.ui.term.focused = true;
            let root = app.workspace_root();
            if let Err(error) = app.ui.term.spawn_session(None, None, root.as_deref()) {
                app.ui.announcement = Some(format!("Cannot open terminal: {error}"));
            }
            app.update_viewport_dimensions();
            app.scheduler.invalidate_all();
        }
        "terminal.close" => {
            app.ui.term.close_active_session();
            app.scheduler.invalidate_all();
        }
        "terminal.cancel_task" => {
            if app.ui.build.task_id.is_some() && app.ui.term.active_task == app.ui.build.task_id {
                app.cancel_build();
            } else {
                app.ui.term.cancel_active_task();
            }
            app.scheduler.invalidate_all();
        }
        "terminal.clear" => {
            if let Some(pty) = app.ui.term.active_pty_mut() {
                let _ = pty.enqueue_input(vec![0x0c]);
            }
            app.scheduler.invalidate_all();
        }
        "plugin.install_samples"
        | "plugin.run_echo"
        | "plugin.run_fmt"
        | "plugin.line_count"
        | "plugin.disable_count"
        | "plugin.enable_count"
        | "plugin.remove_count" => {
            crate::plugin::jobs::schedule(app, Some(ctx), command_id);
        }
        "plugin.apply_theme" => {
            // The old command painted only the editor colors and left the
            // tabs, status bar, and syntax theme behind. It is no longer
            // listed. The id still opens the one Color Theme picker.
            app.open_theme_picker();
        }
        "preferences.color_theme" | "workbench.action.selectTheme" => {
            app.open_theme_picker();
        }
        "preferences.open_settings_json" => {
            crate::settings::open_settings_json(app, ctx);
        }
        "view.zoom_in" => app.zoom_font(1.0),
        "view.zoom_out" => app.zoom_font(-1.0),
        "view.zoom_reset" => app.reset_font_zoom(),
        "preferences.open_settings_ui" => {
            crate::modal::dismiss_all_modals(app);
            app.ui.settings.open_settings_ui();
            app.scheduler.invalidate_all();
        }
        "preferences.import_vscode" => {
            crate::settings::importers::import(
                app,
                ctx,
                crate::settings::importers::Source::VsCode,
            );
        }
        "preferences.import_sublime" => {
            crate::settings::importers::import(
                app,
                ctx,
                crate::settings::importers::Source::Sublime,
            );
        }
        "build.build" => {
            app.build(Some(ctx));
        }
        "build.build_with" => {
            app.build_with(Some(ctx));
        }
        "build.cancel" => {
            app.cancel_build();
        }
        "project.open_project" => {
            app.open_project_dialog(ctx);
        }
        "project.save_project_as" => {
            app.save_project_as_dialog(ctx);
        }
        "project.quick_switch" => {
            app.quick_switch_project();
        }
        "project.close_project" => {
            app.close_project();
        }
        "keys.inspect" => app.open_palette_prompt(crate::palette::PalettePrompt::InspectKeys, ""),
        "keys.reset" => app.open_palette_prompt(crate::palette::PalettePrompt::ResetKeys, ""),
        "snippet.import" => crate::snippets::import::pick(app, ctx),
        "snippet.insert" => {
            crate::snippets::dispatch::open_snippet_picker(app);
        }
        "snippet.next_tabstop" => {
            if let Some(session) = &mut app.snippet_session {
                if let Some(sel) = session.next(&app.buffer) {
                    app.cursors = lux_core::multicursor::MultiCursor::new(sel);
                    app.reset_goal_columns();
                } else {
                    app.snippet_session = None;
                }
            }
        }
        "snippet.prev_tabstop" => {
            if let Some(session) = &mut app.snippet_session
                && let Some(sel) = session.prev(&app.buffer)
            {
                app.cursors = lux_core::multicursor::MultiCursor::new(sel);
                app.reset_goal_columns();
            }
        }
        "macro.toggle_record" | "toggle_record_macro" => {
            crate::macros::dispatch::toggle_record_macro(app);
        }
        "macro.playback" | "playback_macro" => {
            crate::macros::dispatch::playback_macro(app);
        }
        "macro.save_as" | "save_macro" => {
            crate::macros::dispatch::prompt_save_macro(app);
        }
        "help.about" => {
            app.open_about_dialog();
        }
        id if id.starts_with(crate::macros::library::RUN_PREFIX) => {
            let name = &id[crate::macros::library::RUN_PREFIX.len()..];
            crate::macros::library::play_saved(app, name);
        }
        _ => {}
    }
}
