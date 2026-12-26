use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{Context, FocusHandle, RenderImage, Window};
use marksi_core::custom_themes::{list_custom_themes, themes_folder_path, CustomThemePalette};
use marksi_core::document::{read_document, write_document, Selection};
use marksi_core::gallery::{scan_workspace_gallery, GalleryItem};
use marksi_core::history::{record_snapshot, ActiveDocumentRegistry, HistoryEntry};
use marksi_core::i18n::{tr, Language};
use marksi_core::knowledge::KnowledgeIndex;
use marksi_core::paste::{html_to_markdown, transform_smart_paste};
use marksi_core::security::TrustedToolsConfig;
use marksi_core::settings::AppSettings;
use marksi_core::single_instance::app_data_dir;
use marksi_core::smart_typing::{
    apply_format_command, apply_typed_char, detect_completion_trigger, CompletionTrigger,
    FormatCommand,
};
use marksi_core::workspace::{
    list_directory, list_workspace_files, start_workspace_watcher, FileEntry, SearchMatch,
    WorkspaceFile, WorkspaceWatcher,
};

use crate::tab_state::{
    ActiveModal, DocTab, GalleryFilter, InlinePrompt, MenuSection, PaneId, SidebarTab, ViewMode,
};
use crate::theme::StudioPalette;

const DEFAULT_WELCOME_ZH: &str = "# 欢迎使用 MarkSI\n\n\
一个纯净、极速、原生 Rust + GPUI 打造的现代 Markdown 写作台。\n\n\
## 核心体验\n\n\
- **三视图无缝切换**：源码 / 实时预览 / 阅读模式，保持滚动锚点同步\n\
- **可视化表格编辑**：点击表格单元格直接编辑、增删行列、调整对齐\n\
- **斜杠命令 & 浮动工具栏**：行首输入 `/` 唤出插入菜单，选中文字弹出格式气泡\n\
- **双向链接与标签树**：支持 `[[笔记]]`、`#标签/子标签` 与反向链接面板\n\
- **全能图库管理**：未引用图片检测、批量移入系统回收站、重命名自动更新链接\n\n\
| 功能模块 | 状态 | 快捷键 |\n\
| :--- | :---: | ---: |\n\
| 命令面板 | 已就绪 | `Ctrl+Shift+P` |\n\
| 分屏对照 | 已就绪 | `Ctrl+\\` |\n\
| 图库管理 | 已就绪 | `Ctrl+Shift+G` |\n\n\
$$\\int_0^1 x^2 \\, dx = \\frac{1}{3}$$\n\n\
```mermaid\n\
flowchart LR\n\
    A[写作] --> B[实时预览]\n\
    B --> C[导出 PDF / HTML / PNG]\n\
```\n";

pub struct StudioApp {
    pub focus_handle: FocusHandle,
    pub editor_focus: FocusHandle,
    pub data_dir: PathBuf,
    pub settings: AppSettings,
    pub trusted_tools: TrustedToolsConfig,
    pub custom_themes: Vec<CustomThemePalette>,
    pub active_custom_theme: Option<String>,
    pub view_mode: ViewMode,
    pub split_enabled: bool,
    pub active_pane: PaneId,
    pub sidebar_open: bool,
    pub sidebar_width: f32,
    pub sidebar_tab: SidebarTab,
    pub flat_file_list: bool,
    pub file_filter: String,
    pub workspace_root: Option<PathBuf>,
    pub workspace_entries: Vec<FileEntry>,
    pub workspace_files: Vec<WorkspaceFile>,
    pub watcher: Option<WorkspaceWatcher>,
    pub knowledge: KnowledgeIndex,
    pub active_tag_filter: Option<String>,
    pub gallery_items: Vec<GalleryItem>,
    pub gallery_filter: GalleryFilter,
    pub workspace_search_query: String,
    pub workspace_search_case: bool,
    pub workspace_search_hits: Vec<SearchMatch>,
    pub tabs: Vec<DocTab>,
    pub active_tab_idx: usize,
    pub secondary_tab_idx: Option<usize>,
    pub next_tab_id: u64,
    pub active_menu: Option<MenuSection>,
    pub active_modal: ActiveModal,
    pub inline_prompt: InlinePrompt,
    pub completion_selected: usize,
    pub status_toast: Option<String>,
    pub history_entries: Vec<HistoryEntry>,
    pub doc_registry: ActiveDocumentRegistry,
    pub render_cache: HashMap<String, Arc<RenderImage>>,
    pub last_editor_bounds: Option<gpui::Bounds<gpui::Pixels>>,
}

