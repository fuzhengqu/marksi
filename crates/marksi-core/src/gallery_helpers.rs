use std::fs;
use std::path::{Component, Path, PathBuf};

use walkdir::DirEntry;

use crate::document::should_skip_dir_name;
use crate::gallery::{is_image_path, ImageAsset, IMAGE_EXTENSIONS, MAX_IMAGE_BYTES};

pub(crate) fn canonical_file(path: &Path, label: &str) -> Result<PathBuf, String> {
    let target = dunce::canonicalize(path)
        .map_err(|e| format!("Cannot open {label} {}: {e}", path.display()))?;
    if !target.is_file() {
        return Err(format!("{} is not a file", target.display()));
    }
    Ok(target)
}

pub(crate) fn validate_image(path: &Path) -> Result<(), String> {
    if !is_image_path(path) {
        return Err(format!("{} is not a supported image type.", path.display()));
    }
    let meta = fs::metadata(path).map_err(|e| format!("Cannot inspect {}: {e}", path.display()))?;
    if meta.len() > MAX_IMAGE_BYTES {
        return Err("The image is larger than the 25 MB limit.".to_string());
    }
    Ok(())
}

pub(crate) fn asset_directory(document: &Path, folder: &str) -> Result<PathBuf, String> {
    let folder = folder.trim();
    let folder = if folder.is_empty() { "assets" } else { folder };
    let relative = Path::new(folder);
    if relative.is_absolute() {
        return Err("The image asset folder must be relative to the document.".to_string());
    }
    for component in relative.components() {
        if !matches!(component, Component::Normal(_)) {
            return Err(
                "The image asset folder cannot contain '..' or a drive prefix.".to_string(),
            );
        }
    }
    let parent = document
        .parent()
        .ok_or_else(|| format!("{} has no parent folder", document.display()))?;
    Ok(parent.join(relative))
}

pub(crate) fn unique_named_target(directory: &Path, name: &str) -> PathBuf {
    let path = Path::new(name);
    let stem = path.file_stem().and_then(|v| v.to_str()).unwrap_or("image");
    let ext = path.extension().and_then(|v| v.to_str()).unwrap_or("png");
    for idx in 0..10_000 {
        let candidate = if idx == 0 {
            format!("{stem}.{ext}")
        } else {
            format!("{stem}-{idx}.{ext}")
        };
        let target = directory.join(candidate);
        if !target.exists() {
            return target;
        }
    }
    directory.join(format!("{stem}-{}.{ext}", std::process::id()))
}

pub(crate) fn normalized_name(file_name: &str) -> Result<String, String> {
    let path = Path::new(file_name);
    let ext = path
        .extension()
        .and_then(|v| v.to_str())
        .map(str::to_ascii_lowercase)
        .ok_or_else(|| "The image file name has no extension.".to_string())?;
    if !IMAGE_EXTENSIONS.contains(&ext.as_str()) {
        return Err("Image files must use a supported image extension.".to_string());
    }
    let stem = path.file_stem().and_then(|v| v.to_str()).unwrap_or("image");
    let mut sanitized = String::new();
    for ch in stem.chars() {
        if ch.is_control() || matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
            sanitized.push('-');
        } else {
            sanitized.push(ch);
        }
    }
    let sanitized: String = sanitized
        .trim()
        .trim_matches('.')
        .trim()
        .chars()
        .take(96)
        .collect();
    let stem = if sanitized.is_empty() {
        "image"
    } else {
        &sanitized
    };
    Ok(format!("{stem}.{ext}"))
}

pub(crate) fn asset_for(document: &Path, path: &Path) -> Result<ImageAsset, String> {
    let parent = document
        .parent()
        .ok_or_else(|| format!("{} has no parent folder", document.display()))?;
    let rel = path
        .strip_prefix(parent)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/");
    let meta = fs::metadata(path).map_err(|e| format!("Cannot inspect {}: {e}", path.display()))?;
    Ok(ImageAsset {
        path: path.to_string_lossy().into_owned(),
        relative_path: rel,
        name: path
            .file_name()
            .and_then(|v| v.to_str())
            .unwrap_or("image")
            .to_string(),
        size: meta.len(),
    })
}

pub(crate) fn is_skipped(entry: &DirEntry) -> bool {
    entry.depth() > 0
        && entry.file_type().is_dir()
        && should_skip_dir_name(&entry.file_name().to_string_lossy())
}

pub(crate) fn norm_key(path: &Path) -> String {
    let s = path.to_string_lossy().replace('\\', "/");
    #[cfg(windows)]
    let s = s.to_lowercase();
    s
}

pub(crate) fn percent_decode_simple(raw: &str) -> String {
    raw.replace("%20", " ")
        .replace("%28", "(")
        .replace("%29", ")")
}
