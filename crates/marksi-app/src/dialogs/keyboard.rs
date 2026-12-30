use gpui::{ClipboardItem, Context, KeyDownEvent, Window};

use crate::app_state::StudioApp;
use crate::dialogs::encodings::submit_reopen_encoding;
use crate::dialogs::export_dialog::mutate_export_draft;
use crate::dialogs::lightbox::{adjust_lightbox_zoom, LIGHTBOX_ZOOM_STEP};
use crate::dialogs::quick_open::{choose_quick_open_index, quick_open_results};
use crate::dialogs::shortcut_editor::handle_shortcut_recording_key;
use crate::dialogs::state::{DialogInputField, DialogModal};

/// Routes keyboard events while any dialog/overlay modal is open.
/// Implements:
/// - ShortcutEditor key capture (Esc cancels recording, Backspace/Delete unbinds)
/// - Lightbox shortcuts (`+`/`=`, `-`/`_`, `0`, `Esc`)
/// - QuickOpen navigation (`Up`/`Down`/`Enter`/`Esc`) and live search input
/// - Dialog text inputs & textareas (typing, Backspace, Enter, Ctrl+V/C/A)
/// - Focus trap (`Tab` / `Shift+Tab` stays inside modal and stops propagation)
/// - `Escape` dismissal (respecting busy states and never auto-dismissing DraftRecovery)
///
/// Returns `true` when the key was handled by a dialog (blocking editor/global leak).
pub fn handle_dialog_key_down(
    app: &mut StudioApp,
    event: &KeyDownEvent,
    _window: &mut Window,
    cx: &mut Context<StudioApp>,
) -> bool {
    if !app.dialogs.is_modal_open() {
        return false;
    }

    // 1. Draft recovery requires explicit Discard or Recover button (never Escape-dismissed).
    if app.dialogs.draft_to_recover.is_some() {
        if event.keystroke.key.eq_ignore_ascii_case("tab") {
            let count = 2usize;
            app.dialogs.focus_index = cycle_index(
                app.dialogs.focus_index,
                count,
                event.keystroke.modifiers.shift,
            );
            cx.stop_propagation();
            cx.notify();
        } else {
            cx.stop_propagation();
        }
        return true;
    }

    // 2. Active ShortcutEditor recording intercepts every keystroke first.
    if app.dialogs.is_recording_shortcut() {
        cx.stop_propagation();
        return handle_shortcut_recording_key(app, event, cx);
    }

    let key = event.keystroke.key.as_str();
    let mods = event.keystroke.modifiers;

    // 3. Image lightbox keyboard controls (+, -, 0, Esc).
    if app.dialogs.modal == DialogModal::Lightbox {
        cx.stop_propagation();
        if key.eq_ignore_ascii_case("escape") {
            app.dialogs.close_all();
            cx.notify();
            return true;
        }
        if let Some(ref mut lb) = app.dialogs.lightbox {
            if key == "+" || key == "=" || event.keystroke.key_char.as_deref() == Some("+") {
                adjust_lightbox_zoom(lb, LIGHTBOX_ZOOM_STEP);
                cx.notify();
            } else if key == "-" || key == "_" || event.keystroke.key_char.as_deref() == Some("-") {
                adjust_lightbox_zoom(lb, -LIGHTBOX_ZOOM_STEP);
                cx.notify();
            } else if key == "0" {
                lb.zoom = 1.0;
                cx.notify();
            }
        }
        return true;
    }

    // 4. Escape closes open select dropdown first, otherwise closes modal unless busy.
    if key.eq_ignore_ascii_case("escape") {
        cx.stop_propagation();
        if app.dialogs.open_select.is_some() {
            app.dialogs.open_select = None;
            cx.notify();
            return true;
        }
        if !app.dialogs.is_modal_busy() {
            app.dialogs.close_all();
            cx.notify();
        }
        return true;
    }

    // 5. Focus trap: keep Tab / Shift+Tab cycling within the active dialog.
    if key.eq_ignore_ascii_case("tab") {
        cx.stop_propagation();
        let fields = focusable_inputs_for_modal(app.dialogs.modal, app.dialogs.settings.json_open);
        if !fields.is_empty() {
            let cur_pos = app
                .dialogs
                .active_input
                .and_then(|f| fields.iter().position(|&cand| cand == f));
            let next_idx = match cur_pos {
                Some(idx) => cycle_index(idx, fields.len(), mods.shift),
                None => 0,
            };
            app.dialogs.active_input = Some(fields[next_idx]);
            app.dialogs.focus_index = next_idx;
        } else {
            app.dialogs.focus_index = cycle_index(app.dialogs.focus_index, 4, mods.shift);
        }
        cx.notify();
        return true;
    }

    // 6. QuickOpen navigation keys.
    if app.dialogs.modal == DialogModal::QuickOpen {
        cx.stop_propagation();
        let count = quick_open_results(app).len();
        if key.eq_ignore_ascii_case("down") {
            if count > 0 {
                app.dialogs.quick_open.active_index =
                    (app.dialogs.quick_open.active_index + 1) % count;
            }
            cx.notify();
            return true;
        }
        if key.eq_ignore_ascii_case("up") {
            if count > 0 {
                app.dialogs.quick_open.active_index =
                    (app.dialogs.quick_open.active_index + count - 1) % count;
            }
            cx.notify();
            return true;
        }
        if key.eq_ignore_ascii_case("enter") {
            let idx = app.dialogs.quick_open.active_index;
            choose_quick_open_index(app, idx, cx);
            return true;
        }
        // Typing routes directly into QuickOpenSearch even if focus clicked elsewhere inside.
        app.dialogs.active_input = Some(DialogInputField::QuickOpenSearch);
        if handle_text_input_key(app, DialogInputField::QuickOpenSearch, event, cx) {
            app.dialogs.quick_open.active_index = 0;
            cx.notify();
        }
        return true;
    }

    // 7. Encoding dialog Enter submits reopen.
    if app.dialogs.modal == DialogModal::Encoding && key.eq_ignore_ascii_case("enter") {
        cx.stop_propagation();
        submit_reopen_encoding(app, cx);
        return true;
    }

    // 8. Active text / textarea field editing inside Settings or Export dialogs.
    if let Some(field) = app.dialogs.active_input {
        cx.stop_propagation();
        if handle_text_input_key(app, field, event, cx) {
            cx.notify();
        }
        return true;
    }

    // Block stray keystrokes from leaking to the editor behind the modal scrim.
    cx.stop_propagation();
    true
}

