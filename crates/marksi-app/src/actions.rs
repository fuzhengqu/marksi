use gpui::{actions, App, KeyBinding};

actions!(
    marksi,
    [
        // Original 23 customizable shortcuts (defaults bound here; dynamic custom bindings handled in window key_down)
        NewDocument,
        NewWindow,
        OpenFile,
        OpenFolder,
        SaveFile,
        SaveAs,
        OpenQuickOpen,
        OpenWorkspaceSearch,
        InsertImage,
        OpenFind,
        OpenReplace,
        CopyAsMarkdown,
        CopyAsHtml,
        CopyAsText,
        ToggleSidebar,
        ToggleViewMode,
        ZoomIn,
        ZoomOut,
        ZoomReset,
        OpenSettings,
        ToggleFocusMode,
        ToggleTypewriterMode,
        ToggleReadOnly,
        // Additional view/dialog/menu actions
        SetSourceMode,
        SetLiveMode,
        SetReadingMode,
        ToggleTheme,
        ToggleFullscreen,
        ToggleAlwaysOnTop,
        CloseWorkspace,
        OpenExport,
        ExportImagePng,
        OpenPandocExport,
        PandocImport,
        PrintPdf,
        OpenHistory,
        OpenEncoding,
        CheckForUpdates,
        OpenAbout,
        QuitApp,
        // Editor formatting actions (matching MenuOverlay Format section & editor shortcuts)
        FormatBold,
        FormatItalic,
        FormatStrike,
        FormatInlineCode,
        FormatLink,
        // Standard text editing & navigation actions
        UndoEdit,
        RedoEdit,
        CopySelection,
        CutSelection,
        PasteClipboard,
        SelectAllText,
        MoveUp,
        MoveDown,
        MoveLeft,
        MoveRight,
        SelectLeft,
        SelectRight,
        MoveHome,
        MoveEnd,
        BackspaceChar,
        DeleteChar,
        InsertNewline,
        InsertTab,
        InsertBacktab,
        EscapeOverlay,
    ]
);

#[cfg(target_os = "macos")]
macro_rules! mod_key {
    ($k:literal) => {
        concat!("cmd-", $k)
    };
}

#[cfg(not(target_os = "macos"))]
macro_rules! mod_key {
    ($k:literal) => {
        concat!("ctrl-", $k)
    };
}

/// Binds editor-level editing, formatting, navigation, F11 fullscreen, and Escape.
/// The 23 user-customizable application shortcuts from `settings.shortcuts` are
/// dispatched dynamically in `StudioApp`'s key_down handler so user edits in
/// `ShortcutEditor` take effect immediately and IME / shortcut-recording guards apply.
pub fn bind_default_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("f11", ToggleFullscreen, Some("MarksiStudio")),
        KeyBinding::new("escape", EscapeOverlay, Some("MarksiStudio")),
        // Editor formatting (matching main:src/components/MenuOverlay.tsx)
        KeyBinding::new(mod_key!("b"), FormatBold, Some("MarksiEditor")),
        KeyBinding::new(mod_key!("i"), FormatItalic, Some("MarksiEditor")),
        KeyBinding::new(mod_key!("shift-x"), FormatStrike, Some("MarksiEditor")),
        KeyBinding::new(mod_key!("`"), FormatInlineCode, Some("MarksiEditor")),
        KeyBinding::new(mod_key!("k"), FormatLink, Some("MarksiEditor")),
        // Standard editing & navigation
        KeyBinding::new(mod_key!("z"), UndoEdit, Some("MarksiEditor")),
        KeyBinding::new(mod_key!("y"), RedoEdit, Some("MarksiEditor")),
        KeyBinding::new(mod_key!("shift-z"), RedoEdit, Some("MarksiEditor")),
        KeyBinding::new(mod_key!("c"), CopySelection, Some("MarksiEditor")),
        KeyBinding::new(mod_key!("x"), CutSelection, Some("MarksiEditor")),
        KeyBinding::new(mod_key!("v"), PasteClipboard, Some("MarksiEditor")),
        KeyBinding::new(mod_key!("a"), SelectAllText, Some("MarksiEditor")),
        KeyBinding::new("up", MoveUp, Some("MarksiEditor")),
        KeyBinding::new("down", MoveDown, Some("MarksiEditor")),
        KeyBinding::new("left", MoveLeft, Some("MarksiEditor")),
        KeyBinding::new("right", MoveRight, Some("MarksiEditor")),
        KeyBinding::new("shift-left", SelectLeft, Some("MarksiEditor")),
        KeyBinding::new("shift-right", SelectRight, Some("MarksiEditor")),
        KeyBinding::new("home", MoveHome, Some("MarksiEditor")),
        KeyBinding::new("end", MoveEnd, Some("MarksiEditor")),
        KeyBinding::new("backspace", BackspaceChar, Some("MarksiEditor")),
        KeyBinding::new("delete", DeleteChar, Some("MarksiEditor")),
        KeyBinding::new("enter", InsertNewline, Some("MarksiEditor")),
        KeyBinding::new("tab", InsertTab, Some("MarksiEditor")),
        KeyBinding::new("shift-tab", InsertBacktab, Some("MarksiEditor")),
    ]);
}