impl StudioApp {
    pub fn new(initial_target: Option<PathBuf>, cx: &mut Context<Self>) -> Self {
        let data_dir =
            app_data_dir("marksi").unwrap_or_else(|| std::env::temp_dir().join("marksi-studio"));
        let settings = AppSettings::load_from(&data_dir.join("settings.json"));
        let trusted_tools = TrustedToolsConfig::load();
        let custom_themes = list_custom_themes(&themes_folder_path(&data_dir));
        let doc_registry = ActiveDocumentRegistry::default();

        let mut app = Self {
            focus_handle: cx.focus_handle(),
            editor_focus: cx.focus_handle(),
            data_dir,
            settings,
            trusted_tools,
            custom_themes,
            active_custom_theme: None,
            view_mode: ViewMode::LivePreview,
            split_enabled: false,
            active_pane: PaneId::Primary,
            sidebar_open: true,
            sidebar_width: 268.0,
            sidebar_tab: SidebarTab::Files,
            flat_file_list: false,
            file_filter: String::new(),
            workspace_root: None,
            workspace_entries: Vec::new(),
            workspace_files: Vec::new(),
            watcher: None,
            knowledge: KnowledgeIndex::default(),
            active_tag_filter: None,
            gallery_items: Vec::new(),
            gallery_filter: GalleryFilter::All,
            workspace_search_query: String::new(),
            workspace_search_case: false,
            workspace_search_hits: Vec::new(),
            tabs: vec![DocTab::untitled(1, "Welcome.md", DEFAULT_WELCOME_ZH)],
            active_tab_idx: 0,
            secondary_tab_idx: None,
            next_tab_id: 2,
            active_menu: None,
            active_modal: ActiveModal::None,
            inline_prompt: InlinePrompt::None,
            completion_selected: 0,
            status_toast: None,
            history_entries: Vec::new(),
            doc_registry,
            render_cache: HashMap::new(),
            last_editor_bounds: None,
        };

        if let Some(target) = initial_target {
            if target.is_dir() {
                let _ = app.open_workspace(&target);
            } else if target.is_file() {
                if let Some(parent) = target.parent() {
                    let _ = app.open_workspace(parent);
                }
                let _ = app.open_file_path(&target);
            }
        }
        app
    }

    pub fn language(&self) -> Language {
        self.settings.language
    }

    pub fn t(&self, key: &str) -> String {
        tr(self.language(), key)
    }

    pub fn palette(&self, window: &Window) -> StudioPalette {
        let resolved = StudioPalette::resolve_mode(self.settings.theme, window.appearance());
        let custom = self
            .active_custom_theme
            .as_deref()
            .and_then(|name| self.custom_themes.iter().find(|t| t.name == name));
        StudioPalette::from_resolved(resolved, custom)
    }

    pub fn active_tab(&self) -> &DocTab {
        let idx = self.focused_tab_index();
        &self.tabs[idx.min(self.tabs.len().saturating_sub(1))]
    }

    pub fn active_tab_mut(&mut self) -> &mut DocTab {
        let idx = self.focused_tab_index();
        let clamped = idx.min(self.tabs.len().saturating_sub(1));
        &mut self.tabs[clamped]
    }

    pub fn focused_tab_index(&self) -> usize {
        if self.split_enabled && self.active_pane == PaneId::Secondary {
            if let Some(sec) = self.secondary_tab_idx {
                if sec < self.tabs.len() {
                    return sec;
                }
            }
        }
        self.active_tab_idx.min(self.tabs.len().saturating_sub(1))
    }

    pub fn new_tab(&mut self) {
        let id = self.next_tab_id;
        self.next_tab_id += 1;
        let title = format!("Untitled-{id}.md");
        self.tabs.push(DocTab::untitled(id, title, ""));
        self.active_tab_idx = self.tabs.len() - 1;
        self.active_pane = PaneId::Primary;
    }

    pub fn close_tab(&mut self, index: usize) {
        if index >= self.tabs.len() {
            return;
        }
        if let Some(path) = self.tabs[index].path.clone() {
            self.doc_registry.release(&path.to_string_lossy());
        }
        if self.tabs.len() == 1 {
            let id = self.next_tab_id;
            self.next_tab_id += 1;
            self.tabs[0] = DocTab::untitled(id, "Untitled.md", "");
            self.active_tab_idx = 0;
            self.secondary_tab_idx = None;
            return;
        }
        self.tabs.remove(index);
        if self.active_tab_idx >= self.tabs.len() {
            self.active_tab_idx = self.tabs.len() - 1;
        }
        if let Some(sec) = self.secondary_tab_idx {
            if sec == index || sec >= self.tabs.len() {
                self.secondary_tab_idx = (self.tabs.len() > 1).then_some(0);
            }
        }
    }

    pub fn toggle_split_view(&mut self) {
        self.split_enabled = !self.split_enabled;
        if self.split_enabled {
            let sec = if self.tabs.len() > 1 {
                (self.active_tab_idx + 1) % self.tabs.len()
            } else {
                self.active_tab_idx
            };
            self.secondary_tab_idx = Some(sec);
        } else {
            self.active_pane = PaneId::Primary;
        }
    }

    pub fn set_view_mode(&mut self, mode: ViewMode) {
        self.active_tab_mut().sync_anchor_to_cursor();
        self.view_mode = mode;
    }

