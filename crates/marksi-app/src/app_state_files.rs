use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use gpui::Window;
use marksi_core::custom_themes::{list_custom_themes, themes_folder_path};
use marksi_core::document::LineEnding;
use marksi_core::history::{clear_draft, list_snapshots, save_draft, DocumentDraft};
use marksi_core::security::validate_local_asset_path;
use marksi_core::settings::{
    AppSettings, PinnedEntry, RecentFile, SessionRecord, ThemeMode, MAX_PINNED, MAX_RECENT,
};
use marksi_core::workspace::{
    duplicate_workspace_file, move_workspace_file, rename_workspace_file, search_workspace,
    trash_workspace_file, FileOperationResult,
};

use crate::app_state::StudioApp;
use crate::app_state_ops::path_key;
use crate::tab_state::{DocTab, ViewMode};
use crate::theme::StudioPalette;

fn now_epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

impl StudioApp {
    pub fn is_pinned(&self, path: &str) -> bool {
        let key = path_key(path);
        self.settings
            .pinned
            .iter()
            .any(|p| path_key(&p.path) == key)
    }

    pub fn toggle_pin(&mut self, path: PathBuf, name: String, is_dir: bool) {
        let path_str = path.to_string_lossy().into_owned();
        let key = path_key(&path_str);
        if self
            .settings
            .pinned
            .iter()
            .any(|p| path_key(&p.path) == key)
        {
            self.settings.pinned.retain(|p| path_key(&p.path) != key);
        } else {
            self.settings.pinned.insert(
                0,
                PinnedEntry {
                    path: path_str,
                    name,
                    is_dir,
                },
            );
            self.settings.pinned.truncate(MAX_PINNED);
        }
        self.save_settings();
    }

    pub fn remove_pin(&mut self, path: &str) {
        let key = path_key(path);
        self.settings.pinned.retain(|p| path_key(&p.path) != key);
        self.save_settings();
    }

