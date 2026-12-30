use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{Context, FocusHandle, RenderImage, Window};
use marksi_core::custom_themes::{
    find_custom_theme, list_custom_themes, themes_folder_path, CustomThemePalette,
};
use marksi_core::document::{read_document, write_document, LineEnding, Selection};
use marksi_core::history::{
    clear_draft, load_draft, record_snapshot, ActiveDocumentRegistry, HistoryEntry,
};
use marksi_core::i18n::{tr, tr_fmt, Language};
use marksi_core::security::TrustedToolsConfig;
use marksi_core::settings::AppSettings;
use marksi_core::single_instance::app_data_dir;
use marksi_core::smart_typing::{detect_completion_trigger, CompletionTrigger};
use marksi_core::workspace::{
    list_directory, list_workspace_files, start_workspace_watcher, FileEntry, SearchMatch,
    WorkspaceFile, WorkspaceWatcher,
};

use crate::dialogs::DialogsState;
use crate::editor::EditorUiState;
use crate::tab_state::{
    DocTab, FileOpModal, FileOpTarget, MenuSection, SearchScope, SidebarTab, ToastTone, ViewMode,
};
use crate::theme::{StudioPalette, SIDEBAR_WIDTH_MAX, SIDEBAR_WIDTH_MIN};

pub struct StudioApp {
    pub focus_handle: FocusHandle,
    pub editor_focus: FocusHandle,
    pub data_dir: PathBuf,
    pub window_id: String,
    pub is_main_window: bool,
    pub settings: AppSettings,
    pub settings_baseline: RefCell<AppSettings>,
    pub trusted_tools: TrustedToolsConfig,
    pub custom_themes: Vec<CustomThemePalette>,
    pub view_mode: ViewMode,
    pub sidebar_open: bool,
    pub sidebar_width: f32,
    pub dragging_sidebar: bool,
    pub sidebar_tab: SidebarTab,
    pub search_scope: SearchScope,
    pub sidebar_search_query: String,
    pub sidebar_search_case: bool,
    pub sidebar_search_focused: bool,
    pub workspace_root: Option<PathBuf>,
    pub workspace_entries: Vec<FileEntry>,
    pub workspace_files: Vec<WorkspaceFile>,
    pub expanded_dirs: HashMap<PathBuf, Vec<FileEntry>>,
    pub workspace_search_hits: Vec<SearchMatch>,
    pub file_actions_menu: Option<FileOpTarget>,
    pub file_op_modal: Option<FileOpModal>,
    pub watcher: Option<WorkspaceWatcher>,
    pub tabs: Vec<DocTab>,
    pub active_tab_idx: usize,
    pub next_doc_id: u64,
    pub menu_open: bool,
    pub active_menu: Option<MenuSection>,
    pub menu_dropdown_left: f32,
    pub fullscreen: bool,
    pub always_on_top: bool,
    pub dialogs: DialogsState,
    pub editor_ui: EditorUiState,
    pub completion_selected: usize,
    pub history_entries: Vec<HistoryEntry>,
    pub doc_registry: &'static ActiveDocumentRegistry,
    pub remote_image_requests: HashSet<String>,
    pub remote_image_failures: HashSet<String>,
    pub render_cache: HashMap<String, Arc<RenderImage>>,
    pub last_editor_bounds: Option<gpui::Bounds<gpui::Pixels>>,
    pub last_window_title: String,
}

impl Drop for StudioApp {
    fn drop(&mut self) {
        if let Some(tab) = self.tabs.get(self.active_tab_idx) {
            if let Some(path) = &tab.path {
                self.doc_registry.release(&path.to_string_lossy());
            }
        }
    }
}

impl StudioApp {
    pub fn new(initial_target: Option<PathBuf>, cx: &mut Context<Self>) -> Self {
        Self::new_with_identity(initial_target, true, "main".to_string(), cx)
    }

    pub fn new_secondary(window_id: String, cx: &mut Context<Self>) -> Self {
        Self::new_with_identity(None, false, window_id, cx)
    }

