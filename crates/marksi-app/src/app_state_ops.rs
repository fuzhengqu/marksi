use std::fs;
use std::path::{Path, PathBuf};

use marksi_core::document::{
    read_document_with_encoding, write_document, write_export_bytes, LineEnding,
};
use marksi_core::gallery::{
    build_image_markdown, import_image_batch, rename_gallery_asset, trash_orphan_images,
    GalleryItem,
};
use marksi_core::history::list_snapshots;
use marksi_core::knowledge::BacklinkMention;
use marksi_core::security::validate_local_asset_path;
use marksi_core::settings::{ExportOptions, ResolvedTheme, ThemeMode};
use marksi_core::workspace::{
    create_workspace_file, create_workspace_folder, duplicate_workspace_file,
    rename_workspace_file, search_workspace, trash_workspace_file,
};
use marksi_render::export_html::{build_standalone_html, HtmlExportRequest};
use marksi_render::export_pdf::export_markdown_pdf;
use marksi_render::export_png::{export_markdown_png, PngExportOptions};
use marksi_render::math::render_math_rgba;
use marksi_render::mermaid::render_mermaid_rgba;

use crate::app_state::StudioApp;
use crate::tab_state::{ActiveModal, GalleryFilter, InlinePrompt, LightboxState};
use crate::theme::rgba_to_render_image;

impl StudioApp {
    pub fn reopen_active_with_encoding(&mut self, encoding: &str) -> Result<(), String> {
        let Some(path) = self.active_tab().path.clone() else {
            self.active_tab_mut().encoding = encoding.to_string();
            return Ok(());
        };
        let payload = read_document_with_encoding(&path, encoding)?;
        let tab = self.active_tab_mut();
        tab.buffer.set_text(&payload.content);
        tab.encoding = payload.encoding;
        tab.line_ending = payload.line_ending;
        tab.has_bom = payload.has_bom;
        tab.mark_saved();
        Ok(())
    }

    pub fn toggle_line_ending(&mut self) {
        let tab = self.active_tab_mut();
        tab.line_ending = match tab.line_ending {
            LineEnding::Lf => LineEnding::Crlf,
            LineEnding::Crlf => LineEnding::Lf,
        };
    }

    pub fn open_wikilink(&mut self, target: &str, heading: Option<&str>) -> Result<(), String> {
        if let Some(note) = self.knowledge.resolve_wikilink(target).cloned() {
            self.open_file_path(Path::new(&note.path))?;
            if let Some(h) = heading {
                let target_h = h.trim().to_lowercase();
                if let Some(item) = self
                    .active_tab()
                    .outline(self.settings.strict_mode)
                    .into_iter()
                    .find(|o| o.text.to_lowercase() == target_h)
                {
                    self.active_tab_mut().jump_to_line(item.line);
                }
            }
            return Ok(());
        }
        if let Some(root) = self.workspace_root.clone() {
            let file_name = if target.ends_with(".md") {
                target.to_string()
            } else {
                format!("{target}.md")
            };
            let initial = format!("# {}\n\n", target.trim_end_matches(".md"));
            let created = create_workspace_file(&root, "", &file_name, &initial)?;
            self.refresh_workspace_indexes();
            self.open_file_path(Path::new(&created.path))?;
            return Ok(());
        }
        Err(format!("Note '{target}' not found."))
    }

    pub fn backlinks_for_active(&self) -> (Vec<BacklinkMention>, Vec<BacklinkMention>) {
        let Some(path) = self.active_tab().path.as_ref() else {
            return (Vec::new(), Vec::new());
        };
        let p = path.to_string_lossy();
        let mut linked = Vec::new();
        let mut unlinked = Vec::new();
        for m in self.knowledge.backlinks_for(&p) {
            if m.linked {
                linked.push(m);
            } else {
                unlinked.push(m);
            }
        }
        (linked, unlinked)
    }