fn cycle_index(current: usize, len: usize, backwards: bool) -> usize {
    if len == 0 {
        return 0;
    }
    if backwards {
        (current + len - 1) % len
    } else {
        (current + 1) % len
    }
}

fn focusable_inputs_for_modal(modal: DialogModal, json_open: bool) -> Vec<DialogInputField> {
    match modal {
        DialogModal::QuickOpen => vec![DialogInputField::QuickOpenSearch],
        DialogModal::Export => vec![
            DialogInputField::ExportHeader,
            DialogInputField::ExportFooter,
        ],
        DialogModal::Settings => {
            let mut list = vec![
                DialogInputField::SettingsAssetFolder,
                DialogInputField::SettingsImageRootPath,
                DialogInputField::SettingsImageRootUrl,
                DialogInputField::SettingsCustomExportProgram,
                DialogInputField::SettingsCustomExportArgs,
                DialogInputField::SettingsPandocPath,
            ];
            if json_open {
                list.push(DialogInputField::SettingsJson);
            }
            list
        }
        _ => Vec::new(),
    }
}

fn handle_text_input_key(
    app: &mut StudioApp,
    field: DialogInputField,
    event: &KeyDownEvent,
    cx: &mut Context<StudioApp>,
) -> bool {
    let key = event.keystroke.key.as_str();
    let mods = event.keystroke.modifiers;
    let primary_mod = mods.control || mods.platform;

    if primary_mod && key.eq_ignore_ascii_case("c") {
        let current = read_field_value(app, field);
        cx.write_to_clipboard(ClipboardItem::new_string(current));
        return false;
    }

    if primary_mod && key.eq_ignore_ascii_case("v") {
        if let Some(pasted) = cx.read_from_clipboard().and_then(|c| c.text()) {
            let cleaned = if field.is_multiline() {
                pasted.replace("\r\n", "\n")
            } else {
                pasted.replace(['\r', '\n'], " ")
            };
            mutate_field_value(app, field, |buf| buf.push_str(&cleaned));
            return true;
        }
        return false;
    }

    if primary_mod && key.eq_ignore_ascii_case("backspace") {
        mutate_field_value(app, field, |buf| buf.clear());
        return true;
    }

    if key.eq_ignore_ascii_case("backspace") {
        mutate_field_value(app, field, |buf| {
            buf.pop();
        });
        return true;
    }

    if key.eq_ignore_ascii_case("enter") {
        if field.is_multiline() {
            mutate_field_value(app, field, |buf| buf.push('\n'));
            return true;
        }
        return false;
    }

    if !primary_mod && !mods.alt {
        if let Some(ref text) = event.keystroke.key_char {
            if !text.is_empty() && !text.chars().all(char::is_control) {
                let filtered: String = text.chars().filter(|c| !c.is_control()).collect();
                if !filtered.is_empty() {
                    mutate_field_value(app, field, |buf| buf.push_str(&filtered));
                    return true;
                }
            }
        }
    }

    false
}

