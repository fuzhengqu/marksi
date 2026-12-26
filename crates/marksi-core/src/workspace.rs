use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::sync::mpsc;

use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};
use serde::{Deserialize, Serialize};
use walkdir::{DirEntry, WalkDir};

use crate::document::{modified_ms, should_skip_dir_name, write_atomic};
use crate::recycle_bin::move_to_trash;
pub use crate::workspace_search::search_workspace;

const DEFAULT_FILE_LIMIT: usize = 5_000;
const MAX_FILE_LIMIT: usize = 30_000;
const MAX_NAME_CHARS: usize = 200;
const MAX_COPY_ATTEMPTS: usize = 999;

pub const TEXT_EXTENSIONS: &[&str] = &[
    "md", "markdown", "mdown", "mkd", "mdwn", "mmd", "mdx", "txt", "text",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
    pub modified_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceFile {
    pub name: String,
    pub path: String,
    pub relative_path: String,
    pub size: u64,
    pub modified_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchMatch {
    pub path: String,
    pub name: String,
    pub relative_path: String,
    pub line: usize,
    pub column: usize,
    pub preview: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileOperationResult {
    pub path: String,
    pub name: String,
    pub size: u64,
    pub modified_ms: Option<u64>,
}

pub fn is_text_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| TEXT_EXTENSIONS.iter().any(|c| ext.eq_ignore_ascii_case(c)))
}

pub fn list_directory(path: &Path) -> Result<Vec<FileEntry>, String> {
    let root = dunce::canonicalize(path)
        .map_err(|error| format!("Cannot open folder {}: {error}", path.display()))?;
    if !root.is_dir() {
        return Err(format!("{} is not a folder", root.display()));
    }
    let mut entries = Vec::new();
    for entry in fs::read_dir(&root)
        .map_err(|error| format!("Cannot read folder {}: {error}", root.display()))?
        .flatten()
    {
        let name = entry.file_name().to_string_lossy().into_owned();
        if should_skip_dir_name(&name) {
            continue;
        }
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        entries.push(FileEntry {
            name,
            path: entry.path().to_string_lossy().into_owned(),
            is_dir: metadata.is_dir(),
            size: if metadata.is_file() {
                metadata.len()
            } else {
                0
            },
            modified_ms: modified_ms(&metadata),
        });
    }
    entries.sort_by(|left, right| {
        right
            .is_dir
            .cmp(&left.is_dir)
            .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
    });
    Ok(entries)
}

pub fn list_workspace_files(
    root: &Path,
    limit: Option<usize>,
) -> Result<Vec<WorkspaceFile>, String> {
    let root = canonical_root(root)?;
    let limit = limit.unwrap_or(DEFAULT_FILE_LIMIT).clamp(1, MAX_FILE_LIMIT);
    let mut files = Vec::new();
    for entry in WalkDir::new(&root)
        .follow_links(false)
        .into_iter()
        .filter_entry(|entry| !is_skipped_dir(entry))
        .flatten()
    {
        if files.len() >= limit {
            break;
        }
        if !entry.file_type().is_file() || !is_text_file(entry.path()) {
            continue;
        }
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        files.push(WorkspaceFile {
            name: entry.file_name().to_string_lossy().into_owned(),
            path: entry.path().to_string_lossy().into_owned(),
            relative_path: relative_path(&root, entry.path()),
            size: metadata.len(),
            modified_ms: modified_ms(&metadata),
        });
    }
    files.sort_by(|a, b| {
        a.relative_path
            .to_lowercase()
            .cmp(&b.relative_path.to_lowercase())
    });
    Ok(files)
}

pub fn create_workspace_file(
    root: &Path,
    parent_relative: &str,
    file_name: &str,
    initial_content: &str,
) -> Result<FileOperationResult, String> {
    let root = canonical_root(root)?;
    let folder = destination_folder(&root, parent_relative)?;
    let name = validate_file_name(file_name)?;
    let target = folder.join(&name);
    if target.exists() {
        return Err(format!("{} already exists.", target.display()));
    }
    write_atomic(&target, initial_content.as_bytes())?;
    describe(&target)
}

pub fn create_workspace_folder(
    root: &Path,
    parent_relative: &str,
    folder_name: &str,
) -> Result<FileOperationResult, String> {
    let root = canonical_root(root)?;
    let parent = destination_folder(&root, parent_relative)?;
    let name = validate_folder_name(folder_name)?;
    let target = parent.join(&name);
    if target.exists() {
        return Err(format!("{} already exists.", target.display()));
    }
    fs::create_dir(&target)
        .map_err(|error| format!("Cannot create folder {}: {error}", target.display()))?;
    describe(&target)
}

pub fn rename_workspace_file(
    root: &Path,
    path: &Path,
    new_name: &str,
) -> Result<FileOperationResult, String> {
    let root = canonical_root(root)?;
    let source = workspace_file(&root, path)?;
    let name = validate_file_name(new_name)?;
    let target = source
        .parent()
        .ok_or_else(|| format!("{} has no parent folder", source.display()))?
        .join(&name);
    if target == source {
        return describe(&source);
    }
    if target.exists() {
        let case_only = source
            .file_name()
            .map(|curr| curr.to_string_lossy().eq_ignore_ascii_case(&name))
            .unwrap_or(false);
        if !case_only {
            return Err(format!("{} already exists.", target.display()));
        }
    }
    fs::rename(&source, &target)
        .map_err(|error| format!("Cannot rename {}: {error}", source.display()))?;
    describe(&target)
}

pub fn duplicate_workspace_file(root: &Path, path: &Path) -> Result<FileOperationResult, String> {
    let root = canonical_root(root)?;
    let source = workspace_file(&root, path)?;
    let parent = source
        .parent()
        .ok_or_else(|| format!("{} has no parent folder", source.display()))?;
    let target = copy_target(parent, &source)?;
    copy_new_file(&source, &target)?;
    describe(&target)
}

pub fn move_workspace_file(
    root: &Path,
    path: &Path,
    target_folder: &str,
) -> Result<FileOperationResult, String> {
    let root = canonical_root(root)?;
    let source = workspace_file(&root, path)?;
    let folder = destination_folder(&root, target_folder)?;
    let target = folder.join(
        source
            .file_name()
            .ok_or_else(|| format!("{} has no file name", source.display()))?,
    );
    if target == source {
        return describe(&source);
    }
    if target.exists() {
        return Err(format!("{} already exists.", target.display()));
    }
    fs::rename(&source, &target)
        .map_err(|error| format!("Cannot move {}: {error}", source.display()))?;
    describe(&target)
}

/// Safely moves a workspace text file into the OS Recycle Bin / Trash.
pub fn trash_workspace_file(root: &Path, path: &Path) -> Result<(), String> {
    let root = canonical_root(root)?;
    let target = workspace_file(&root, path)?;
    move_to_trash(&target)
}

pub fn file_modified_ms(path: &Path) -> Result<Option<u64>, String> {
    let target = dunce::canonicalize(path)
        .map_err(|error| format!("Cannot inspect {}: {error}", path.display()))?;
    let metadata = fs::metadata(&target)
        .map_err(|error| format!("Cannot inspect {}: {error}", target.display()))?;
    Ok(modified_ms(&metadata))
}

pub struct WorkspaceWatcher {
    _watcher: RecommendedWatcher,
    pub receiver: mpsc::Receiver<notify::Result<Event>>,
}

pub fn start_workspace_watcher(root: &Path) -> Result<WorkspaceWatcher, String> {
    let root = canonical_root(root)?;
    let (tx, rx) = mpsc::channel();
    let mut watcher = notify::recommended_watcher(move |event| {
        let _ = tx.send(event);
    })
    .map_err(|error| format!("Cannot initialize workspace watcher: {error}"))?;
    watcher
        .watch(&root, RecursiveMode::Recursive)
        .map_err(|error| format!("Cannot watch {}: {error}", root.display()))?;
    Ok(WorkspaceWatcher {
        _watcher: watcher,
        receiver: rx,
    })
}

fn canonical_root(path: &Path) -> Result<PathBuf, String> {
    let root = dunce::canonicalize(path)
        .map_err(|error| format!("Cannot open folder {}: {error}", path.display()))?;
    if !root.is_dir() {
        return Err(format!("{} is not a folder", root.display()));
    }
    Ok(root)
}

fn workspace_file(root: &Path, path: &Path) -> Result<PathBuf, String> {
    if !path.is_absolute() {
        return Err("File operations require an absolute path.".to_string());
    }
    let target = dunce::canonicalize(path)
        .map_err(|error| format!("Cannot open {}: {error}", path.display()))?;
    if target.strip_prefix(root).is_err() {
        return Err("File operations are limited to the open workspace.".to_string());
    }
    if !target.is_file() {
        return Err(format!("{} is not a file", target.display()));
    }
    if !is_text_file(&target) {
        return Err("Only supported Markdown and text files can be changed.".to_string());
    }
    Ok(target)
}

fn validate_common_name(input: &str) -> Result<String, String> {
    let name = input.trim();
    if name.is_empty() || name == "." || name == ".." {
        return Err("Enter a file name.".to_string());
    }
    if name.chars().count() > MAX_NAME_CHARS {
        return Err(format!(
            "File names cannot exceed {MAX_NAME_CHARS} characters."
        ));
    }
    if name.contains('/') || name.contains('\\') {
        return Err("File names cannot contain / or \\.".to_string());
    }
    if name
        .chars()
        .any(|c| c.is_control() || r#"<>:"|?*"#.contains(c))
    {
        return Err("File names cannot contain control characters or < > : \" | ? *.".to_string());
    }
    if name.ends_with('.') || name.ends_with(' ') {
        return Err("File names cannot end with a dot or a space.".to_string());
    }
    if is_reserved_device_name(name) {
        return Err("That file name is reserved by the operating system.".to_string());
    }
    Ok(name.to_string())
}

pub fn validate_file_name(input: &str) -> Result<String, String> {
    let name = validate_common_name(input)?;
    if !is_text_file(Path::new(&name)) {
        return Err("Use a supported Markdown or text file extension.".to_string());
    }
    Ok(name)
}

pub fn validate_folder_name(input: &str) -> Result<String, String> {
    validate_common_name(input)
}

fn is_reserved_device_name(name: &str) -> bool {
    let stem = Path::new(name)
        .file_stem()
        .and_then(|v| v.to_str())
        .unwrap_or(name)
        .trim_end_matches(['.', ' '])
        .to_ascii_uppercase();
    matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (stem.len() == 4
            && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.as_bytes()[3].is_ascii_digit())
}

fn destination_folder(root: &Path, input: &str) -> Result<PathBuf, String> {
    let normalized = input.trim().replace('\\', "/");
    let normalized = normalized.trim_matches('/');
    if normalized.is_empty() {
        return Ok(root.to_path_buf());
    }
    let relative = Path::new(normalized);
    if relative.is_absolute() {
        return Err("Choose a folder inside the workspace.".to_string());
    }
    for component in relative.components() {
        if !matches!(component, Component::Normal(_)) {
            return Err("Choose a folder inside the workspace.".to_string());
        }
    }
    let folder = dunce::canonicalize(root.join(relative))
        .map_err(|error| format!("Cannot open destination folder: {error}"))?;
    if folder.strip_prefix(root).is_err() || !folder.is_dir() {
        return Err("Choose a folder inside the workspace.".to_string());
    }
    Ok(folder)
}

fn copy_target(parent: &Path, source: &Path) -> Result<PathBuf, String> {
    let stem = source
        .file_stem()
        .map(|v| v.to_string_lossy().into_owned())
        .unwrap_or_else(|| "document".to_string());
    let ext = source
        .extension()
        .map(|v| format!(".{}", v.to_string_lossy()))
        .unwrap_or_default();
    for idx in 1..=MAX_COPY_ATTEMPTS {
        let suffix = if idx == 1 {
            " copy".to_string()
        } else {
            format!(" copy {idx}")
        };
        let candidate = parent.join(format!("{stem}{suffix}{ext}"));
        if !candidate.exists() {
            return Ok(candidate);
        }
    }
    Err("Cannot find an unused copy name.".to_string())
}

fn copy_new_file(source: &Path, target: &Path) -> Result<(), String> {
    let mut input =
        fs::File::open(source).map_err(|e| format!("Cannot read {}: {e}", source.display()))?;
    let mut output = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(target)
        .map_err(|e| format!("Cannot create {}: {e}", target.display()))?;
    let res = io::copy(&mut input, &mut output)
        .and_then(|_| output.sync_all())
        .map_err(|e| format!("Cannot copy onto {}: {e}", target.display()));
    drop(output);
    if res.is_err() {
        let _ = fs::remove_file(target);
    }
    res
}

fn describe(path: &Path) -> Result<FileOperationResult, String> {
    let metadata =
        fs::metadata(path).map_err(|e| format!("Cannot inspect {}: {e}", path.display()))?;
    Ok(FileOperationResult {
        path: path.to_string_lossy().into_owned(),
        name: path
            .file_name()
            .map(|v| v.to_string_lossy().into_owned())
            .unwrap_or_default(),
        size: if metadata.is_file() {
            metadata.len()
        } else {
            0
        },
        modified_ms: modified_ms(&metadata),
    })
}

fn is_skipped_dir(entry: &DirEntry) -> bool {
    entry.depth() > 0
        && entry.file_type().is_dir()
        && should_skip_dir_name(&entry.file_name().to_string_lossy())
}

fn relative_path(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}