    pub fn link_unlinked_mention(&mut self, mention: &BacklinkMention) -> Result<(), String> {
        let target_stem = self
            .active_tab()
            .path
            .as_ref()
            .and_then(|p| p.file_stem())
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| self.active_tab().title.trim_end_matches(".md").to_string());
        let src_path = PathBuf::from(&mention.source_path);
        let original = fs::read_to_string(&src_path).map_err(|e| e.to_string())?;
        let mut lines: Vec<String> = original.lines().map(String::from).collect();
        if let Some(line) = lines.get_mut(mention.line.saturating_sub(1)) {
            if !line.contains(&format!("[[{target_stem}")) {
                *line = line.replacen(&target_stem, &format!("[[{target_stem}]]"), 1);
            }
        }
        let updated = lines.join("\n") + if original.ends_with('\n') { "\n" } else { "" };
        write_document(&src_path, &updated, "UTF-8", LineEnding::Lf, false)?;
        self.refresh_workspace_indexes();
        Ok(())
    }

    pub fn import_dropped_images(&mut self, paths: &[PathBuf]) -> Result<usize, String> {
        let Some(doc_path) = self.active_tab().path.clone() else {
            return Err("Save the document before dropping images into it.".to_string());
        };
        let assets = import_image_batch(&doc_path, paths, &self.settings.image_asset_folder)?;
        let snippet: String = assets
            .iter()
            .map(|a| build_image_markdown(&a.name, &a.relative_path))
            .collect::<Vec<_>>()
            .join("\n");
        if !snippet.is_empty() {
            self.active_tab_mut().buffer.insert_at_all_cursors(&snippet);
            self.refresh_workspace_indexes();
        }
        Ok(assets.len())
    }

    pub fn filtered_gallery_items(&self) -> Vec<GalleryItem> {
        let active_path = self
            .active_tab()
            .path
            .as_ref()
            .map(|p| p.to_string_lossy().to_lowercase());
        self.gallery_items
            .iter()
            .filter(|item| match self.gallery_filter {
                GalleryFilter::All => true,
                GalleryFilter::Orphan => item.is_orphan(),
                GalleryFilter::CurrentNote => active_path.as_deref().is_some_and(|ap| {
                    item.references
                        .iter()
                        .any(|r| r.note_path.to_lowercase() == ap)
                }),
            })
            .cloned()
            .collect()
    }

    pub fn rename_gallery_image(&mut self, target: &Path, new_name: &str) -> Result<usize, String> {
        let root = self
            .workspace_root
            .clone()
            .ok_or_else(|| "Open a workspace folder first.".to_string())?;
        let (_, updated) = rename_gallery_asset(&root, target, new_name)?;
        self.refresh_workspace_indexes();
        Ok(updated)
    }

    pub fn cleanup_orphan_gallery(&mut self) -> Result<usize, String> {
        let root = self
            .workspace_root
            .clone()
            .ok_or_else(|| "Open a workspace folder first.".to_string())?;
        let orphans: Vec<PathBuf> = self
            .gallery_items
            .iter()
            .filter(|i| i.is_orphan())
            .map(|i| PathBuf::from(&i.path))
            .collect();
        let count = trash_orphan_images(&root, &orphans)?;
        self.refresh_workspace_indexes();
        Ok(count)
    }

    pub fn run_workspace_search(&mut self) {
        let Some(root) = self.workspace_root.as_deref() else {
            self.workspace_search_hits.clear();
            return;
        };
        self.workspace_search_hits = search_workspace(
            root,
            &self.workspace_search_query,
            self.workspace_search_case,
            None,
        )
        .unwrap_or_default();
    }

    pub fn resolve_safe_local_image(&self, raw: &str) -> Option<PathBuf> {
        let doc_dir = self.active_tab().path.as_deref().and_then(Path::parent);
        let img_root = if self.settings.image_root_url.trim().is_empty() {
            None
        } else {
            Some(PathBuf::from(self.settings.image_root_url.trim()))
        };
        validate_local_asset_path(
            raw,
            doc_dir,
            self.workspace_root.as_deref(),
            img_root.as_deref(),
        )
        .ok()
    }

    pub fn cached_math_image(
        &mut self,
        formula: &str,
        display: bool,
        theme: ResolvedTheme,
    ) -> Result<std::sync::Arc<gpui::RenderImage>, String> {
        let key = format!("math:{theme:?}:{display}:{formula}");
        if let Some(hit) = self.render_cache.get(&key) {
            return Ok(hit.clone());
        }
        let bmp = render_math_rgba(formula, display, theme, 2.0)?;
        let img = rgba_to_render_image(bmp.width, bmp.height, &bmp.rgba)
            .ok_or_else(|| "Failed creating math RenderImage.".to_string())?;
        if self.render_cache.len() > 200 {
            self.render_cache.clear();
        }
        self.render_cache.insert(key, img.clone());
        Ok(img)
    }

    pub fn cached_mermaid_image(
        &mut self,
        diagram: &str,
        theme: ResolvedTheme,
    ) -> Result<std::sync::Arc<gpui::RenderImage>, String> {
        let key = format!("mmd:{theme:?}:{diagram}");
        if let Some(hit) = self.render_cache.get(&key) {
            return Ok(hit.clone());
        }
        let bmp = render_mermaid_rgba(diagram, theme, 1.5)?;
        let img = rgba_to_render_image(bmp.width, bmp.height, &bmp.rgba)
            .ok_or_else(|| "Failed creating Mermaid RenderImage.".to_string())?;
        if self.render_cache.len() > 200 {
            self.render_cache.clear();
        }
        self.render_cache.insert(key, img.clone());
        Ok(img)
    }

    pub fn export_active(&self, format: &str, dest: &Path) -> Result<String, String> {
        let tab = self.active_tab();
        let content = tab.text();
        let title = tab.title.trim_end_matches(".md");
        match format {
            "html" => {
                let html = build_standalone_html(&HtmlExportRequest {
                    title,
                    content: &content,
                    language: self.language(),
                    strict_mode: self.settings.strict_mode,
                    raw_html: self.settings.render_raw_html,
                    export_options: &self.settings.export_options,
                });
                write_export_bytes(dest, html.as_bytes())?;
                Ok(format!("Exported HTML to {}", dest.display()))
            }
            "pdf" => {
                let bytes = export_markdown_pdf(title, &content, &self.settings.export_options)?;
                write_export_bytes(dest, &bytes)?;
                Ok(format!("Exported PDF to {}", dest.display()))
            }
            "png" => {
                let png = export_markdown_png(title, &content, &PngExportOptions::default())?;
                write_export_bytes(dest, &png.bytes)?;
                Ok(format!("Exported PNG ({}x{})", png.width, png.height))
            }
            other => {
                let _ = ExportOptions::default();
                marksi_render::pandoc::pandoc_export(
                    &self.trusted_tools,
                    &content,
                    tab.path.as_deref(),
                    dest,
                    other,
                )?;
                Ok(format!("Exported {other} via Pandoc to {}", dest.display()))
            }
        }
    }

    pub fn create_note_in_workspace(&mut self, name: &str) -> Result<(), String> {
        let root = self
            .workspace_root
            .clone()
            .ok_or_else(|| "Open a folder first.".to_string())?;
        let fname = if name.contains('.') {
            name.to_string()
        } else {
            format!("{name}.md")
        };
        let created = create_workspace_file(&root, "", &fname, "")?;
        self.refresh_workspace_indexes();
        self.open_file_path(Path::new(&created.path))
    }

    pub fn create_folder_in_workspace(&mut self, name: &str) -> Result<(), String> {
        let root = self
            .workspace_root
            .clone()
            .ok_or_else(|| "Open a folder first.".to_string())?;
        create_workspace_folder(&root, "", name)?;
        self.refresh_workspace_indexes();
        Ok(())
    }

    pub fn trash_file_in_workspace(&mut self, path: &Path) -> Result<(), String> {
        let root = self
            .workspace_root
            .clone()
            .ok_or_else(|| "Open a folder first.".to_string())?;
        trash_workspace_file(&root, path)?;
        self.refresh_workspace_indexes();
        Ok(())
    }

    pub fn rename_file_in_workspace(&mut self, path: &Path, new_name: &str) -> Result<(), String> {
        let root = self
            .workspace_root
            .clone()
            .ok_or_else(|| "Open a folder first.".to_string())?;
        let res = rename_workspace_file(&root, path, new_name)?;
        if let Some(tab) = self
            .tabs
            .iter_mut()
            .find(|t| t.path.as_deref() == Some(path))
        {
            tab.path = Some(PathBuf::from(&res.path));
            tab.title = res.name;
        }
        self.refresh_workspace_indexes();
        Ok(())
    }

    pub fn duplicate_file_in_workspace(&mut self, path: &Path) -> Result<(), String> {
        let root = self
            .workspace_root
            .clone()
            .ok_or_else(|| "Open a folder first.".to_string())?;
        duplicate_workspace_file(&root, path)?;
        self.refresh_workspace_indexes();
        Ok(())
    }

    pub fn commit_inline_prompt(&mut self) {
        let prompt = std::mem::replace(&mut self.inline_prompt, InlinePrompt::None);
        let result = match prompt {
            InlinePrompt::NewNote { value } => self.create_note_in_workspace(&value),
            InlinePrompt::NewFolder { value } => self.create_folder_in_workspace(&value),
            InlinePrompt::RenameFile { target, value } => {
                self.rename_file_in_workspace(&target, &value)
            }
            InlinePrompt::RenameAsset { target, value } => {
                self.rename_gallery_image(&target, &value).map(|n| {
                    self.status_toast = Some(format!("Renamed asset, updated {n} note(s)"));
                })
            }
            InlinePrompt::None => Ok(()),
        };
        if let Err(err) = result {
            self.status_toast = Some(err);
        }
    }

    pub fn open_history_modal(&mut self) {
        self.history_entries = self
            .active_tab()
            .path
            .as_deref()
            .and_then(|p| list_snapshots(&self.data_dir.join("history"), &p.to_string_lossy()).ok())
            .unwrap_or_default();
        self.active_modal = ActiveModal::History { selected_idx: 0 };
    }

    pub fn open_lightbox_for(&mut self, item: &GalleryItem) {
        self.active_modal = ActiveModal::Lightbox(LightboxState {
            path: PathBuf::from(&item.path),
            relative_path: item.relative_path.clone(),
            name: item.name.clone(),
            size: item.size,
            width: item.width,
            height: item.height,
            zoom: 1.0,
        });
    }

    pub fn cycle_theme_mode(&mut self) {
        self.active_custom_theme = None;
        self.settings.theme = match self.settings.theme {
            ThemeMode::System => ThemeMode::Light,
            ThemeMode::Light => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::Sepia,
            ThemeMode::Sepia => ThemeMode::Contrast,
            ThemeMode::Contrast => ThemeMode::System,
        };
        self.save_settings();
    }

    pub fn save_settings(&self) {
        let _ = self.settings.save_to(&self.data_dir.join("settings.json"));
        let _ = self.trusted_tools.save();
    }
}
