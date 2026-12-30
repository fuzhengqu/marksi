use gpui::TestAppContext;
use marksi_core::history::DocumentDraft;
use marksi_core::settings::{SHORTCUT_DEFINITIONS, SHORTCUT_GROUPS};

use crate::app_state::StudioApp;
use crate::dialogs::encodings::ENCODING_OPTIONS;
use crate::dialogs::pandoc_dialog::PANDOC_FORMATS;
use crate::dialogs::quick_open::{rank_quick_open, QuickOpenItem};
use crate::dialogs::state::DialogModal;
use crate::tab_state::ToastTone;

#[gpui::test]
fn ui_6_settings_shortcuts_and_all_original_dialogs(cx: &mut TestAppContext) {
    let window = cx.add_window(|_window, cx| StudioApp::new(None, cx));
    let studio = window.root(cx).expect("root");

    studio.update(cx, |app, cx| {
        // Shortcut groups (4) & definitions (23) match main
        assert_eq!(SHORTCUT_GROUPS, ["File", "View", "Editing", "Writing"]);
        assert_eq!(SHORTCUT_DEFINITIONS.len(), 23);

        // Encoding (12) & Pandoc (5) options match main
        assert_eq!(ENCODING_OPTIONS.len(), 12);
        assert_eq!(ENCODING_OPTIONS[0].value, "auto");
        assert_eq!(PANDOC_FORMATS.len(), 5);

        // Settings dialog open / Escape
        app.dialogs.open_settings();
        assert_eq!(app.dialogs.modal, DialogModal::Settings);
        assert!(app.dialogs.is_modal_open());
        app.dialogs.settings.recording_shortcut = Some("save".into());
        assert!(app.dialogs.is_recording_shortcut());
        // Escape cancels shortcut recording without closing Settings
        app.dialogs.handle_escape();
        assert!(!app.dialogs.is_recording_shortcut());
        assert_eq!(app.dialogs.modal, DialogModal::Settings);
        app.dialogs.handle_escape();
        assert_eq!(app.dialogs.modal, DialogModal::None);

        // QuickOpen fuzzy ranking & open
        let items = vec![
            QuickOpenItem {
                path: "/ws/guide.md".into(),
                name: "guide.md".into(),
                relative_path: Some("guide.md".into()),
                recent: true,
            },
            QuickOpenItem {
                path: "/ws/docs/notes.md".into(),
                name: "notes.md".into(),
                relative_path: Some("docs/notes.md".into()),
                recent: false,
            },
        ];
        let ranked = rank_quick_open(&items, "gui", 60);
        assert_eq!(ranked.len(), 1);
        assert_eq!(ranked[0].item.name, "guide.md");
        app.dialogs.open_quick_open();
        assert_eq!(app.dialogs.modal, DialogModal::QuickOpen);

        // Encoding, Export, Pandoc, History, Update, About dialogs
        app.dialogs.open_encoding("UTF-8");
        assert_eq!(app.dialogs.modal, DialogModal::Encoding);
        assert_eq!(app.dialogs.encoding.selected, "utf-8");

        app.dialogs.open_export();
        assert_eq!(app.dialogs.modal, DialogModal::Export);
        assert!(app.dialogs.export.draft.is_none());

        app.dialogs.open_pandoc();
        assert_eq!(app.dialogs.modal, DialogModal::Pandoc);

        app.dialogs.open_history();
        assert_eq!(app.dialogs.modal, DialogModal::History);

        app.dialogs.open_update();
        assert_eq!(app.dialogs.modal, DialogModal::Update);

        app.dialogs.open_about();
        assert_eq!(app.dialogs.modal, DialogModal::About);
        app.dialogs.close_all();
        assert!(!app.dialogs.is_modal_open());

        // DraftRecovery cannot be dismissed by Escape
        app.dialogs.set_draft_to_recover(Some(DocumentDraft {
            window_id: "main".into(),
            path: None,
            name: "Untitled.md".into(),
            content: "Unsaved draft".into(),
            saved_content: String::new(),
            encoding: "UTF-8".into(),
            line_ending: "LF".into(),
            has_bom: false,
            modified_ms: None,
            updated_at: 1_700_000_000_000,
        }));
        assert!(app.dialogs.is_modal_open());
        app.dialogs.handle_escape();
        assert!(app.dialogs.draft_to_recover.is_some());
        app.dialogs.set_draft_to_recover(None);

        // Toast with tone
        app.show_toast("Saved", ToastTone::Success, cx);
        assert!(app.dialogs.toast.is_some());
        app.dialogs.dismiss_toast();
        assert!(app.dialogs.toast.is_none());
    });
}