    pub fn new_with_identity(
        initial_target: Option<PathBuf>,
        is_main_window: bool,
        window_id: String,
        cx: &mut Context<Self>,
    ) -> Self {
        let data_dir =
            app_data_dir("marksi").unwrap_or_else(|| std::env::temp_dir().join("marksi-studio"));
        let mut settings = AppSettings::load_from(&data_dir.join("settings.json"));
        let trusted_tools = TrustedToolsConfig::load();
        settings.sync_from_trusted_tools(&trusted_tools);
        let custom_themes = list_custom_themes(&themes_folder_path(&data_dir));
        let untitled_title = settings.language.untitled_filename().to_string();
        let sidebar_open = settings.sidebar_open;
        let sidebar_width =
            (settings.sidebar_width as f32).clamp(SIDEBAR_WIDTH_MIN, SIDEBAR_WIDTH_MAX);

        let mut dialogs = DialogsState::default();
        if let Some(draft) = load_draft(&data_dir.join("drafts"), &window_id) {
            if draft.content != draft.saved_content {
                dialogs.set_draft_to_recover(Some(draft));
            }
        }

        let mut app = Self {
            focus_handle: cx.focus_handle(),
            editor_focus: cx.focus_handle(),
            data_dir,
            window_id,
            is_main_window,
            settings_baseline: RefCell::new(settings.clone()),
            settings,
            trusted_tools,
            custom_themes,
            view_mode: ViewMode::LivePreview,
            sidebar_open,
            sidebar_width,
            dragging_sidebar: false,
            sidebar_tab: SidebarTab::Files,
            search_scope: SearchScope::Document,
            sidebar_search_query: String::new(),
            sidebar_search_case: false,
            sidebar_search_focused: false,
            workspace_root: None,
            workspace_entries: Vec::new(),
            workspace_files: Vec::new(),
            expanded_dirs: HashMap::new(),
            workspace_search_hits: Vec::new(),
            file_actions_menu: None,
            file_op_modal: None,
            watcher: None,
            tabs: vec![DocTab::untitled(1, untitled_title, "")],
            active_tab_idx: 0,
            next_doc_id: 2,
            menu_open: false,
            active_menu: None,
            menu_dropdown_left: 8.0,
            fullscreen: false,
            always_on_top: false,
            dialogs,
            editor_ui: EditorUiState::default(),
            completion_selected: 0,
            history_entries: Vec::new(),
            doc_registry: ActiveDocumentRegistry::global(),
            remote_image_requests: HashSet::new(),
            remote_image_failures: HashSet::new(),
            render_cache: HashMap::new(),
            last_editor_bounds: None,
            last_window_title: String::new(),
        };

        if let Some(target) = initial_target {
            if target.is_dir() {
                let _ = app.open_workspace(&target);
            } else if target.is_file() {
                let _ = app.open_file_path(&target);
            }
        } else if is_main_window
            && app.settings.restore_session
            && app.dialogs.draft_to_recover.is_none()
        {
            app.restore_saved_session();
        }
        app
    }

    pub fn language(&self) -> Language {
        self.settings.language
    }

    pub fn t(&self, key: &str) -> String {
        tr(self.language(), key)
    }

    pub fn t_args(&self, key: &str, args: &[(&str, String)]) -> String {
        let pairs: Vec<(&str, &str)> = args.iter().map(|(k, v)| (*k, v.as_str())).collect();
        tr_fmt(self.language(), key, &pairs)
    }

    pub fn show_toast(&mut self, msg: impl Into<String>, tone: ToastTone, cx: &mut Context<Self>) {
        self.dialogs.show_toast(msg.into(), tone);
        cx.notify();
    }

    pub fn palette(&self, window: &Window) -> StudioPalette {
        let resolved = StudioPalette::resolve_mode(self.settings.theme, window.appearance());
        let custom = if self.settings.custom_theme.is_empty() {
            None
        } else {
            find_custom_theme(&self.custom_themes, &self.settings.custom_theme)
        };
        StudioPalette::from_resolved(resolved, custom)
    }

    pub fn doc(&self) -> &DocTab {
        &self.tabs[0]
    }

    pub fn doc_mut(&mut self) -> &mut DocTab {
        &mut self.tabs[0]
    }

    pub fn active_tab(&self) -> &DocTab {
        &self.tabs[0]
    }

    pub fn active_tab_mut(&mut self) -> &mut DocTab {
        &mut self.tabs[0]
    }

    pub fn is_large_file(&self) -> bool {
        self.doc()
            .is_large_file(self.settings.large_file_optimizations)
    }

    pub fn window_title_text(&self) -> String {
        let doc = self.doc();
        let dirty = if doc.is_dirty() { " *" } else { "" };
        format!("{}{} — MarkSI", doc.title, dirty)
    }

