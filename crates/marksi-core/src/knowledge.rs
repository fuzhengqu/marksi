use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::document::decode_bytes;
use crate::strict_markdown::{extract_front_matter, first_level_heading};
use crate::workspace::list_workspace_files;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WikiLink {
    pub raw: String,
    pub target: String,
    pub heading: Option<String>,
    pub alias: Option<String>,
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BacklinkMention {
    pub source_path: String,
    pub source_title: String,
    pub line: usize,
    pub snippet: String,
    pub linked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoteRecord {
    pub path: String,
    pub relative_path: String,
    pub stem: String,
    pub title: String,
    pub aliases: Vec<String>,
    pub headings: Vec<(u8, String)>,
    pub tags: Vec<String>,
    pub wikilinks: Vec<WikiLink>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TagTreeNode {
    pub segment: String,
    pub full_tag: String,
    pub notes: Vec<String>,
    pub children: BTreeMap<String, TagTreeNode>,
}

/// Workspace-wide Obsidian-grade knowledge graph: `[[WikiLinks]]`, linked and
/// unlinked Backlinks, and hierarchical `#tag/subtag` tree.
#[derive(Debug, Clone, Default)]
pub struct KnowledgeIndex {
    pub notes: Vec<NoteRecord>,
    pub tag_tree: BTreeMap<String, TagTreeNode>,
}

impl KnowledgeIndex {
    pub fn build(workspace_root: &Path) -> Result<Self, String> {
        let files = list_workspace_files(workspace_root, None)?;
        let mut notes = Vec::with_capacity(files.len());
        for file in files {
            let Ok(bytes) = fs::read(&file.path) else {
                continue;
            };
            let (content, _, _, _) = decode_bytes(&bytes);
            notes.push(parse_note_record(&file.path, &file.relative_path, &content));
        }
        let tag_tree = build_tag_tree(&notes);
        Ok(Self { notes, tag_tree })
    }

    pub fn update_note(&mut self, path: &str, relative_path: &str, content: &str) {
        let record = parse_note_record(path, relative_path, content);
        if let Some(existing) = self
            .notes
            .iter_mut()
            .find(|n| same_note_path(&n.path, path))
        {
            *existing = record;
        } else {
            self.notes.push(record);
        }
        self.tag_tree = build_tag_tree(&self.notes);
    }

    /// Resolves `[[target]]` (matching exact stem, relative path without `.md`,
    /// title, or alias case-insensitively).
    pub fn resolve_wikilink(&self, target: &str) -> Option<&NoteRecord> {
        let wanted = target.trim().trim_end_matches(".md").to_lowercase();
        if wanted.is_empty() {
            return None;
        }
        self.notes.iter().find(|note| {
            note.stem.to_lowercase() == wanted
                || note.relative_path.trim_end_matches(".md").to_lowercase() == wanted
                || note.title.to_lowercase() == wanted
                || note.aliases.iter().any(|a| a.to_lowercase() == wanted)
        })
    }

    /// Computes incoming Linked Mentions (`[[...]]`) and Unlinked Mentions
    /// (plain text mentions of the note's stem/title/aliases) for `target_path`.
    pub fn backlinks_for(&self, target_path: &str) -> Vec<BacklinkMention> {
        let Some(target) = self
            .notes
            .iter()
            .find(|n| same_note_path(&n.path, target_path))
        else {
            return Vec::new();
        };

        let mut match_names: Vec<String> = vec![target.stem.clone(), target.title.clone()];
        match_names.extend(target.aliases.clone());
        match_names.retain(|name| name.chars().count() >= 2);
        let lowered_names: Vec<String> = match_names
            .iter()
            .map(|n| n.to_lowercase())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();

        let mut mentions = Vec::new();
        for note in &self.notes {
            if same_note_path(&note.path, target_path) {
                continue;
            }
            let Ok(bytes) = fs::read(&note.path) else {
                continue;
            };
            let (content, _, _, _) = decode_bytes(&bytes);
            let lines: Vec<&str> = content.lines().collect();

            let mut linked_lines = BTreeSet::new();
            for link in &note.wikilinks {
                if self
                    .resolve_wikilink(&link.target)
                    .is_some_and(|resolved| same_note_path(&resolved.path, target_path))
                {
                    linked_lines.insert(link.line);
                    let snippet = lines
                        .get(link.line.saturating_sub(1))
                        .copied()
                        .unwrap_or("")
                        .trim()
                        .chars()
                        .take(160)
                        .collect();
                    mentions.push(BacklinkMention {
                        source_path: note.path.clone(),
                        source_title: note.title.clone(),
                        line: link.line,
                        snippet,
                        linked: true,
                    });
                }
            }

            // Unlinked mentions outside fenced code blocks.
            let mut in_fence = false;
            for (idx, line) in lines.iter().enumerate() {
                let trimmed = line.trim_start();
                if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
                    in_fence = !in_fence;
                    continue;
                }
                let line_no = idx + 1;
                if in_fence || linked_lines.contains(&line_no) {
                    continue;
                }
                let lower_line = line.to_lowercase();
                if lowered_names.iter().any(|name| lower_line.contains(name)) {
                    mentions.push(BacklinkMention {
                        source_path: note.path.clone(),
                        source_title: note.title.clone(),
                        line: line_no,
                        snippet: line.trim().chars().take(160).collect(),
                        linked: false,
                    });
                }
            }
        }
        mentions
    }

    pub fn notes_with_tag(&self, tag_prefix: &str) -> Vec<&NoteRecord> {
        let wanted = tag_prefix.trim_start_matches('#').to_lowercase();
        self.notes
            .iter()
            .filter(|note| {
                note.tags.iter().any(|t| {
                    let tl = t.to_lowercase();
                    tl == wanted || tl.starts_with(&format!("{wanted}/"))
                })
            })
            .collect()
    }

    pub fn all_tags(&self) -> Vec<String> {
        let mut set = BTreeSet::new();
        for note in &self.notes {
            for tag in &note.tags {
                set.insert(tag.clone());
            }
        }
        set.into_iter().collect()
    }
}

pub fn extract_wikilinks(content: &str) -> Vec<WikiLink> {
    parse_note_record("", "", content).wikilinks
}

pub fn parse_note_record(path: &str, relative_path: &str, content: &str) -> NoteRecord {
    let stem = Path::new(path)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| relative_path.to_string());
    let fm = extract_front_matter(content);
    let title = fm
        .as_ref()
        .and_then(|f| f.metadata.get("title").cloned())
        .filter(|s| !s.trim().is_empty())
        .or_else(|| first_level_heading(content))
        .unwrap_or_else(|| stem.clone());

    let mut aliases = Vec::new();
    let mut tags_set = BTreeSet::new();
    if let Some(ref front) = fm {
        if let Some(raw_aliases) = front
            .metadata
            .get("aliases")
            .or(front.metadata.get("alias"))
        {
            for alias in raw_aliases
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                aliases.push(alias.to_string());
            }
        }
        if let Some(raw_tags) = front.metadata.get("tags").or(front.metadata.get("tag")) {
            for tag in raw_tags
                .split([',', ' '])
                .map(|s| s.trim().trim_start_matches('#'))
                .filter(|s| !s.is_empty())
            {
                tags_set.insert(tag.to_string());
            }
        }
    }

    let (headings, wikilinks, inline_tags) =
        scan_body_knowledge(content, fm.map(|f| f.line_count).unwrap_or(0));
    for tag in inline_tags {
        tags_set.insert(tag);
    }

    NoteRecord {
        path: path.to_string(),
        relative_path: relative_path.to_string(),
        stem,
        title,
        aliases,
        headings,
        tags: tags_set.into_iter().collect(),
        wikilinks,
    }
}

