use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use base64::{engine::general_purpose::STANDARD, Engine as _};
use regex::Regex;
use serde::{Deserialize, Serialize};
use walkdir::WalkDir;

use crate::document::{decode_bytes, modified_ms, write_atomic};
use crate::gallery_helpers::{
    asset_directory, asset_for, canonical_file, is_skipped, norm_key, normalized_name,
    percent_decode_simple, unique_named_target, validate_image,
};
use crate::recycle_bin::move_to_trash;
use crate::workspace::list_workspace_files;

pub const MAX_IMAGE_BYTES: u64 = 25 * 1024 * 1024;
pub const IMAGE_EXTENSIONS: &[&str] = &[
    "png", "jpg", "jpeg", "gif", "webp", "bmp", "svg", "avif", "ico",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageAsset {
    pub path: String,
    pub relative_path: String,
    pub name: String,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageReference {
    pub note_path: String,
    pub note_name: String,
    pub line: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GalleryItem {
    pub path: String,
    pub relative_path: String,
    pub name: String,
    pub size: u64,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub modified_ms: Option<u64>,
    pub references: Vec<ImageReference>,
}

impl GalleryItem {
    pub fn is_orphan(&self) -> bool {
        self.references.is_empty()
    }
}

pub fn is_image_path(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| IMAGE_EXTENSIONS.iter().any(|c| e.eq_ignore_ascii_case(c)))
}

/// Scans all images in `workspace_root`, reads their pixel dimensions cheaply
/// from headers, and cross-references every workspace Markdown note to detect
/// exact usage counts and unreferenced orphan images.
pub fn scan_workspace_gallery(workspace_root: &Path) -> Result<Vec<GalleryItem>, String> {
    let root = dunce::canonicalize(workspace_root)
        .map_err(|e| format!("Cannot open workspace {}: {e}", workspace_root.display()))?;
    if !root.is_dir() {
        return Err(format!("{} is not a folder.", root.display()));
    }

    let mut image_map: HashMap<String, GalleryItem> = HashMap::new();
    for entry in WalkDir::new(&root)
        .follow_links(false)
        .into_iter()
        .filter_entry(|e| !is_skipped(e))
        .flatten()
    {
        if !entry.file_type().is_file() || !is_image_path(entry.path()) {
            continue;
        }
        let Ok(canonical) = dunce::canonicalize(entry.path()) else {
            continue;
        };
        if canonical.strip_prefix(&root).is_err() {
            continue;
        }
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        let dims = image::image_dimensions(&canonical).ok();
        let rel = canonical
            .strip_prefix(&root)
            .unwrap_or(&canonical)
            .to_string_lossy()
            .replace('\\', "/");
        let key = norm_key(&canonical);
        image_map.insert(
            key,
            GalleryItem {
                path: canonical.to_string_lossy().into_owned(),
                relative_path: rel,
                name: canonical
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default(),
                size: meta.len(),
                width: dims.map(|(w, _)| w),
                height: dims.map(|(_, h)| h),
                modified_ms: modified_ms(&meta),
                references: Vec::new(),
            },
        );
    }

    let img_md_re = Regex::new(r"!\[[^\]]*\]\(([^)\s]+)").expect("md image re");
    let notes = list_workspace_files(&root, None)?;
    for note in notes {
        let Ok(bytes) = fs::read(&note.path) else {
            continue;
        };
        let (content, _, _, _) = decode_bytes(&bytes);
        let note_dir = Path::new(&note.path).parent().unwrap_or(&root);
        for (idx, line) in content.lines().enumerate() {
            for cap in img_md_re.captures_iter(line) {
                let raw_target = cap[1].trim().trim_matches(|c| c == '<' || c == '>');
                if raw_target.starts_with("http://")
                    || raw_target.starts_with("https://")
                    || raw_target.starts_with("data:")
                {
                    continue;
                }
                let decoded = percent_decode_simple(raw_target);
                let candidate = if let Some(stripped) = decoded.strip_prefix('/') {
                    root.join(stripped)
                } else {
                    note_dir.join(&decoded)
                };
                if let Ok(canon) = dunce::canonicalize(&candidate) {
                    if let Some(item) = image_map.get_mut(&norm_key(&canon)) {
                        item.references.push(ImageReference {
                            note_path: note.path.clone(),
                            note_name: note.name.clone(),
                            line: idx + 1,
                        });
                    }
                }
            }
        }
    }

    let mut items: Vec<GalleryItem> = image_map.into_values().collect();
    items.sort_by_key(|a| a.relative_path.to_lowercase());
    Ok(items)
}

/// Imports one or more image files into the document's relative asset folder
/// (fixing the legacy single-image drag-drop bug).
pub fn import_image_batch(
    document_path: &Path,
    source_paths: &[PathBuf],
    folder: &str,
) -> Result<Vec<ImageAsset>, String> {
    let mut imported = Vec::with_capacity(source_paths.len());
    for source in source_paths {
        imported.push(import_image_asset(document_path, source, folder)?);
    }
    Ok(imported)
}

pub fn import_image_asset(
    document_path: &Path,
    source_path: &Path,
    folder: &str,
) -> Result<ImageAsset, String> {
    let document = canonical_file(document_path, "document")?;
    let source = canonical_file(source_path, "image")?;
    validate_image(&source)?;
    let target_dir = asset_directory(&document, folder)?;

    if source.starts_with(&target_dir) {
        return asset_for(&document, &source);
    }
    fs::create_dir_all(&target_dir)
        .map_err(|e| format!("Cannot create {}: {e}", target_dir.display()))?;
    let name = normalized_name(
        source
            .file_name()
            .and_then(|v| v.to_str())
            .unwrap_or("image.png"),
    )?;
    let target = unique_named_target(&target_dir, &name);
    let bytes = fs::read(&source).map_err(|e| format!("Cannot read {}: {e}", source.display()))?;
    if bytes.len() as u64 > MAX_IMAGE_BYTES {
        return Err("The image is larger than the 25 MB import limit.".to_string());
    }
    write_atomic(&target, &bytes)?;
    asset_for(&document, &target)
}

pub fn save_pasted_image_bytes(
    document_path: &Path,
    file_name: &str,
    folder: &str,
    bytes: &[u8],
) -> Result<ImageAsset, String> {
    let document = canonical_file(document_path, "document")?;
    let target_dir = asset_directory(&document, folder)?;
    if bytes.is_empty() {
        return Err("Pasted image is empty.".to_string());
    }
    if bytes.len() as u64 > MAX_IMAGE_BYTES {
        return Err("The pasted image is larger than the 25 MB import limit.".to_string());
    }
    let name = normalized_name(file_name)?;
    fs::create_dir_all(&target_dir)
        .map_err(|e| format!("Cannot create {}: {e}", target_dir.display()))?;
    let target = unique_named_target(&target_dir, &name);
    write_atomic(&target, bytes)?;
    asset_for(&document, &target)
}

pub fn save_pasted_image_base64(
    document_path: &Path,
    file_name: &str,
    folder: &str,
    data_base64: &str,
) -> Result<ImageAsset, String> {
    let bytes = STANDARD
        .decode(data_base64.trim())
        .map_err(|e| format!("Cannot decode pasted image: {e}"))?;
    save_pasted_image_bytes(document_path, file_name, folder, &bytes)
}

/// Safely renames a workspace image asset AND updates all relative Markdown
/// image references across workspace notes atomically.
pub fn rename_gallery_asset(
    workspace_root: &Path,
    image_path: &Path,
    new_name: &str,
) -> Result<(PathBuf, usize), String> {
    let root = dunce::canonicalize(workspace_root)
        .map_err(|e| format!("Cannot resolve workspace: {e}"))?;
    let source = canonical_file(image_path, "image")?;
    if source.strip_prefix(&root).is_err() {
        return Err("Image asset must reside inside the open workspace.".to_string());
    }
    let clean_name = normalized_name(new_name)?;
    let target = source
        .parent()
        .ok_or_else(|| "Image has no parent folder.".to_string())?
        .join(&clean_name);
    if target == source {
        return Ok((source, 0));
    }
    if target.exists() {
        return Err(format!("{} already exists.", target.display()));
    }

    let old_name = source
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    fs::rename(&source, &target).map_err(|e| format!("Cannot rename {}: {e}", source.display()))?;

    let mut updated_notes = 0usize;
    let notes = list_workspace_files(&root, None)?;
    for note in notes {
        let Ok(text) = fs::read_to_string(&note.path) else {
            continue;
        };
        if !text.contains(&old_name) {
            continue;
        }
        let replaced = text.replace(&old_name, &clean_name);
        if replaced != text {
            write_atomic(Path::new(&note.path), replaced.as_bytes())?;
            updated_notes += 1;
        }
    }

    Ok((target, updated_notes))
}

/// Moves unreferenced orphan images inside `workspace_root` to the OS Recycle Bin.
pub fn trash_orphan_images(workspace_root: &Path, targets: &[PathBuf]) -> Result<usize, String> {
    let root = dunce::canonicalize(workspace_root)
        .map_err(|e| format!("Cannot resolve workspace: {e}"))?;
    let mut trashed = 0usize;
    for path in targets {
        let Ok(canon) = dunce::canonicalize(path) else {
            continue;
        };
        if canon.strip_prefix(&root).is_err() || !canon.is_file() || !is_image_path(&canon) {
            continue;
        }
        move_to_trash(&canon)?;
        trashed += 1;
    }
    Ok(trashed)
}

pub fn build_image_markdown(alt: &str, relative_path: &str) -> String {
    let safe_alt = alt
        .replace(['\r', '\n'], " ")
        .replace('\\', "")
        .replace('[', "\\[")
        .replace(']', "\\]");
    let label = if safe_alt.trim().is_empty() {
        "Image".to_string()
    } else {
        safe_alt.trim().to_string()
    };
    let encoded_path = relative_path
        .replace('\\', "/")
        .replace(' ', "%20")
        .replace('(', "%28")
        .replace(')', "%29");
    format!("![{label}]({encoded_path})")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scans_gallery_references_orphans_and_renames_links() {
        let dir = tempfile::tempdir().expect("tempdir");
        let assets = dir.path().join("assets");
        fs::create_dir(&assets).expect("assets");
        // Valid 1x1 PNG header bytes
        let png: [u8; 67] = [
            0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48,
            0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00,
            0x00, 0x1F, 0x15, 0xC4, 0x89, 0x00, 0x00, 0x00, 0x0A, 0x49, 0x44, 0x41, 0x54, 0x78,
            0x9C, 0x63, 0x00, 0x01, 0x00, 0x00, 0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00,
            0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
        ];
        let used = assets.join("used.png");
        let orphan = assets.join("orphan.png");
        fs::write(&used, png).expect("used");
        fs::write(&orphan, png).expect("orphan");
        let note = dir.path().join("note.md");
        fs::write(&note, "# Gallery\n![demo](assets/used.png)\n").expect("note");

        let gallery = scan_workspace_gallery(dir.path()).expect("scan");
        assert_eq!(gallery.len(), 2);
        let used_item = gallery.iter().find(|i| i.name == "used.png").expect("used");
        let orphan_item = gallery
            .iter()
            .find(|i| i.name == "orphan.png")
            .expect("orphan");
        assert_eq!(used_item.width, Some(1));
        assert_eq!(used_item.references.len(), 1);
        assert!(orphan_item.is_orphan());

        let (renamed, notes_updated) =
            rename_gallery_asset(dir.path(), &used, "hero.png").expect("rename");
        assert!(renamed.ends_with("hero.png"));
        assert_eq!(notes_updated, 1);
        assert!(fs::read_to_string(&note)
            .expect("read")
            .contains("assets/hero.png"));
    }
}
