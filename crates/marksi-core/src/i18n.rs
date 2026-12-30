use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::{i18n_en, i18n_zh_hans, i18n_zh_hant};

/// Interface languages in display order (matching `main:src/lib/language.ts`).
pub const LANGUAGES: [Language; 3] = [Language::ZhHans, Language::ZhHant, Language::En];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Language {
    #[default]
    ZhHans,
    ZhHant,
    En,
}

impl Serialize for Language {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.code())
    }
}

impl<'de> Deserialize<'de> for Language {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        normalize_language(&raw).ok_or_else(|| {
            serde::de::Error::custom(format!(
                "unsupported language '{raw}'; expected \"zh-Hans\", \"zh-Hant\", or \"en\""
            ))
        })
    }
}

impl Language {
    pub fn code(self) -> &'static str {
        match self {
            Self::ZhHans => "zh-Hans",
            Self::ZhHant => "zh-Hant",
            Self::En => "en",
        }
    }

    pub fn display_label(self) -> &'static str {
        match self {
            Self::ZhHans => "简体中文",
            Self::ZhHant => "繁體中文",
            Self::En => "English",
        }
    }

    /// Locale identifier for Intl-style formatters (`zh-CN`, `zh-TW`, `en`).
    pub fn intl_locale(self) -> &'static str {
        match self {
            Self::ZhHans => "zh-CN",
            Self::ZhHant => "zh-TW",
            Self::En => "en",
        }
    }

    pub fn untitled_filename(self) -> &'static str {
        match self {
            Self::ZhHans | Self::ZhHant => "未命名.md",
            Self::En => "Untitled.md",
        }
    }

    /// Value for the exported HTML `lang` attribute.
    pub fn document_language(self) -> &'static str {
        self.code()
    }

    pub fn parse(raw: &str) -> Option<Self> {
        normalize_language(raw)
    }

    /// Detects the preferred interface language from environment locale
    /// variables, falling back to Simplified Chinese (`zh-Hans`).
    pub fn from_system_locale() -> Self {
        let mut candidates = Vec::new();
        for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Ok(val) = std::env::var(var) {
                let cleaned = strip_locale_encoding(&val);
                if !cleaned.is_empty() {
                    candidates.push(cleaned);
                }
            }
        }
        if let Ok(val) = std::env::var("LANGUAGE") {
            for part in val.split(':') {
                let cleaned = strip_locale_encoding(part);
                if !cleaned.is_empty() {
                    candidates.push(cleaned);
                }
            }
        }
        detect_language(&candidates)
    }
}

fn strip_locale_encoding(raw: &str) -> String {
    raw.trim()
        .split(['.', '@'])
        .next()
        .unwrap_or_default()
        .trim()
        .to_string()
}

/// Returns true only for exact canonical language codes (`zh-Hans`, `zh-Hant`, `en`).
pub fn is_language(value: &str) -> bool {
    matches!(value, "zh-Hans" | "zh-Hant" | "en")
}

/// Maps persisted, legacy (`zh-CN`, `zh-TW`), and full BCP-47 language tags
/// (`zh-Hant-TW`, `en-US`, `zh_CN`) to a supported interface language.
pub fn normalize_language(value: &str) -> Option<Language> {
    let tag = value.trim().replace('_', "-").to_ascii_lowercase();
    if tag.is_empty() {
        return None;
    }
    if tag == "en" || tag.starts_with("en-") {
        return Some(Language::En);
    }
    if tag == "zh" || tag.starts_with("zh-") {
        let mut parts = tag.split('-');
        let _zh = parts.next();
        let second = parts.next();
        let is_trad_region = matches!(second, Some("tw" | "hk" | "mo"));
        let has_hant = second == Some("hant") || parts.any(|p| p == "hant");
        return Some(if is_trad_region || has_hant {
            Language::ZhHant
        } else {
            Language::ZhHans
        });
    }
    None
}

/// Picks the first supported interface language from a locale list.
/// Unsupported or empty lists fall back to Simplified Chinese (`zh-Hans`).
pub fn detect_language<S: AsRef<str>>(locales: &[S]) -> Language {
    for locale in locales {
        if let Some(language) = normalize_language(locale.as_ref()) {
            return language;
        }
    }
    Language::ZhHans
}

pub fn system_language() -> Language {
    Language::from_system_locale()
}

pub fn intl_locale(language: Language) -> &'static str {
    language.intl_locale()
}

pub fn untitled_name(language: Language) -> &'static str {
    language.untitled_filename()
}