fn scan_body_knowledge(
    content: &str,
    skip_lines: usize,
) -> (Vec<(u8, String)>, Vec<WikiLink>, Vec<String>) {
    let wikilink_re = Regex::new(r"\[\[([^\]\r\n]+)\]\]").expect("wikilink re");
    let tag_re = Regex::new(r"(?:^|[\s(（【\[])#([\p{L}\p{N}_][\p{L}\p{N}_/\-]*)").expect("tag re");

    let mut headings = Vec::new();
    let mut wikilinks = Vec::new();
    let mut tags = Vec::new();
    let mut in_fence = false;

    for (idx, raw_line) in content.lines().enumerate() {
        if idx < skip_lines {
            continue;
        }
        let line = raw_line.trim_end_matches('\r');
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        // ATX Heading
        let hashes = trimmed.chars().take_while(|&c| c == '#').count();
        if (1..=6).contains(&hashes) {
            if let Some(rest) = trimmed[hashes..].strip_prefix(' ') {
                let text = rest.trim().trim_end_matches('#').trim();
                if !text.is_empty() {
                    headings.push((hashes as u8, text.to_string()));
                }
            }
        }

        // Remove inline code spans before scanning wikilinks and tags.
        let cleaned = strip_inline_code(line);
        for cap in wikilink_re.captures_iter(&cleaned) {
            let raw = cap[1].trim().to_string();
            let (target_and_heading, alias) = match raw.split_once('|') {
                Some((left, right)) => (left.trim(), Some(right.trim().to_string())),
                None => (raw.as_str(), None),
            };
            let (target, heading) = match target_and_heading.split_once('#') {
                Some((t, h)) => (t.trim().to_string(), Some(h.trim().to_string())),
                None => (target_and_heading.trim().to_string(), None),
            };
            if !target.is_empty() {
                wikilinks.push(WikiLink {
                    raw,
                    target,
                    heading,
                    alias,
                    line: idx + 1,
                });
            }
        }

        for cap in tag_re.captures_iter(&cleaned) {
            let tag = cap[1].trim_end_matches('/');
            // Skip pure hex colors like #2f6f62 or #fff.
            if !tag.is_empty() && !is_hex_color(tag) {
                tags.push(tag.to_string());
            }
        }
    }

    (headings, wikilinks, tags)
}

