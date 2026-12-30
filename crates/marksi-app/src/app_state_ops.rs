use std::path::{Path, PathBuf};

use gpui::{ClipboardItem, Context};
use marksi_core::document::{read_document, read_document_with_encoding, write_export_bytes};
use marksi_core::gallery::{build_image_markdown, import_image_batch};
use marksi_core::markdown::slugify_heading;
use marksi_core::paste::{html_to_markdown, transform_smart_paste};
use marksi_core::settings::{ExportOptions, ResolvedTheme};
use marksi_core::smart_typing::{apply_format_command, apply_typed_char, FormatCommand};
use marksi_core::workspace::is_text_file;
use marksi_render::export_html::{build_standalone_html, HtmlExportRequest};
use marksi_render::export_pdf::export_markdown_pdf;
use marksi_render::export_png::{export_markdown_png, PngExportOptions};
use marksi_render::math::render_math_rgba;
use marksi_render::mermaid::render_mermaid_rgba;
use marksi_render::pandoc::{pandoc_import, run_trusted_custom_export};

use crate::app_state::StudioApp;
use crate::tab_state::{CopyFormat, ToastTone};
use crate::theme::rgba_to_render_image;

pub fn encoding_display_name(encoding: &str) -> String {
    match encoding.trim().to_ascii_lowercase().as_str() {
        "utf-8" | "utf8" => "UTF-8".to_string(),
        "utf-16le" => "UTF-16 LE".to_string(),
        "utf-16be" => "UTF-16 BE".to_string(),
        "gb18030" => "GB18030".to_string(),
        "gbk" | "gb2312" => "GBK / GB2312".to_string(),
        "big5" => "Big5".to_string(),
        "shift_jis" | "shift-jis" => "Shift_JIS".to_string(),
        "euc-jp" => "EUC-JP".to_string(),
        "euc-kr" => "EUC-KR".to_string(),
        "windows-1252" => "Windows-1252".to_string(),
        "iso-8859-1" => "ISO-8859-1".to_string(),
        _ => encoding.to_string(),
    }
}

pub fn path_key(path: &str) -> String {
    path.trim_start_matches(r"\\?\")
        .replace('/', "\\")
        .to_ascii_lowercase()
}

pub fn same_file_path(left: &Path, right: &Path) -> bool {
    path_key(&left.to_string_lossy()) == path_key(&right.to_string_lossy())
}

pub fn normalize_relative_folder(input: &str) -> Option<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Some(String::new());
    }
    if trimmed.chars().any(char::is_control) {
        return None;
    }
    let bytes = trimmed.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return None;
    }
    let normalized = trimmed.replace('\\', "/");
    let mut cleaned = Vec::new();
    for segment in normalized.split('/') {
        let value = segment.trim();
        if value.is_empty() || value == "." {
            continue;
        }
        if value == ".." || value.contains(':') {
            return None;
        }
        cleaned.push(value);
    }
    Some(cleaned.join("/"))
}

impl StudioApp {
    pub fn reopen_active_with_encoding(&mut self, encoding: &str) -> Result<(), String> {
        let Some(path) = self.doc().path.clone() else {
            self.doc_mut().encoding = encoding.to_string();
            return Ok(());
        };
        let payload = if encoding.eq_ignore_ascii_case("auto") {
            read_document(&path)?
        } else {
            read_document_with_encoding(&path, encoding)?
        };
        let doc = self.doc_mut();
        doc.buffer.set_text(&payload.content);
        doc.encoding = payload.encoding;
        doc.line_ending = payload.line_ending;
        doc.has_bom = payload.has_bom;
        doc.had_errors = payload.had_errors;
        doc.modified_ms = payload.modified_ms;
        doc.mark_saved();
        Ok(())
    }