    pub fn open_workspace(&mut self, root: &Path) -> Result<(), String> {
        let canon = dunce::canonicalize(root)
            .map_err(|e| format!("Cannot open workspace {}: {e}", root.display()))?;
        self.workspace_root = Some(canon.clone());
        self.watcher = start_workspace_watcher(&canon).ok();
        self.refresh_workspace_indexes();
        Ok(())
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
        if let Ok(index) = KnowledgeIndex::build(&root) {
            self.knowledge = index;
        }
        if let Ok(items) = scan_workspace_gallery(&root) {
            self.gallery_items = items;
        }
    }

    pub fn open_file_path(&mut self, path: &Path) -> Result<(), String> {
        let canon = dunce::canonicalize(path)
            .map_err(|e| format!("Cannot open {}: {e}", path.display()))?;
        if let Some(existing) = self
            .tabs
            .iter()
            .position(|t| t.path.as_deref() == Some(canon.as_path()))
        {
            self.active_tab_idx = existing;
            return Ok(());
        }
        let payload = read_document(&canon)?;
        let _ = self.doc_registry.try_acquire(&canon.to_string_lossy());
        let id = self.next_tab_id;
        self.next_tab_id += 1;
        let title = canon
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Untitled.md".to_string());
        let mut tab = DocTab::untitled(id, title, &payload.content);
        tab.path = Some(canon);
        tab.encoding = payload.encoding;
        tab.line_ending = payload.line_ending;
        tab.has_bom = payload.has_bom;
        tab.mark_saved();
        self.tabs.push(tab);
        self.active_tab_idx = self.tabs.len() - 1;
        Ok(())
    }

    pub fn save_active_tab(&mut self, explicit_path: Option<PathBuf>) -> Result<(), String> {
        let target = explicit_path.or_else(|| self.active_tab().path.clone());
        let Some(path) = target else {
            return Err("Choose a destination path to save this document.".to_string());
        };
        let (content, enc, eol, bom) = {
            let tab = self.active_tab();
            (
                tab.text(),
                tab.encoding.clone(),
                tab.line_ending,
                tab.has_bom,
            )
        };
        write_document(&path, &content, &enc, eol, bom)?;
        let title = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Untitled.md".to_string());
        let _ = record_snapshot(
            &self.data_dir.join("history"),
            &path.to_string_lossy(),
            &title,
            &content,
            &enc,
            eol.as_str(),
        );
        {
            let tab = self.active_tab_mut();
            tab.path = Some(path.clone());
            tab.title = title;
            tab.mark_saved();
        }
        self.refresh_workspace_indexes();
        self.status_toast = Some(format!("{}: {}", self.t("Saved"), path.display()));
        Ok(())
    }

    pub fn format_active(&mut self, cmd: FormatCommand) {
        if self.settings.read_only_mode {
            return;
        }
        apply_format_command(&mut self.active_tab_mut().buffer, cmd);
        self.active_tab_mut().sync_anchor_to_cursor();
    }

    pub fn type_char(&mut self, ch: char, ime_composing: bool) {
        if self.settings.read_only_mode {
            return;
        }
        let auto_pair = self.settings.auto_pair;
        let smart_punc = self.settings.smart_punctuation;
        apply_typed_char(
            &mut self.active_tab_mut().buffer,
            ch,
            auto_pair,
            smart_punc,
            ime_composing,
        );
        self.active_tab_mut().sync_anchor_to_cursor();
        self.completion_selected = 0;
    }

    pub fn smart_paste_text(&mut self, plain: &str, html: Option<&str>) {
        if self.settings.read_only_mode {
            return;
        }
        let tab = self.active_tab_mut();
        let sel = tab.buffer.main_selection();
        let text = tab.buffer.text();
        let selected = if !sel.is_empty() && sel.range().end <= text.len() {
            &text[sel.range()]
        } else {
            ""
        };
        let planned = if let Some(h) = html {
            let converted = html_to_markdown(h);
            if converted.trim().is_empty() {
                transform_smart_paste(plain, selected)
            } else {
                converted
            }
        } else {
            transform_smart_paste(plain, selected)
        };
        tab.buffer.insert_at_all_cursors(&planned);
        tab.sync_anchor_to_cursor();
    }

    pub fn active_completion_trigger(&self) -> Option<CompletionTrigger> {
        let tab = self.active_tab();
        let sel = tab.buffer.main_selection();
        if !sel.is_empty() {
            return None;
        }
        detect_completion_trigger(&tab.buffer.text(), sel.head)
    }

    pub fn accept_completion(&mut self, range: std::ops::Range<usize>, insert: &str, back: usize) {
        let tab = self.active_tab_mut();
        tab.buffer.replace_byte_range(range.clone(), insert);
        let new_pos = (range.start + insert.len()).saturating_sub(back);
        tab.buffer.set_selection(Selection::caret(new_pos));
        tab.sync_anchor_to_cursor();
    }
}