    pub fn new_document(&mut self) {
        if let Some(old_path) = self.doc().path.clone() {
            self.doc_registry.release(&old_path.to_string_lossy());
        }
        let id = self.next_doc_id;
        self.next_doc_id += 1;
        let title = self.settings.language.untitled_filename().to_string();
        self.tabs[0] = DocTab::untitled(id, title, "");
        self.active_tab_idx = 0;
        self.view_mode = ViewMode::LivePreview;
        self.menu_open = false;
        self.active_menu = None;
        self.editor_ui.reset_for_document(id);
        clear_draft(&self.data_dir.join("drafts"), &self.window_id);
        self.save_session();
    }

    pub fn set_imported_document(&mut self, name: String, content: String) {
        if let Some(old_path) = self.doc().path.clone() {
            self.doc_registry.release(&old_path.to_string_lossy());
        }
        let id = self.next_doc_id;
        self.next_doc_id += 1;
        let mut doc = DocTab::untitled(id, name, &content);
        doc.mark_dirty();
        self.tabs[0] = doc;
        self.view_mode = ViewMode::LivePreview;
        self.menu_open = false;
        self.active_menu = None;
        self.editor_ui.reset_for_document(id);
        self.save_session();
    }

    pub fn set_view_mode(&mut self, mode: ViewMode) {
        self.doc_mut().sync_anchor_to_cursor();
        self.view_mode = mode;
        crate::editor::scroll::scroll_to_anchor(self);
        self.save_session();
    }

    pub fn open_workspace(&mut self, root: &Path) -> Result<(), String> {
        let canon = dunce::canonicalize(root)
            .map_err(|e| format!("Cannot open workspace {}: {e}", root.display()))?;
        self.workspace_root = Some(canon.clone());
        self.expanded_dirs.clear();
        self.file_actions_menu = None;
        self.watcher = start_workspace_watcher(&canon).ok();
        self.sidebar_tab = SidebarTab::Files;
        self.sidebar_open = true;
        self.settings.sidebar_open = true;
        self.refresh_workspace_indexes();
        self.save_session();
        Ok(())
    }

    pub fn close_workspace(&mut self) {
        self.workspace_root = None;
        self.workspace_entries.clear();
        self.workspace_files.clear();
        self.expanded_dirs.clear();
        self.workspace_search_hits.clear();
        self.file_actions_menu = None;
        self.watcher = None;
        if self.search_scope == SearchScope::Workspace {
            self.search_scope = SearchScope::Document;
        }
        self.save_session();
    }

    pub fn refresh_workspace_indexes(&mut self) {
        let Some(root) = self.workspace_root.clone() else {
            return;
        };
        if let Ok(entries) = list_directory(&root) {
            self.workspace_entries = entries;
        }
        if let Ok(files) = list_workspace_files(&root, None) {
            self.workspace_files = files;
        }
        let open_dirs: Vec<PathBuf> = self.expanded_dirs.keys().cloned().collect();
        for dir in open_dirs {
            if let Ok(children) = list_directory(&dir) {
                self.expanded_dirs.insert(dir, children);
            } else {
                self.expanded_dirs.remove(&dir);
            }
        }
    }

    pub fn toggle_dir_expanded(&mut self, dir: &Path) -> Result<(), String> {
        if self.expanded_dirs.contains_key(dir) {
            self.expanded_dirs.remove(dir);
            return Ok(());
        }
        let entries = list_directory(dir)?;
        self.expanded_dirs.insert(dir.to_path_buf(), entries);
        Ok(())
    }

    /// Opens a forwarded/CLI/dropped target: directories become workspaces,
    /// everything else is read as a document.
    pub fn open_target(&mut self, path: &Path) -> Result<(), String> {
        if path.is_dir() {
            self.open_workspace(path)
        } else {
            self.open_file_path(path)
        }
    }