pub fn document_language(language: Language) -> &'static str {
    language.document_language()
}

/// Looks up a UI string using the original fallback chain:
/// - `En`: English source key
/// - `ZhHans`: `zh-Hans` -> English source key
/// - `ZhHant`: `zh-Hant` -> `zh-Hans` -> English source key
pub fn tr(lang: Language, key: &str) -> String {
    lookup_template(lang, key).to_string()
}

/// Looks up a UI string and performs single-pass `{key}` interpolation.
pub fn tr_fmt(lang: Language, key: &str, args: &[(&str, &str)]) -> String {
    let template = lookup_template(lang, key);
    if args.is_empty() {
        return template.to_string();
    }
    interpolate(template, args)
}

/// Alias matching `main:src/i18n/dictionary.ts` `translate(language, text, replacements)`.
pub fn translate(lang: Language, key: &str, replacements: &[(&str, &str)]) -> String {
    tr_fmt(lang, key, replacements)
}

/// Looks up a single editor search-panel phrase with `zh-Hant -> zh-Hans -> en` fallback.
pub fn search_phrase(lang: Language, key: &str) -> String {
    match lang {
        Language::En => key.to_string(),
        Language::ZhHans => i18n_zh_hans::lookup_search(key).unwrap_or(key).to_string(),
        Language::ZhHant => i18n_zh_hant::lookup_search(key)
            .or_else(|| i18n_zh_hans::lookup_search(key))
            .unwrap_or(key)
            .to_string(),
    }
}

/// Returns the merged editor search-panel phrases map for `language`
/// (empty for `En`, matching `main:src/i18n/dictionary.ts`).
pub fn search_phrases(lang: Language) -> BTreeMap<&'static str, &'static str> {
    let mut merged = BTreeMap::new();
    match lang {
        Language::En => {}
        Language::ZhHans => {
            for &(k, v) in i18n_zh_hans::search_entries() {
                merged.insert(k, v);
            }
        }
        Language::ZhHant => {
            for &(k, v) in i18n_zh_hans::search_entries() {
                merged.insert(k, v);
            }
            for &(k, v) in i18n_zh_hant::search_entries() {
                merged.insert(k, v);
            }
        }
    }
    merged
}

/// Returns all canonical English dictionary keys in original order.
pub fn all_keys() -> Vec<&'static str> {
    i18n_en::all_keys()
}

/// Returns all canonical editor search phrase keys in original order.
pub fn all_search_keys() -> &'static [&'static str] {
    i18n_en::search_keys()
}

/// Returns raw locale entries for parity auditing and tests.
pub fn locale_entries(lang: Language) -> Vec<(&'static str, &'static str)> {
    match lang {
        Language::En => i18n_en::all_keys().into_iter().map(|k| (k, k)).collect(),
        Language::ZhHans => i18n_zh_hans::all_entries(),
        Language::ZhHant => i18n_zh_hant::all_entries(),
    }
}

/// Returns raw locale search entries for parity auditing and tests.
pub fn locale_search_entries(lang: Language) -> Vec<(&'static str, &'static str)> {
    match lang {
        Language::En => i18n_en::search_keys().iter().map(|&k| (k, k)).collect(),
        Language::ZhHans => i18n_zh_hans::search_entries().to_vec(),
        Language::ZhHant => i18n_zh_hant::search_entries().to_vec(),
    }
}

fn lookup_template(lang: Language, key: &str) -> &str {
    match lang {
        Language::En => key,
        Language::ZhHans => i18n_zh_hans::lookup(key).unwrap_or(key),
        Language::ZhHant => i18n_zh_hant::lookup(key)
            .or_else(|| i18n_zh_hans::lookup(key))
            .unwrap_or(key),
    }
}

/// Single-pass `{name}` placeholder replacement matching `/\{(\w+)\}/g`.
fn interpolate(template: &str, replacements: &[(&str, &str)]) -> String {
    let bytes = template.as_bytes();
    let mut out = String::with_capacity(template.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'{' {
            let start = i + 1;
            let mut end = start;
            while end < bytes.len() && is_word_byte(bytes[end]) {
                end += 1;
            }
            if end > start && end < bytes.len() && bytes[end] == b'}' {
                let name = &template[start..end];
                if let Some(&(_, value)) = replacements.iter().find(|&&(k, _)| k == name) {
                    out.push_str(value);
                } else {
                    out.push_str(&template[i..=end]);
                }
                i = end + 1;
                continue;
            }
        }
        let ch = template[i..].chars().next().expect("valid utf8 boundary");
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}