    pub fn add_recent(&mut self, path: &str) {
        let key = path_key(path);
        let name = Path::new(path)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.to_string());
        self.settings.recent.retain(|r| path_key(&r.path) != key);
        self.settings.recent.insert(
            0,
            RecentFile {
                path: path.to_string(),
                name,
                last_opened: now_epoch_ms(),
            },
        );
        self.settings.recent.truncate(MAX_RECENT);
        self.save_settings();
    }

    pub fn remove_recent(&mut self, path: &str) {
        let key = path_key(path);
        self.settings.recent.retain(|r| path_key(&r.path) != key);
        self.save_settings();
    }

    pub fn clear_recent(&mut self) {
        self.settings.recent.clear();
        self.save_settings();
    }

    pub fn relative_folder_of(&self, file_path: &Path) -> String {
        let Some(root) = self.workspace_root.as_deref() else {
            return String::new();
        };
        file_path
            .parent()
            .and_then(|parent| parent.strip_prefix(root).ok())
            .map(|rel| rel.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default()
    }

    pub fn rename_file_in_workspace(
        &mut self,
        path: &Path,
        new_name: &str,
    ) -> Result<FileOperationResult, String> {
        let root = self
            .workspace_root
            .clone()
            .ok_or_else(|| "Open a folder first.".to_string())?;
        let res = rename_workspace_file(&root, path, new_name)?;
        self.apply_file_operation(path, Some(Path::new(&res.path)));
        self.refresh_workspace_indexes();
        Ok(res)
    }

    pub fn duplicate_file_in_workspace(
        &mut self,
        path: &Path,
    ) -> Result<FileOperationResult, String> {
        let root = self
            .workspace_root
            .clone()
            .ok_or_else(|| "Open a folder first.".to_string())?;
        let res = duplicate_workspace_file(&root, path)?;
        self.refresh_workspace_indexes();
        Ok(res)
    }

    pub fn move_file_in_workspace(
        &mut self,
        path: &Path,
        target_folder: &str,
    ) -> Result<FileOperationResult, String> {
        let root = self
            .workspace_root
            .clone()
            .ok_or_else(|| "Open a folder first.".to_string())?;
        let res = move_workspace_file(&root, path, target_folder)?;
        self.apply_file_operation(path, Some(Path::new(&res.path)));
        self.refresh_workspace_indexes();
        Ok(res)
    }

    pub fn delete_file_in_workspace(&mut self, path: &Path) -> Result<(), String> {
        let root = self
            .workspace_root
            .clone()
            .ok_or_else(|| "Open a folder first.".to_string())?;
        trash_workspace_file(&root, path)?;
        self.apply_file_operation(path, None);
        self.refresh_workspace_indexes();
        Ok(())
    }

    pub fn apply_file_operation(&mut self, old_path: &Path, new_path: Option<&Path>) {
        let old_key = path_key(&old_path.to_string_lossy());
        let active = self
            .doc()
            .path
            .as_ref()
            .is_some_and(|p| path_key(&p.to_string_lossy()) == old_key);
        if let Some(new_p) = new_path {
            let new_str = new_p.to_string_lossy().into_owned();
            let new_name = new_p
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            for item in &mut self.settings.recent {
                if path_key(&item.path) == old_key {
                    item.path = new_str.clone();
                    item.name = new_name.clone();
                }
            }
            for item in &mut self.settings.pinned {
                if path_key(&item.path) == old_key {
                    item.path = new_str.clone();
                    item.name = new_name.clone();
                }
            }
            if active {
                self.doc_registry.release(&old_path.to_string_lossy());
                let _ = self.doc_registry.try_acquire(&new_p.to_string_lossy());
                let doc = self.doc_mut();
                doc.path = Some(new_p.to_path_buf());
                doc.title = new_name;
            }
        } else {
            self.settings
                .recent
                .retain(|r| path_key(&r.path) != old_key);
            self.settings
                .pinned
                .retain(|p| path_key(&p.path) != old_key);
            if active {
                self.new_document();
            }
        }
        self.save_settings();
    }

    pub fn run_workspace_search(&mut self) {
        let Some(root) = self.workspace_root.as_deref() else {
            self.workspace_search_hits.clear();
            return;
        };
        let query = self.sidebar_search_query.trim();
        if query.is_empty() {
            self.workspace_search_hits.clear();
            return;
        }
        self.workspace_search_hits =
            search_workspace(root, query, self.sidebar_search_case, None).unwrap_or_default();
    }

    pub fn recover_draft(&mut self, draft: DocumentDraft) {
        let id = self.next_doc_id;
        self.next_doc_id += 1;
        let mut doc = DocTab::untitled(id, draft.name.clone(), &draft.content);
        doc.path = draft.path.map(PathBuf::from);
        doc.encoding = draft.encoding;
        doc.line_ending = if draft.line_ending.eq_ignore_ascii_case("CRLF") {
            LineEnding::Crlf
        } else {
            LineEnding::Lf
        };
        doc.has_bom = draft.has_bom;
        doc.modified_ms = draft.modified_ms;
        if draft.content != draft.saved_content {
            doc.mark_dirty();
        } else {
            doc.mark_saved();
        }
        self.tabs[0] = doc;
        self.view_mode = ViewMode::LivePreview;
        self.editor_ui.reset_for_document(id);
        self.dialogs.set_draft_to_recover(None);
    }

    pub fn discard_draft(&mut self) {
        clear_draft(&self.data_dir.join("drafts"), &self.window_id);
        self.dialogs.set_draft_to_recover(None);
    }

    pub fn open_history_modal(&mut self) {
        self.history_entries = self
            .doc()
            .path
            .as_deref()
            .and_then(|p| list_snapshots(&self.data_dir.join("history"), &p.to_string_lossy()).ok())
            .unwrap_or_default();
        self.dialogs.open_history();
    }

    pub fn handle_backspace(&mut self) {
        if self.settings.read_only_mode {
            return;
        }
        let doc = self.doc_mut();
        let sel = doc.buffer.main_selection();
        if !sel.is_empty() {
            doc.buffer.replace_byte_range(sel.range(), "");
        } else if sel.head > 0 {
            let text = doc.buffer.text();
            let prev = text[..sel.head]
                .char_indices()
                .next_back()
                .map(|(i, _)| i)
                .unwrap_or(0);
            doc.buffer.replace_byte_range(prev..sel.head, "");
        }
        doc.sync_anchor_to_cursor();
    }

    pub fn handle_delete(&mut self) {
        if self.settings.read_only_mode {
            return;
        }
        let doc = self.doc_mut();
        let sel = doc.buffer.main_selection();
        let text = doc.buffer.text();
        if !sel.is_empty() {
            doc.buffer.replace_byte_range(sel.range(), "");
        } else if sel.head < text.len() {
            let next = text[sel.head..]
                .char_indices()
                .nth(1)
                .map(|(i, _)| sel.head + i)
                .unwrap_or(text.len());
            doc.buffer.replace_byte_range(sel.head..next, "");
        }
        doc.sync_anchor_to_cursor();
    }

    pub fn resolve_safe_local_image(&self, raw: &str) -> Option<PathBuf> {
        let doc_dir = self.doc().path.as_deref().and_then(Path::parent);
        let img_root = if self.settings.image_root_path.trim().is_empty() {
            None
        } else {
            Some(PathBuf::from(self.settings.image_root_path.trim()))
        };
        validate_local_asset_path(
            raw,
            doc_dir,
            self.workspace_root.as_deref(),
            img_root.as_deref(),
        )
        .ok()
    }

    pub fn clear_remote_image_cache(&mut self) -> Result<usize, String> {
        let cache_dir = self.data_dir.join("remote-image-cache");
        let mut removed = 0usize;
        if cache_dir.is_dir() {
            for entry in fs::read_dir(&cache_dir)
                .map_err(|e| format!("Cannot read image cache: {e}"))?
                .flatten()
            {
                if entry.path().is_file() && fs::remove_file(entry.path()).is_ok() {
                    removed += 1;
                }
            }
        }
        self.render_cache.clear();
        self.remote_image_requests.clear();
        self.remote_image_failures.clear();
        Ok(removed)
    }

    pub fn toggle_theme(&mut self, window: &Window) {
        self.settings.theme = StudioPalette::next_theme(self.settings.theme, window.appearance());
        self.save_settings();
    }

    pub fn set_theme(&mut self, theme: ThemeMode) {
        self.settings.theme = theme;
        self.save_settings();
    }

    pub fn reload_custom_themes(&mut self) -> Result<(), String> {
        let dir = themes_folder_path(&self.data_dir);
        self.custom_themes = list_custom_themes(&dir);
        if !self.settings.custom_theme.is_empty()
            && !self
                .custom_themes
                .iter()
                .any(|t| t.name == self.settings.custom_theme)
        {
            self.settings.custom_theme.clear();
            self.save_settings();
        }
        Ok(())
    }

    pub fn open_custom_themes_folder(&self) -> Result<(), String> {
        let dir = themes_folder_path(&self.data_dir);
        fs::create_dir_all(&dir).map_err(|e| format!("Cannot create themes folder: {e}"))?;
        open::that_detached(&dir).map_err(|e| format!("Cannot open themes folder: {e}"))
    }

    pub fn reset_settings(&mut self) {
        let recent = self.settings.recent.clone();
        let pinned = self.settings.pinned.clone();
        let last_session = self.settings.last_session.clone();
        let window_bounds = self.settings.window_bounds.clone();
        self.settings = AppSettings {
            recent,
            pinned,
            last_session,
            window_bounds,
            ..AppSettings::default()
        };
        self.trusted_tools = self.settings.to_trusted_tools_config();
        self.sidebar_width = self.settings.sidebar_width as f32;
        self.save_settings();
    }

    pub fn save_settings(&self) {
        let path = self.data_dir.join("settings.json");
        let result = {
            let baseline = self.settings_baseline.borrow();
            AppSettings::save_merged_to(&path, &baseline, &self.settings)
        };
        if result.is_ok() {
            *self.settings_baseline.borrow_mut() = self.settings.clone();
        }
        let tools = self.settings.to_trusted_tools_config();
        let _ = tools.save();
    }

    pub fn save_session(&mut self) {
        if !self.is_main_window {
            return;
        }
        if !self.settings.restore_session {
            self.settings.last_session = None;
            self.save_settings();
            return;
        }
        let doc_path = self
            .doc()
            .path
            .as_ref()
            .map(|p| p.to_string_lossy().into_owned());
        let ws_path = self
            .workspace_root
            .as_ref()
            .map(|p| p.to_string_lossy().into_owned());
        self.settings.last_session = if doc_path.is_none() && ws_path.is_none() {
            None
        } else {
            Some(SessionRecord {
                document_path: doc_path,
                workspace_path: ws_path,
                view_mode: self.view_mode.to_core(),
            })
        };
        self.save_settings();
    }

    pub fn restore_saved_session(&mut self) {
        let Some(session) = self.settings.last_session.clone() else {
            return;
        };
        if let Some(ws) = session.workspace_path {
            let p = PathBuf::from(ws);
            if p.is_dir() {
                let _ = self.open_workspace(&p);
            }
        }
        if let Some(doc_path) = session.document_path {
            let p = PathBuf::from(doc_path);
            if p.is_file() {
                let _ = self.open_file_path(&p);
            }
        }
        self.view_mode = ViewMode::from_core(session.view_mode);
    }

    pub fn persist_draft_snapshot(&self) {
        let doc = self.doc();
        let drafts_dir = self.data_dir.join("drafts");
        if !doc.is_dirty() {
            clear_draft(&drafts_dir, &self.window_id);
            return;
        }
        let draft = DocumentDraft {
            window_id: self.window_id.clone(),
            path: doc.path.as_ref().map(|p| p.to_string_lossy().into_owned()),
            name: doc.title.clone(),
            content: doc.text(),
            saved_content: String::new(),
            encoding: doc.encoding.clone(),
            line_ending: doc.line_ending.as_str().to_string(),
            has_bom: doc.has_bom,
            modified_ms: doc.modified_ms,
            updated_at: now_epoch_ms(),
        };
        let _ = save_draft(&drafts_dir, &draft);
    }
}