fn read_field_value(app: &StudioApp, field: DialogInputField) -> String {
    match field {
        DialogInputField::QuickOpenSearch => app.dialogs.quick_open.query.clone(),
        DialogInputField::SettingsAssetFolder => app.settings.image_asset_folder.clone(),
        DialogInputField::SettingsImageRootPath => app.settings.image_root_path.clone(),
        DialogInputField::SettingsImageRootUrl => app.settings.image_root_url.clone(),
        DialogInputField::SettingsCustomExportProgram => {
            app.trusted_tools.custom_export_program.clone()
        }
        DialogInputField::SettingsCustomExportArgs => app.trusted_tools.custom_export_args.clone(),
        DialogInputField::SettingsPandocPath => app.trusted_tools.pandoc_path.clone(),
        DialogInputField::SettingsJson => app.dialogs.settings.json_text.clone(),
        DialogInputField::ExportHeader => app
            .dialogs
            .export
            .draft
            .as_ref()
            .map(|d| d.header.clone())
            .unwrap_or_else(|| app.settings.export_options.header.clone()),
        DialogInputField::ExportFooter => app
            .dialogs
            .export
            .draft
            .as_ref()
            .map(|d| d.footer.clone())
            .unwrap_or_else(|| app.settings.export_options.footer.clone()),
    }
}

fn mutate_field_value(app: &mut StudioApp, field: DialogInputField, f: impl FnOnce(&mut String)) {
    match field {
        DialogInputField::QuickOpenSearch => {
            f(&mut app.dialogs.quick_open.query);
        }
        DialogInputField::SettingsAssetFolder => {
            f(&mut app.settings.image_asset_folder);
            truncate_chars(&mut app.settings.image_asset_folder, 120);
            app.save_settings();
        }
        DialogInputField::SettingsImageRootPath => {
            f(&mut app.settings.image_root_path);
            truncate_chars(&mut app.settings.image_root_path, 4096);
            app.save_settings();
        }
        DialogInputField::SettingsImageRootUrl => {
            f(&mut app.settings.image_root_url);
            truncate_chars(&mut app.settings.image_root_url, 4096);
            app.save_settings();
        }
        DialogInputField::SettingsCustomExportProgram => {
            f(&mut app.trusted_tools.custom_export_program);
            truncate_chars(&mut app.trusted_tools.custom_export_program, 1024);
            app.settings.custom_export_program = app.trusted_tools.custom_export_program.clone();
            app.save_settings();
        }
        DialogInputField::SettingsCustomExportArgs => {
            f(&mut app.trusted_tools.custom_export_args);
            truncate_chars(&mut app.trusted_tools.custom_export_args, 32_768);
            app.settings.custom_export_args = app.trusted_tools.custom_export_args.clone();
            app.save_settings();
        }
        DialogInputField::SettingsPandocPath => {
            f(&mut app.trusted_tools.pandoc_path);
            truncate_chars(&mut app.trusted_tools.pandoc_path, 4096);
            app.settings.pandoc_path = app.trusted_tools.pandoc_path.clone();
            app.dialogs.settings.pandoc_detected = None;
            app.dialogs.settings.pandoc_error = None;
            app.save_settings();
        }
        DialogInputField::SettingsJson => {
            f(&mut app.dialogs.settings.json_text);
        }
        DialogInputField::ExportHeader => {
            mutate_export_draft(app, |d| {
                f(&mut d.header);
                truncate_chars(&mut d.header, 120);
            });
        }
        DialogInputField::ExportFooter => {
            mutate_export_draft(app, |d| {
                f(&mut d.footer);
                truncate_chars(&mut d.footer, 120);
            });
        }
    }
}

fn truncate_chars(value: &mut String, max_chars: usize) {
    if value.chars().count() > max_chars {
        *value = value.chars().take(max_chars).collect();
    }
}