fn strip_inline_code(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut in_code = false;
    for ch in line.chars() {
        if ch == '`' {
            in_code = !in_code;
            continue;
        }
        if !in_code {
            out.push(ch);
        }
    }
    out
}

fn is_hex_color(tag: &str) -> bool {
    matches!(tag.len(), 3 | 6 | 8) && tag.chars().all(|c| c.is_ascii_hexdigit())
}

fn build_tag_tree(notes: &[NoteRecord]) -> BTreeMap<String, TagTreeNode> {
    let mut roots: BTreeMap<String, TagTreeNode> = BTreeMap::new();
    for note in notes {
        for tag in &note.tags {
            let segments: Vec<&str> = tag.split('/').filter(|s| !s.is_empty()).collect();
            if segments.is_empty() {
                continue;
            }
            insert_tag_path(&mut roots, &segments, "", &note.path);
        }
    }
    roots
}

fn insert_tag_path(
    map: &mut BTreeMap<String, TagTreeNode>,
    segments: &[&str],
    prefix: &str,
    note_path: &str,
) {
    let first = segments[0];
    let full = if prefix.is_empty() {
        first.to_string()
    } else {
        format!("{prefix}/{first}")
    };
    let node = map.entry(first.to_string()).or_insert_with(|| TagTreeNode {
        segment: first.to_string(),
        full_tag: full.clone(),
        notes: Vec::new(),
        children: BTreeMap::new(),
    });
    if !node.notes.iter().any(|p| p == note_path) {
        node.notes.push(note_path.to_string());
    }
    if segments.len() > 1 {
        insert_tag_path(&mut node.children, &segments[1..], &full, note_path);
    }
}

fn same_note_path(a: &str, b: &str) -> bool {
    let normalize = |path: &str| path.replace('\\', "/").to_lowercase();
    if normalize(a) == normalize(b) {
        return true;
    }
    match (dunce::canonicalize(a), dunce::canonicalize(b)) {
        (Ok(left), Ok(right)) => {
            normalize(&left.to_string_lossy()) == normalize(&right.to_string_lossy())
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_wikilinks_backlinks_and_nested_tag_tree() {
        let dir = tempfile::tempdir().expect("tempdir");
        let rust_note = dir.path().join("Rust Guide.md");
        let app_note = dir.path().join("Architecture.md");
        fs::write(
            &rust_note,
            "---\ntags: [dev/rust, design]\n---\n# Rust Guide\nSee [[Architecture#Core|Core Arch]] and #dev/gpui.\n",
        )
        .expect("write rust note");
        fs::write(
            &app_note,
            "# Architecture\n## Core\nReferences [[Rust Guide]] directly.\nAlso mentions Rust Guide unlinked.\nColor #2f6f62 ignored.\n",
        )
        .expect("write app note");

        let index = KnowledgeIndex::build(dir.path()).expect("build index");
        assert_eq!(index.notes.len(), 2);
        assert!(index.resolve_wikilink("Architecture").is_some());
        let backlinks = index.backlinks_for(rust_note.to_str().expect("utf8"));
        assert!(backlinks.iter().any(|m| m.linked));
        assert!(backlinks.iter().any(|m| !m.linked));
        let noncanonical = rust_note
            .parent()
            .expect("parent")
            .join(".")
            .join("Rust Guide.md");
        let alias_backlinks = index.backlinks_for(noncanonical.to_str().expect("utf8"));
        assert!(alias_backlinks.iter().any(|m| m.linked));
        assert_eq!(index.notes_with_tag("dev").len(), 1);
        assert!(index.tag_tree.contains_key("dev"));
        assert!(!index.tag_tree.contains_key("2f6f62"));
    }
}
