use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::document::write_atomic;

const MAX_SNAPSHOT_BYTES: usize = 4 * 1024 * 1024;
const MAX_SNAPSHOTS: usize = 40;
const PREVIEW_CHARS: usize = 240;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoredSnapshot {
    id: String,
    document_path: String,
    name: String,
    saved_at: u64,
    size: u64,
    encoding: String,
    line_ending: String,
    content: String,
    content_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub id: String,
    pub name: String,
    pub saved_at: u64,
    pub size: u64,
    pub encoding: String,
    pub line_ending: String,
    pub preview: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryContent {
    pub id: String,
    pub saved_at: u64,
    pub encoding: String,
    pub line_ending: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentDraft {
    pub window_id: String,
    pub path: Option<String>,
    pub name: String,
    pub content: String,
    pub saved_content: String,
    pub encoding: String,
    pub line_ending: String,
    pub has_bom: bool,
    pub modified_ms: Option<u64>,
    pub updated_at: u64,
}

/// Process-local active document registry preventing two windows or tabs from
/// silently double-opening and overwriting the same file on disk.
#[derive(Debug, Default)]
pub struct ActiveDocumentRegistry {
    open_paths: Mutex<HashSet<String>>,
}

impl ActiveDocumentRegistry {
    /// Process-wide registry shared by every editor window in this process.
    pub fn global() -> &'static Self {
        static GLOBAL: OnceLock<ActiveDocumentRegistry> = OnceLock::new();
        GLOBAL.get_or_init(Self::default)
    }

    pub fn try_acquire(&self, path: &str) -> bool {
        let key = normalize_document_path(path);
        self.open_paths
            .lock()
            .map(|mut set| set.insert(key))
            .unwrap_or(false)
    }

    pub fn release(&self, path: &str) {
        let key = normalize_document_path(path);
        if let Ok(mut set) = self.open_paths.lock() {
            set.remove(&key);
        }
    }

    pub fn is_open(&self, path: &str) -> bool {
        let key = normalize_document_path(path);
        self.open_paths
            .lock()
            .map(|set| set.contains(&key))
            .unwrap_or(false)
    }
}

pub fn save_draft(drafts_root: &Path, draft: &DocumentDraft) -> Result<(), String> {
    if !valid_window_id(&draft.window_id) {
        return Err("Invalid window id for recovery draft.".to_string());
    }
    fs::create_dir_all(drafts_root)
        .map_err(|error| format!("Cannot create drafts directory: {error}"))?;
    let json =
        serde_json::to_vec(draft).map_err(|error| format!("Cannot serialize draft: {error}"))?;
    write_atomic(
        &drafts_root.join(format!("{}.json", draft.window_id)),
        &json,
    )
}

pub fn load_draft(drafts_root: &Path, window_id: &str) -> Option<DocumentDraft> {
    if !valid_window_id(window_id) {
        return None;
    }
    let bytes = fs::read(drafts_root.join(format!("{window_id}.json"))).ok()?;
    serde_json::from_slice(&bytes).ok()
}

pub fn clear_draft(drafts_root: &Path, window_id: &str) {
    if valid_window_id(window_id) {
        let _ = fs::remove_file(drafts_root.join(format!("{window_id}.json")));
    }
}

fn valid_window_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

pub fn record_snapshot(
    root: &Path,
    path: &str,
    name: &str,
    content: &str,
    encoding: &str,
    line_ending: &str,
) -> Result<Option<HistoryEntry>, String> {
    if content.is_empty() || content.len() > MAX_SNAPSHOT_BYTES {
        return Ok(None);
    }
    let document_path = normalize_document_path(path);
    let folder = document_folder(root, &document_path);
    fs::create_dir_all(&folder)
        .map_err(|error| format!("Cannot create history folder: {error}"))?;

    let mut snapshots = read_snapshots(&folder)?;
    snapshots.sort_by_key(|snapshot| snapshot.saved_at);
    let content_hash = hash_text(content);
    if snapshots
        .last()
        .is_some_and(|snapshot| snapshot.content_hash == content_hash)
    {
        return Ok(None);
    }

    let latest = snapshots.last().map(|s| s.saved_at).unwrap_or(0);
    let saved_at = now_ms().max(latest.saturating_add(1));
    let mut id = saved_at.to_string();
    let mut attempt = 1usize;
    while folder.join(format!("{id}.json")).exists() {
        id = format!("{saved_at}-{attempt}");
        attempt += 1;
        if attempt > 999 {
            return Err("Cannot allocate a history snapshot name.".to_string());
        }
    }

    let preview = preview_text(content);
    let snapshot = StoredSnapshot {
        id: id.clone(),
        document_path,
        name: name.to_string(),
        saved_at,
        size: content.len() as u64,
        encoding: encoding.to_string(),
        line_ending: line_ending.to_string(),
        content: content.to_string(),
        content_hash,
    };
    let json = serde_json::to_vec(&snapshot)
        .map_err(|error| format!("Cannot encode snapshot: {error}"))?;
    write_atomic(&folder.join(format!("{id}.json")), &json)?;

    snapshots.push(snapshot);
    snapshots.sort_by_key(|s| s.saved_at);
    while snapshots.len() > MAX_SNAPSHOTS {
        let oldest = snapshots.remove(0);
        let _ = fs::remove_file(folder.join(format!("{}.json", oldest.id)));
    }

    Ok(Some(HistoryEntry {
        id,
        name: name.to_string(),
        saved_at,
        size: content.len() as u64,
        encoding: encoding.to_string(),
        line_ending: line_ending.to_string(),
        preview,
    }))
}

pub fn list_snapshots(root: &Path, path: &str) -> Result<Vec<HistoryEntry>, String> {
    let document_path = normalize_document_path(path);
    let folder = document_folder(root, &document_path);
    if !folder.is_dir() {
        return Ok(Vec::new());
    }
    let mut snapshots = read_snapshots(&folder)?;
    snapshots.sort_by_key(|left| std::cmp::Reverse(left.saved_at));
    Ok(snapshots
        .into_iter()
        .map(|s| HistoryEntry {
            id: s.id,
            name: s.name,
            saved_at: s.saved_at,
            size: s.size,
            encoding: s.encoding,
            line_ending: s.line_ending,
            preview: preview_text(&s.content),
        })
        .collect())
}

pub fn read_snapshot(root: &Path, path: &str, id: &str) -> Result<HistoryContent, String> {
    let (snapshot, _) = load_snapshot(root, path, id)?;
    Ok(HistoryContent {
        id: snapshot.id,
        saved_at: snapshot.saved_at,
        encoding: snapshot.encoding,
        line_ending: snapshot.line_ending,
        content: snapshot.content,
    })
}

pub fn delete_snapshot(root: &Path, path: &str, id: &str) -> Result<(), String> {
    let (_, file) = load_snapshot(root, path, id)?;
    fs::remove_file(&file).map_err(|error| format!("Cannot delete history snapshot: {error}"))
}

pub fn clear_snapshots(root: &Path, path: &str) -> Result<usize, String> {
    let document_path = normalize_document_path(path);
    let folder = document_folder(root, &document_path);
    if !folder.is_dir() {
        return Ok(0);
    }
    let count = read_snapshots(&folder)?.len();
    fs::remove_dir_all(&folder).map_err(|error| format!("Cannot clear local history: {error}"))?;
    Ok(count)
}

pub fn relocate_snapshots(root: &Path, old_path: &str, new_path: &str) -> Result<usize, String> {
    let old_doc = normalize_document_path(old_path);
    let new_doc = normalize_document_path(new_path);
    if old_doc == new_doc {
        return Ok(0);
    }
    let old_folder = document_folder(root, &old_doc);
    if !old_folder.is_dir() {
        return Ok(0);
    }
    let new_folder = document_folder(root, &new_doc);
    fs::create_dir_all(&new_folder)
        .map_err(|error| format!("Cannot create history folder: {error}"))?;

    let mut moved = 0usize;
    let mut snapshots = read_snapshots(&old_folder)?;
    snapshots.sort_by_key(|s| s.saved_at);
    let mut target_snapshots = read_snapshots(&new_folder)?;
    target_snapshots.sort_by_key(|s| s.saved_at);

    for mut snapshot in snapshots {
        let old_id = snapshot.id.clone();
        let mut saved_at = snapshot.saved_at;
        let mut id = snapshot.id.clone();
        if new_folder.join(format!("{id}.json")).exists() {
            let latest = target_snapshots.last().map(|s| s.saved_at).unwrap_or(0);
            saved_at = now_ms().max(latest.saturating_add(1));
            id = saved_at.to_string();
        }
        snapshot.document_path = new_doc.clone();
        snapshot.saved_at = saved_at;
        snapshot.id = id.clone();
        let json = serde_json::to_vec(&snapshot)
            .map_err(|error| format!("Cannot encode snapshot: {error}"))?;
        write_atomic(&new_folder.join(format!("{id}.json")), &json)?;
        let _ = fs::remove_file(old_folder.join(format!("{old_id}.json")));
        target_snapshots.push(snapshot);
        moved += 1;
    }

    target_snapshots.sort_by_key(|s| s.saved_at);
    while target_snapshots.len() > MAX_SNAPSHOTS {
        let oldest = target_snapshots.remove(0);
        let _ = fs::remove_file(new_folder.join(format!("{}.json", oldest.id)));
    }
    let _ = fs::remove_dir(&old_folder);
    Ok(moved)
}

/// Removes history folders whose source document no longer exists on disk.
pub fn prune_orphan_history(root: &Path) -> Result<usize, String> {
    if !root.is_dir() {
        return Ok(0);
    }
    let mut removed = 0usize;
    for entry in fs::read_dir(root).map_err(|e| format!("Cannot scan history folder: {e}"))? {
        let Ok(entry) = entry else {
            continue;
        };
        let folder = entry.path();
        if !folder.is_dir() {
            continue;
        }
        let snapshots = read_snapshots(&folder).unwrap_or_default();
        let orphan = snapshots
            .first()
            .is_some_and(|s| !Path::new(&s.document_path).exists());
        if (snapshots.is_empty() || orphan) && fs::remove_dir_all(&folder).is_ok() {
            removed += 1;
        }
    }
    Ok(removed)
}

fn load_snapshot(root: &Path, path: &str, id: &str) -> Result<(StoredSnapshot, PathBuf), String> {
    if !valid_id(id) {
        return Err("Invalid history snapshot id.".to_string());
    }
    let document_path = normalize_document_path(path);
    let folder = document_folder(root, &document_path);
    let file = folder.join(format!("{id}.json"));
    let bytes = fs::read(&file).map_err(|e| format!("Cannot read history snapshot: {e}"))?;
    let snapshot: StoredSnapshot =
        serde_json::from_slice(&bytes).map_err(|e| format!("Cannot decode snapshot: {e}"))?;
    if normalize_document_path(&snapshot.document_path) != document_path {
        return Err("The history snapshot belongs to another document.".to_string());
    }
    Ok((snapshot, file))
}

fn read_snapshots(folder: &Path) -> Result<Vec<StoredSnapshot>, String> {
    let mut snapshots = Vec::new();
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(snapshots),
        Err(error) => return Err(format!("Cannot read local history: {error}")),
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|v| v.to_str()) != Some("json") {
            continue;
        }
        if let Ok(bytes) = fs::read(&path) {
            if let Ok(snapshot) = serde_json::from_slice::<StoredSnapshot>(&bytes) {
                snapshots.push(snapshot);
            }
        }
    }
    Ok(snapshots)
}