    pub fn open_file_path(&mut self, path: &Path) -> Result<(), String> {
        let canon = dunce::canonicalize(path)
            .map_err(|e| format!("Cannot open {}: {e}", path.display()))?;
        let payload = read_document(&canon)?;
        let canon_key = canon.to_string_lossy().into_owned();
        let current_key = self.doc().path.as_ref().map(|p| {
            dunce::canonicalize(p)
                .unwrap_or_else(|_| p.clone())
                .to_string_lossy()
                .into_owned()
        });
        if current_key.as_deref() != Some(canon_key.as_str()) {
            if !self.doc_registry.try_acquire(&canon_key) {
                return Err(self.t("This file is already open in another window."));
            }
            if let Some(old_key) = current_key {
                self.doc_registry.release(&old_key);
            }
        }
        let id = self.next_doc_id;
        self.next_doc_id += 1;
        let title = canon
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| self.settings.language.untitled_filename().to_string());
        let mut doc = DocTab::untitled(id, title, &payload.content);
        doc.path = Some(canon.clone());
        doc.encoding = payload.encoding;
        doc.line_ending = payload.line_ending;
        doc.has_bom = payload.has_bom;
        doc.had_errors = payload.had_errors;
        doc.modified_ms = payload.modified_ms;
        doc.mark_saved();
        self.tabs[0] = doc;
        self.menu_open = false;
        self.active_menu = None;
        self.editor_ui.reset_for_document(id);
        self.add_recent(&canon.to_string_lossy());
        clear_draft(&self.data_dir.join("drafts"), &self.window_id);
        self.save_session();
        Ok(())
    }

    pub fn open_file_at_line(&mut self, path: &Path, line: usize) -> Result<(), String> {
        self.open_file_path(path)?;
        crate::editor::scroll::jump_to_line_and_scroll(self, line);
        Ok(())
    }

    pub fn save_active_tab(&mut self, explicit_path: Option<PathBuf>) -> Result<String, String> {
        let target = explicit_path.or_else(|| self.doc().path.clone());
        let Some(path) = target else {
            return Err("Choose a destination path to save this document.".to_string());
        };
        let previous_key = self.doc().path.as_ref().map(|p| {
            dunce::canonicalize(p)
                .unwrap_or_else(|_| p.clone())
                .to_string_lossy()
                .into_owned()
        });
        let target_key = dunce::canonicalize(&path)
            .unwrap_or_else(|_| path.clone())
            .to_string_lossy()
            .into_owned();
        let changing_path = previous_key.as_deref() != Some(target_key.as_str());
        if changing_path && self.doc_registry.is_open(&target_key) {
            return Err(self.t("This file is already open in another window."));
        }
        let (content, enc, eol, bom) = {
            let doc = self.doc();
            (
                doc.text(),
                doc.encoding.clone(),
                doc.line_ending,
                doc.has_bom,
            )
        };
        let meta = write_document(&path, &content, &enc, eol, bom)?;
        if changing_path {
            if let Some(old_key) = previous_key {
                self.doc_registry.release(&old_key);
            }
            let _ = self.doc_registry.try_acquire(&target_key);
        }
        let title = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| self.settings.language.untitled_filename().to_string());
        if self.settings.local_history {
            let _ = record_snapshot(
                &self.data_dir.join("history"),
                &path.to_string_lossy(),
                &title,
                &content,
                &enc,
                eol.as_str(),
            );
        }
        {
            let doc = self.doc_mut();
            doc.path = Some(path.clone());
            doc.title = title.clone();
            doc.modified_ms = meta.modified_ms;
            doc.had_errors = false;
            doc.mark_saved();
        }
        self.add_recent(&path.to_string_lossy());
        clear_draft(&self.data_dir.join("drafts"), &self.window_id);
        self.refresh_workspace_indexes();
        self.save_session();
        Ok(title)
    }

    pub fn active_completion_trigger(&self) -> Option<CompletionTrigger> {
        let doc = self.doc();
        let sel = doc.buffer.main_selection();
        if !sel.is_empty() {
            return None;
        }
        detect_completion_trigger(&doc.buffer.text(), sel.head)
    }

    pub fn accept_completion(&mut self, range: std::ops::Range<usize>, insert: &str, back: usize) {
        let doc = self.doc_mut();
        doc.buffer.replace_byte_range(range.clone(), insert);
        let new_pos = (range.start + insert.len()).saturating_sub(back);
        doc.buffer.set_selection(Selection::caret(new_pos));
        doc.sync_anchor_to_cursor();
    }

    pub fn toggle_line_ending(&mut self) {
        let doc = self.doc_mut();
        doc.line_ending = match doc.line_ending {
            LineEnding::Lf => LineEnding::Crlf,
            LineEnding::Crlf => LineEnding::Lf,
        };
    }
}
