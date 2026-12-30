use std::collections::{BTreeMap, HashSet};

use serde_json::Value;

pub const SHORTCUT_GROUPS: [&str; 4] = ["File", "View", "Editing", "Writing"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShortcutDefinition {
    pub id: &'static str,
    pub label: &'static str,
    pub group: &'static str,
    pub default_binding: &'static str,
}

/// Exact 23 application shortcuts matching `main:src/lib/shortcuts.ts`.
pub const SHORTCUT_DEFINITIONS: [ShortcutDefinition; 23] = [
    ShortcutDefinition {
        id: "new",
        label: "New document",
        group: "File",
        default_binding: "Ctrl+N",
    },
    ShortcutDefinition {
        id: "newWindow",
        label: "New window",
        group: "File",
        default_binding: "Ctrl+Shift+N",
    },
    ShortcutDefinition {
        id: "open",
        label: "Open file",
        group: "File",
        default_binding: "Ctrl+O",
    },
    ShortcutDefinition {
        id: "openFolder",
        label: "Open folder",
        group: "File",
        default_binding: "Ctrl+Shift+O",
    },
    ShortcutDefinition {
        id: "save",
        label: "Save",
        group: "File",
        default_binding: "Ctrl+S",
    },
    ShortcutDefinition {
        id: "saveAs",
        label: "Save as",
        group: "File",
        default_binding: "Ctrl+Shift+S",
    },
    ShortcutDefinition {
        id: "quickOpen",
        label: "Quick open",
        group: "File",
        default_binding: "Ctrl+P",
    },
    ShortcutDefinition {
        id: "searchWorkspace",
        label: "Search in folder",
        group: "File",
        default_binding: "Ctrl+Shift+F",
    },
    ShortcutDefinition {
        id: "insertImage",
        label: "Insert image",
        group: "Editing",
        default_binding: "Ctrl+Shift+I",
    },
    ShortcutDefinition {
        id: "find",
        label: "Find in document",
        group: "Editing",
        default_binding: "Ctrl+F",
    },
    ShortcutDefinition {
        id: "replace",
        label: "Replace in document",
        group: "Editing",
        default_binding: "Ctrl+H",
    },
    ShortcutDefinition {
        id: "copyMarkdown",
        label: "Copy as Markdown",
        group: "Editing",
        default_binding: "Ctrl+Alt+C",
    },
    ShortcutDefinition {
        id: "copyHtml",
        label: "Copy as HTML",
        group: "Editing",
        default_binding: "Ctrl+Alt+H",
    },
    ShortcutDefinition {
        id: "copyText",
        label: "Copy as plain text",
        group: "Editing",
        default_binding: "Ctrl+Alt+P",
    },
    ShortcutDefinition {
        id: "toggleSidebar",
        label: "Toggle sidebar",
        group: "View",
        default_binding: "Ctrl+Shift+B",
    },
    ShortcutDefinition {
        id: "toggleView",
        label: "Toggle source and preview",
        group: "View",
        default_binding: "Ctrl+/",
    },
    ShortcutDefinition {
        id: "zoomIn",
        label: "Zoom in",
        group: "View",
        default_binding: "Ctrl+=",
    },
    ShortcutDefinition {
        id: "zoomOut",
        label: "Zoom out",
        group: "View",
        default_binding: "Ctrl+-",
    },
    ShortcutDefinition {
        id: "zoomReset",
        label: "Reset zoom",
        group: "View",
        default_binding: "Ctrl+0",
    },
    ShortcutDefinition {
        id: "settings",
        label: "Preferences",
        group: "View",
        default_binding: "Ctrl+,",
    },
    ShortcutDefinition {
        id: "focusMode",
        label: "Focus mode",
        group: "Writing",
        default_binding: "Ctrl+Alt+F",
    },
    ShortcutDefinition {
        id: "typewriterMode",
        label: "Typewriter mode",
        group: "Writing",
        default_binding: "Ctrl+Alt+T",
    },
    ShortcutDefinition {
        id: "readOnly",
        label: "Read-only mode",
        group: "Writing",
        default_binding: "Ctrl+Alt+R",
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShortcutKeyEvent<'a> {
    pub key: &'a str,
    pub ctrl: bool,
    pub meta: bool,
    pub alt: bool,
    pub shift: bool,
}

pub fn default_shortcuts() -> BTreeMap<String, String> {
    SHORTCUT_DEFINITIONS
        .iter()
        .map(|def| (def.id.to_string(), def.default_binding.to_string()))
        .collect()
}

fn normalize_key(key: &str) -> Option<String> {
    if key == " " || key == "Spacebar" || key.eq_ignore_ascii_case("space") {
        return Some("Space".to_string());
    }
    if key == "+" {
        return Some("=".to_string());
    }
    if key.chars().count() == 1 {
        return Some(key.to_uppercase());
    }
    let bytes = key.as_bytes();
    if (bytes.len() == 2 || bytes.len() == 3)
        && bytes[0].eq_ignore_ascii_case(&b'f')
        && bytes[1..].iter().all(u8::is_ascii_digit)
    {
        return Some(key.to_ascii_uppercase());
    }
    None
}

pub fn event_to_shortcut(event: &ShortcutKeyEvent<'_>) -> Option<String> {
    if !event.ctrl && !event.meta {
        return None;
    }
    let key = normalize_key(event.key)?;
    let mut parts = vec!["Ctrl".to_string()];
    if event.alt {
        parts.push("Alt".to_string());
    }
    if event.shift && key != "=" {
        parts.push("Shift".to_string());
    }
    parts.push(key);
    Some(parts.join("+"))
}

pub fn is_valid_binding(binding: &str) -> bool {
    if binding.is_empty() {
        return true;
    }
    let parts: Vec<&str> = binding.split('+').collect();
    if parts.len() < 2 || parts[0] != "Ctrl" {
        return false;
    }
    let key = parts[parts.len() - 1];
    if key.is_empty() || matches!(key, "Ctrl" | "Alt" | "Shift") {
        return false;
    }
    let modifiers = &parts[1..parts.len() - 1];
    let mut seen = HashSet::new();
    modifiers
        .iter()
        .all(|&part| matches!(part, "Alt" | "Shift") && seen.insert(part))
}

pub fn normalize_shortcuts(input: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    let mut result = BTreeMap::new();
    let mut used = HashSet::new();
    for def in &SHORTCUT_DEFINITIONS {
        let mut binding = input
            .get(def.id)
            .filter(|candidate| is_valid_binding(candidate))
            .cloned()
            .unwrap_or_else(|| def.default_binding.to_string());
        if !binding.is_empty() && used.contains(&binding) {
            binding.clear();
        }
        if !binding.is_empty() {
            used.insert(binding.clone());
        }
        result.insert(def.id.to_string(), binding);
    }
    result
}

pub fn normalize_shortcuts_value(value: Option<&Value>) -> BTreeMap<String, String> {
    let Some(obj) = value.and_then(Value::as_object) else {
        return default_shortcuts();
    };
    let mut raw = BTreeMap::new();
    for def in &SHORTCUT_DEFINITIONS {
        if let Some(candidate) = obj.get(def.id).and_then(Value::as_str) {
            raw.insert(def.id.to_string(), candidate.to_string());
        }
    }
    normalize_shortcuts(&raw)
}

pub fn conflict_label(
    shortcuts: &BTreeMap<String, String>,
    id: &str,
    binding: &str,
) -> Option<&'static str> {
    if binding.is_empty() {
        return None;
    }
    SHORTCUT_DEFINITIONS
        .iter()
        .find(|def| def.id != id && shortcuts.get(def.id).map(String::as_str) == Some(binding))
        .map(|def| def.label)
}

pub fn shortcut_for_event(
    shortcuts: &BTreeMap<String, String>,
    event: &ShortcutKeyEvent<'_>,
) -> Option<&'static str> {
    let binding = event_to_shortcut(event)?;
    SHORTCUT_DEFINITIONS
        .iter()
        .find(|def| shortcuts.get(def.id).map(String::as_str) == Some(binding.as_str()))
        .map(|def| def.id)
}
