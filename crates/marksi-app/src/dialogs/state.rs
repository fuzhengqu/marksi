use std::cell::Cell;
use std::path::PathBuf;

use gpui::ScrollHandle;
use marksi_core::history::{DocumentDraft, HistoryContent, HistoryEntry};
use marksi_core::settings::ExportOptions;
use marksi_core::update::{ReleaseInfo, UpdateStatus};

use crate::dialogs::encodings::encoding_option;
use crate::dialogs::pandoc_dialog::PandocFormat;
use crate::tab_state::ToastTone;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DialogModal {
    #[default]
    None,
    Settings,
    Export,
    Encoding,
    Pandoc,
    History,
    QuickOpen,
    Update,
    About,
    Lightbox,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialogInputField {
    QuickOpenSearch,
    SettingsAssetFolder,
    SettingsImageRootPath,
    SettingsImageRootUrl,
    SettingsCustomExportProgram,
    SettingsCustomExportArgs,
    SettingsPandocPath,
    SettingsJson,
    ExportHeader,
    ExportFooter,
}

impl DialogInputField {
    pub fn is_multiline(self) -> bool {
        matches!(self, Self::SettingsCustomExportArgs | Self::SettingsJson)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectDropdownId {
    SettingsTheme,
    SettingsTextDirection,
    SettingsCustomTheme,
    SettingsAutoSaveDelay,
    ExportProfile,
    ExportPageSize,
    ExportOrientation,
    ExportMargin,
    PandocFormat,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToastMessage {
    pub id: u64,
    pub message: String,
    pub tone: ToastTone,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LightboxState {
    pub path: PathBuf,
    pub alt: String,
    pub zoom: f32,
}

#[derive(Default)]
pub struct SettingsDialogState {
    pub pandoc_detected: Option<String>,
    pub pandoc_error: Option<String>,
    pub pandoc_detecting: bool,
    pub clearing_remote_cache: bool,
    pub json_open: bool,
    pub json_text: String,
    pub json_error: Option<String>,
    pub json_warnings: Vec<String>,
    pub themes_loading: bool,
    pub themes_error: Option<String>,
    pub recording_shortcut: Option<String>,
    pub shortcut_error: Option<String>,
    pub themes_queued: Cell<bool>,
    pub scroll: ScrollHandle,
}

#[derive(Default)]
pub struct ExportDialogState {
    pub draft: Option<ExportOptions>,
    pub busy: bool,
    pub scroll: ScrollHandle,
}

pub struct EncodingDialogState {
    pub selected: String,
    pub busy: bool,
    pub error: Option<String>,
    pub scroll: ScrollHandle,
}

impl Default for EncodingDialogState {
    fn default() -> Self {
        Self {
            selected: "auto".to_string(),
            busy: false,
            error: None,
            scroll: ScrollHandle::default(),
        }
    }
}

pub struct PandocDialogState {
    pub format: PandocFormat,
    pub detected: Option<String>,
    pub detect_error: Option<String>,
    pub detecting: bool,
    pub busy: bool,
    pub probe_queued: Cell<bool>,
}

impl Default for PandocDialogState {
    fn default() -> Self {
        Self {
            format: PandocFormat::Docx,
            detected: None,
            detect_error: None,
            detecting: false,
            busy: false,
            probe_queued: Cell::new(false),
        }
    }
}

#[derive(Default)]
pub struct HistoryDialogState {
    pub entries: Vec<HistoryEntry>,
    pub selected_id: Option<String>,
    pub snapshot: Option<HistoryContent>,
    pub loading: bool,
    pub busy: bool,
    pub error: Option<String>,
    pub confirm_clear: bool,
    pub load_queued: Cell<bool>,
    pub list_scroll: ScrollHandle,
    pub content_scroll: ScrollHandle,
}

#[derive(Default)]
pub struct QuickOpenState {
    pub query: String,
    pub active_index: usize,
    pub scroll: ScrollHandle,
}

#[derive(Default)]
pub struct UpdateDialogState {
    pub result: Option<UpdateStatus>,
    pub checking: bool,
    pub check_queued: Cell<bool>,
    pub notes_scroll: ScrollHandle,
}

#[derive(Default)]
pub struct AboutDialogState {
    pub notices_open: bool,
    pub notices_scroll: ScrollHandle,
}

#[derive(Default)]
pub struct DialogsState {
    pub modal: DialogModal,
    pub active_input: Option<DialogInputField>,
    pub open_select: Option<SelectDropdownId>,
    pub focus_index: usize,
    pub settings: SettingsDialogState,
    pub export: ExportDialogState,
    pub encoding: EncodingDialogState,
    pub pandoc: PandocDialogState,
    pub history: HistoryDialogState,
    pub quick_open: QuickOpenState,
    pub update: UpdateDialogState,
    pub about: AboutDialogState,
    pub lightbox: Option<LightboxState>,
    pub draft_to_recover: Option<DocumentDraft>,
    pub available_update: Option<ReleaseInfo>,
    pub dismissed_update_tag: Option<String>,
    pub auto_update_queued: Cell<bool>,
    pub toast: Option<ToastMessage>,
    pub next_toast_id: u64,
    pub toast_timer_queued: Cell<bool>,
}

impl DialogsState {
    pub fn is_modal_open(&self) -> bool {
        self.modal != DialogModal::None || self.draft_to_recover.is_some()
    }

    pub fn is_recording_shortcut(&self) -> bool {
        self.modal == DialogModal::Settings && self.settings.recording_shortcut.is_some()
    }

    pub fn is_modal_busy(&self) -> bool {
        match self.modal {
            DialogModal::Export => self.export.busy,
            DialogModal::Encoding => self.encoding.busy,
            DialogModal::Pandoc => self.pandoc.busy,
            DialogModal::History => self.history.busy,
            _ => false,
        }
    }

    /// Handles `Escape` cleanly for dialogs:
    /// 1. DraftRecovery is never Escape-dismissed (requires explicit Recover or Discard).
    /// 2. Cancels active shortcut recording without closing Preferences.
    /// 3. Closes an open dropdown select before closing the dialog.
    /// 4. Closes the active modal unless it is busy.
    pub fn handle_escape(&mut self) -> bool {
        if !self.is_modal_open() {
            return false;
        }
        if self.draft_to_recover.is_some() {
            return true;
        }
        if self.is_recording_shortcut() {
            self.settings.recording_shortcut = None;
            self.settings.shortcut_error = None;
            return true;
        }
        if self.open_select.is_some() {
            self.open_select = None;
            return true;
        }
        if !self.is_modal_busy() {
            self.close_all();
        }
        true
    }

    pub fn close_all(&mut self) {
        self.modal = DialogModal::None;
        self.active_input = None;
        self.open_select = None;
        self.focus_index = 0;
        self.settings.recording_shortcut = None;
        self.settings.shortcut_error = None;
        self.lightbox = None;
    }

    pub fn open_settings(&mut self) {
        self.open_select = None;
        self.active_input = None;
        self.focus_index = 0;
        self.settings.recording_shortcut = None;
        self.settings.shortcut_error = None;
        self.settings.themes_queued.set(false);
        self.modal = DialogModal::Settings;
    }

    pub fn open_quick_open(&mut self) {
        self.open_select = None;
        self.focus_index = 0;
        self.quick_open.query.clear();
        self.quick_open.active_index = 0;
        self.active_input = Some(DialogInputField::QuickOpenSearch);
        self.modal = DialogModal::QuickOpen;
    }

    pub fn open_export(&mut self) {
        self.open_select = None;
        self.active_input = None;
        self.focus_index = 0;
        self.export.draft = None;
        self.export.busy = false;
        self.modal = DialogModal::Export;
    }

    pub fn open_encoding(&mut self, current_encoding: &str) {
        self.open_select = None;
        self.active_input = None;
        self.focus_index = 0;
        self.encoding.selected = encoding_option(current_encoding)
            .map(|opt| opt.value.to_string())
            .unwrap_or_else(|| "auto".to_string());
        self.encoding.busy = false;
        self.encoding.error = None;
        self.modal = DialogModal::Encoding;
    }

    pub fn open_pandoc(&mut self) {
        self.open_select = None;
        self.active_input = None;
        self.focus_index = 0;
        self.pandoc.format = PandocFormat::Docx;
        self.pandoc.detected = None;
        self.pandoc.detect_error = None;
        self.pandoc.detecting = true;
        self.pandoc.busy = false;
        self.pandoc.probe_queued.set(false);
        self.modal = DialogModal::Pandoc;
    }

    pub fn open_history(&mut self) {
        self.open_select = None;
        self.active_input = None;
        self.focus_index = 0;
        self.history.entries.clear();
        self.history.selected_id = None;
        self.history.snapshot = None;
        self.history.loading = true;
        self.history.busy = false;
        self.history.error = None;
        self.history.confirm_clear = false;
        self.history.load_queued.set(false);
        self.modal = DialogModal::History;
    }

    pub fn open_update(&mut self) {
        self.open_select = None;
        self.active_input = None;
        self.focus_index = 0;
        self.update.result = None;
        self.update.checking = true;
        self.update.check_queued.set(false);
        self.modal = DialogModal::Update;
    }

    pub fn open_about(&mut self) {
        self.open_select = None;
        self.active_input = None;
        self.focus_index = 0;
        self.about.notices_open = false;
        self.modal = DialogModal::About;
    }

    pub fn open_lightbox(&mut self, path: PathBuf, alt: String) {
        self.open_select = None;
        self.active_input = None;
        self.focus_index = 0;
        self.lightbox = Some(LightboxState {
            path,
            alt,
            zoom: 1.0,
        });
        self.modal = DialogModal::Lightbox;
    }

    pub fn set_draft_to_recover(&mut self, draft: Option<DocumentDraft>) {
        self.draft_to_recover = draft;
    }

    pub fn set_available_update(&mut self, release: Option<ReleaseInfo>) {
        if let Some(ref rel) = release {
            if self.dismissed_update_tag.as_deref() == Some(rel.tag.as_str()) {
                return;
            }
        }
        self.available_update = release;
    }

    pub fn show_toast(&mut self, msg: String, tone: ToastTone) {
        let _ = self.show_toast_with_id(msg, tone);
    }

    pub fn show_toast_with_id(&mut self, msg: String, tone: ToastTone) -> u64 {
        self.next_toast_id = self.next_toast_id.wrapping_add(1).max(1);
        let id = self.next_toast_id;
        self.toast = Some(ToastMessage {
            id,
            message: msg,
            tone,
        });
        self.toast_timer_queued.set(false);
        id
    }

    pub fn dismiss_toast(&mut self) {
        self.toast = None;
    }

    pub fn dismiss_toast_if(&mut self, id: u64) -> bool {
        if self.toast.as_ref().is_some_and(|t| t.id == id) {
            self.toast = None;
            true
        } else {
            false
        }
    }
}