    /// Mirrors `resolveSaveName` / `defaultSaveName` in `main:src/lib/saveName.ts`.
    pub fn suggest_save_filename(&self) -> String {
        let doc = self.doc();
        if doc.path.is_some() {
            return doc.title.clone();
        }
        let text = doc.text();
        let outline = doc.outline(self.settings.strict_mode);
        let Some(heading) = outline.into_iter().find(|o| o.level == 1).map(|o| o.text) else {
            return doc.title.clone();
        };
        let cleaned: String = heading
            .chars()
            .map(|c| {
                if c.is_control() || r#"<>:"/\|?*"#.contains(c) {
                    ' '
                } else {
                    c
                }
            })
            .collect();
        let collapsed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
        let bounded: String = collapsed
            .trim_matches(['.', ' '])
            .chars()
            .take(120)
            .collect();
        let bounded = bounded.trim();
        if bounded.is_empty() || text.trim().is_empty() {
            return doc.title.clone();
        }
        let stem = bounded
            .rsplit_once('.')
            .map(|(s, _)| s)
            .unwrap_or(bounded)
            .to_ascii_uppercase();
        let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || (stem.len() == 4
                && (stem.starts_with("COM") || stem.starts_with("LPT"))
                && stem.as_bytes()[3].is_ascii_digit());
        let safe = if reserved {
            format!("_{bounded}")
        } else {
            bounded.to_string()
        };
        if is_text_file(Path::new(&safe)) {
            safe
        } else {
            format!("{safe}.md")
        }
    }

    pub fn copy_document(&mut self, format: CopyFormat, cx: &mut Context<Self>) {
        let doc = self.doc();
        let source = doc.text();
        let title = doc.title.trim_end_matches(".md");
        let (payload, toast_key) = match format {
            CopyFormat::Markdown => {
                #[cfg(target_os = "windows")]
                let out = source.replace("\r\n", "\n").replace('\n', "\r\n");
                #[cfg(not(target_os = "windows"))]
                let out = source.replace("\r\n", "\n");
                (out, "Copied as Markdown.")
            }
            CopyFormat::Html => {
                let html = build_standalone_html(&HtmlExportRequest {
                    title,
                    content: &source,
                    language: self.language(),
                    strict_mode: self.settings.strict_mode,
                    raw_html: self.settings.render_raw_html,
                    export_options: &self.settings.export_options,
                });
                (html, "Copied as HTML.")
            }
            CopyFormat::Text => (strip_markdown_to_plain(&source), "Copied as plain text."),
        };
        cx.write_to_clipboard(ClipboardItem::new_string(payload));
        let msg = self.t(toast_key);
        self.show_toast(msg, ToastTone::Success, cx);
    }

    pub fn export_html_to(&self, options: &ExportOptions, dest: &Path) -> Result<(), String> {
        let doc = self.doc();
        let content = doc.text();
        if content.trim().is_empty() {
            return Err(self.t("There is nothing to export yet."));
        }
        let title = doc.title.trim_end_matches(".md");
        let html = build_standalone_html(&HtmlExportRequest {
            title,
            content: &content,
            language: self.language(),
            strict_mode: self.settings.strict_mode,
            raw_html: self.settings.render_raw_html,
            export_options: options,
        });
        write_export_bytes(dest, html.as_bytes()).map(|_| ())
    }

    pub fn export_custom_to(&self, options: &ExportOptions, dest: &Path) -> Result<(), String> {
        self.export_html_to(options, dest)?;
        let title = self.doc().title.trim_end_matches(".md");
        let tools = self.settings.to_trusted_tools_config();
        let code = run_trusted_custom_export(&tools, dest, self.doc().path.as_deref(), title)?;
        if code != 0 {
            return Err(format!("Custom export exited with code {code}."));
        }
        Ok(())
    }

    pub fn export_pdf_to(&self, options: &ExportOptions, dest: &Path) -> Result<(), String> {
        let doc = self.doc();
        let content = doc.text();
        if content.trim().is_empty() {
            return Err(self.t("There is nothing to export yet."));
        }
        let title = doc.title.trim_end_matches(".md");
        let bytes = export_markdown_pdf(title, &content, options)?;
        write_export_bytes(dest, &bytes).map(|_| ())
    }

    pub fn export_png_to(&self, dest: &Path) -> Result<(u32, u32), String> {
        let doc = self.doc();
        let content = doc.text();
        if content.trim().is_empty() {
            return Err(self.t("There is nothing to export yet."));
        }
        let title = doc.title.trim_end_matches(".md");
        let png = export_markdown_png(title, &content, &PngExportOptions::default())?;
        write_export_bytes(dest, &png.bytes)?;
        Ok((png.width, png.height))
    }

    pub fn pandoc_import_file(&mut self, source: &Path) -> Result<String, String> {
        let tools = self.settings.to_trusted_tools_config();
        let imported = pandoc_import(&tools, source)?;
        let stem = source
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Imported".to_string());
        let name = format!("{stem}.md");
        self.set_imported_document(name.clone(), imported.content);
        Ok(name)
    }

    pub fn open_local_link(&mut self, href: &str, fragment: Option<&str>) -> Result<(), String> {
        let trimmed = href.trim();
        if trimmed.is_empty() {
            if let Some(frag) = fragment {
                self.jump_to_heading_fragment(frag);
            }
            return Ok(());
        }
        let p = Path::new(trimmed);
        if p.is_absolute() {
            return Err(
                self.t("Only relative links to local Markdown or text files can be opened.")
            );
        }
        let Some(base_dir) = self
            .doc()
            .path
            .as_deref()
            .and_then(Path::parent)
            .or(self.workspace_root.as_deref())
        else {
            return Err(self.t("Save the document first to follow relative links."));
        };
        let resolved = base_dir.join(p);
        if !is_text_file(&resolved) {
            return Err(self.t("Only supported Markdown and text files can be opened here."));
        }
        self.open_file_path(&resolved)?;
        if let Some(frag) = fragment {
            self.jump_to_heading_fragment(frag);
        }
        Ok(())
    }

    pub fn jump_to_heading_fragment(&mut self, fragment: &str) {
        let want = slugify_heading(fragment.trim_start_matches('#'));
        if want.is_empty() {
            return;
        }
        let outline = self.doc().outline(self.settings.strict_mode);
        if let Some(item) = outline
            .into_iter()
            .find(|o| slugify_heading(&o.text) == want || o.text.eq_ignore_ascii_case(fragment))
        {
            crate::editor::scroll::jump_to_line_and_scroll(self, item.line);
        }
    }

    pub fn open_external_link(&mut self, url: &str) -> Result<(), String> {
        let lower = url.trim().to_ascii_lowercase();
        if !(lower.starts_with("http://")
            || lower.starts_with("https://")
            || lower.starts_with("mailto:"))
        {
            return Err(self.t("Unsafe link scheme blocked."));
        }
        open::that_detached(url).map_err(|e| format!("Could not open link: {e}"))
    }

    pub fn open_image_lightbox(&mut self, path: PathBuf, alt: String) {
        self.dialogs.open_lightbox(path, alt);
    }

    pub fn insert_image_path(&mut self, path: &Path) -> Result<(), String> {
        if self.settings.read_only_mode {
            return Err(self.t("Read-only mode is enabled."));
        }
        let snippet = if let Some(doc_path) = self.doc().path.clone() {
            let assets = import_image_batch(
                &doc_path,
                &[path.to_path_buf()],
                &self.settings.image_asset_folder,
            )?;
            assets
                .into_iter()
                .map(|a| build_image_markdown(&a.name, &a.relative_path))
                .collect::<Vec<_>>()
                .join("\n")
        } else {
            let alt = path
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| "image".to_string());
            build_image_markdown(&alt, &path.to_string_lossy().replace('\\', "/"))
        };
        if !snippet.is_empty() {
            let doc = self.doc_mut();
            let text = doc.text();
            let head = doc.buffer.main_selection().head.min(text.len());
            let prefix = if head > 0 && !text[..head].ends_with("\n\n") {
                if text[..head].ends_with('\n') {
                    "\n"
                } else {
                    "\n\n"
                }
            } else {
                ""
            };
            let suffix = if head < text.len() && !text[head..].starts_with('\n') {
                "\n\n"
            } else {
                "\n"
            };
            doc.buffer
                .insert_at_all_cursors(&format!("{prefix}{snippet}{suffix}"));
            doc.sync_anchor_to_cursor();
            self.refresh_workspace_indexes();
        }
        Ok(())
    }

    pub fn import_dropped_images(&mut self, paths: &[PathBuf]) -> Result<usize, String> {
        let mut count = 0usize;
        for path in paths {
            self.insert_image_path(path)?;
            count += 1;
        }
        Ok(count)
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

    pub fn format_active(&mut self, cmd: FormatCommand) {
        if self.settings.read_only_mode {
            return;
        }
        apply_format_command(&mut self.doc_mut().buffer, cmd);
        self.doc_mut().sync_anchor_to_cursor();
    }

    pub fn type_char(&mut self, ch: char, ime_composing: bool) {
        if self.settings.read_only_mode {
            return;
        }
        let auto_pair = self.settings.auto_pair;
        let smart_punc = self.settings.smart_punctuation;
        apply_typed_char(
            &mut self.doc_mut().buffer,
            ch,
            auto_pair,
            smart_punc,
            ime_composing,
        );
        self.doc_mut().sync_anchor_to_cursor();
        self.completion_selected = 0;
    }

    pub fn smart_paste_text(&mut self, plain: &str, html: Option<&str>) {
        if self.settings.read_only_mode {
            return;
        }
        let doc = self.doc_mut();
        let sel = doc.buffer.main_selection();
        let text = doc.buffer.text();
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
        doc.buffer.insert_at_all_cursors(&planned);
        doc.sync_anchor_to_cursor();
    }
}

fn strip_markdown_to_plain(source: &str) -> String {
    let mut lines = Vec::new();
    let mut in_fence = false;
    for raw in source.lines() {
        let trimmed = raw.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            lines.push(raw.to_string());
            continue;
        }
        let line = trimmed
            .trim_start_matches('#')
            .trim_start_matches('>')
            .trim_start()
            .replace("**", "")
            .replace("__", "")
            .replace("~~", "")
            .replace("==", "")
            .replace('`', "");
        lines.push(line);
    }
    lines.join("\n")
}