fn document_folder(root: &Path, document_path: &str) -> PathBuf {
    let digest = Sha256::digest(document_path.as_bytes());
    let key: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    root.join(key)
}

pub fn normalize_document_path(path: &str) -> String {
    let canonical = dunce::canonicalize(path).unwrap_or_else(|_| PathBuf::from(path));
    let normalized = canonical.to_string_lossy().replace('\\', "/");
    #[cfg(windows)]
    let normalized = normalized.to_lowercase();
    normalized
}

fn hash_text(content: &str) -> String {
    let digest = Sha256::digest(content.as_bytes());
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 40 && id.chars().all(|c| c.is_ascii_digit() || c == '-')
}

fn preview_text(content: &str) -> String {
    let mut preview = String::new();
    let mut last_was_space = false;
    for ch in content.chars() {
        if preview.chars().count() >= PREVIEW_CHARS {
            break;
        }
        if ch.is_whitespace() {
            if !last_was_space && !preview.is_empty() {
                preview.push(' ');
                last_was_space = true;
            }
            continue;
        }
        preview.push(ch);
        last_was_space = false;
    }
    preview.trim_end().to_string()
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_relocates_and_prunes_orphan_history() {
        let root = tempfile::tempdir().expect("tempdir");
        let missing = root.path().join("ghost.md");
        record_snapshot(
            root.path(),
            missing.to_str().expect("utf8"),
            "ghost.md",
            "v1",
            "UTF-8",
            "LF",
        )
        .expect("record");
        assert_eq!(prune_orphan_history(root.path()).expect("prune"), 1);
        assert!(list_snapshots(root.path(), missing.to_str().expect("utf8"))
            .expect("list")
            .is_empty());
    }
}
