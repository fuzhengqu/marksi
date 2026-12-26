use std::fs;
use std::path::Path;

use regex::RegexBuilder;
use walkdir::{DirEntry, WalkDir};

use crate::document::{decode_bytes, should_skip_dir_name};
use crate::workspace::{is_text_file, SearchMatch};

const MAX_SEARCH_FILE_BYTES: u64 = 2 * 1024 * 1024;
const DEFAULT_MATCH_LIMIT: usize = 200;
const MAX_MATCH_LIMIT: usize = 500;
const PREVIEW_CHARS: usize = 160;

/// Unicode-safe workspace full-text search. Uses `regex::RegexBuilder` with
/// Unicode case-folding so matched byte offsets are ALWAYS valid UTF-8 char
/// boundaries in the original `line` (preventing panics on `İ`, `ẞ`, `K`).
pub fn search_workspace(
    root: &Path,
    query: &str,
    case_sensitive: bool,
    max_results: Option<usize>,
) -> Result<Vec<SearchMatch>, String> {
    if query.is_empty() {
        return Ok(Vec::new());
    }
    let root = dunce::canonicalize(root)
        .map_err(|error| format!("Cannot open folder {}: {error}", root.display()))?;
    if !root.is_dir() {
        return Err(format!("{} is not a folder", root.display()));
    }
    let limit = max_results
        .unwrap_or(DEFAULT_MATCH_LIMIT)
        .clamp(1, MAX_MATCH_LIMIT);
    let pattern = RegexBuilder::new(&regex::escape(query))
        .case_insensitive(!case_sensitive)
        .unicode(true)
        .build()
        .map_err(|error| format!("Invalid search query: {error}"))?;

    let mut matches = Vec::new();
    for entry in WalkDir::new(&root)
        .follow_links(false)
        .into_iter()
        .filter_entry(|entry| !is_skipped_dir(entry))
        .flatten()
    {
        if matches.len() >= limit {
            break;
        }
        if !entry.file_type().is_file() || !is_text_file(entry.path()) {
            continue;
        }
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        if metadata.len() > MAX_SEARCH_FILE_BYTES {
            continue;
        }
        let Ok(bytes) = fs::read(entry.path()) else {
            continue;
        };
        let (content, _, _, _) = decode_bytes(&bytes);
        let relative = entry
            .path()
            .strip_prefix(&root)
            .unwrap_or(entry.path())
            .to_string_lossy()
            .replace('\\', "/");
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path().to_string_lossy().into_owned();

        for (index, raw_line) in content.lines().enumerate() {
            if matches.len() >= limit {
                break;
            }
            let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
            let Some(found) = pattern.find(line) else {
                continue;
            };
            matches.push(SearchMatch {
                path: path.clone(),
                name: name.clone(),
                relative_path: relative.clone(),
                line: index + 1,
                column: line[..found.start()].chars().count() + 1,
                preview: preview_line(line),
            });
        }
    }
    Ok(matches)
}

fn is_skipped_dir(entry: &DirEntry) -> bool {
    entry.depth() > 0
        && entry.file_type().is_dir()
        && should_skip_dir_name(&entry.file_name().to_string_lossy())
}

fn preview_line(line: &str) -> String {
    let trimmed = line.trim();
    let mut preview: String = trimmed.chars().take(PREVIEW_CHARS).collect();
    if trimmed.chars().count() > PREVIEW_CHARS {
        preview.push('…');
    }
    preview
}
