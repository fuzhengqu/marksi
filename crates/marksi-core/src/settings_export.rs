use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const ZOOM_MIN: f32 = 0.8;
pub const ZOOM_MAX: f32 = 1.6;
pub const ZOOM_STEP: f32 = 0.1;

pub const EXPORT_PROFILES: [ExportProfile; 4] = [
    ExportProfile::Document,
    ExportProfile::Print,
    ExportProfile::Minimal,
    ExportProfile::Custom,
];
pub const EXPORT_PAGE_SIZES: [&str; 3] = ["a4", "letter", "legal"];
pub const EXPORT_ORIENTATIONS: [&str; 2] = ["portrait", "landscape"];
pub const EXPORT_MARGINS: [&str; 3] = ["normal", "narrow", "wide"];

pub fn clamp_zoom(value: f32) -> f32 {
    let safe = if value.is_finite() { value } else { 1.0 };
    let clamped = safe.clamp(ZOOM_MIN, ZOOM_MAX);
    (clamped * 100.0).round() / 100.0
}

pub fn step_zoom(current: f32, direction: i8) -> f32 {
    let delta = if direction >= 0 {
        ZOOM_STEP
    } else {
        -ZOOM_STEP
    };
    clamp_zoom(current + delta)
}

pub fn zoom_percent(value: f32) -> u16 {
    (clamp_zoom(value) * 100.0).round() as u16
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
    Sepia,
    Contrast,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ResolvedTheme {
    Light,
    Dark,
    Sepia,
    Contrast,
}

impl ThemeMode {
    pub fn normalize(value: &str) -> Self {
        match value {
            "light" => Self::Light,
            "dark" => Self::Dark,
            "sepia" => Self::Sepia,
            "contrast" => Self::Contrast,
            _ => Self::System,
        }
    }

    pub fn resolve(self, system_dark: bool) -> ResolvedTheme {
        match self {
            Self::System => {
                if system_dark {
                    ResolvedTheme::Dark
                } else {
                    ResolvedTheme::Light
                }
            }
            Self::Light => ResolvedTheme::Light,
            Self::Dark => ResolvedTheme::Dark,
            Self::Sepia => ResolvedTheme::Sepia,
            Self::Contrast => ResolvedTheme::Contrast,
        }
    }

    pub fn next_theme(self, system_dark: bool) -> ResolvedTheme {
        if self.resolve(system_dark).is_dark() {
            ResolvedTheme::Light
        } else {
            ResolvedTheme::Dark
        }
    }

    pub fn toggled(self, system_dark: bool) -> Self {
        self.next_theme(system_dark).into_mode()
    }
}

impl ResolvedTheme {
    pub fn is_dark(self) -> bool {
        matches!(self, Self::Dark | Self::Contrast)
    }

    pub fn theme_color(self) -> &'static str {
        match self {
            Self::Light => "#fbfbfa",
            Self::Dark => "#1d2024",
            Self::Sepia => "#f4ecd8",
            Self::Contrast => "#000000",
        }
    }

    pub fn into_mode(self) -> ThemeMode {
        match self {
            Self::Light => ThemeMode::Light,
            Self::Dark => ThemeMode::Dark,
            Self::Sepia => ThemeMode::Sepia,
            Self::Contrast => ThemeMode::Contrast,
        }
    }
}

impl From<ResolvedTheme> for ThemeMode {
    fn from(value: ResolvedTheme) -> Self {
        value.into_mode()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ViewMode {
    Source,
    #[default]
    Preview,
    Reading,
}

impl ViewMode {
    pub fn toggle(self) -> Self {
        if self == Self::Source {
            Self::Preview
        } else {
            Self::Source
        }
    }

    pub fn normalize(raw: &str) -> Self {
        match raw {
            "source" => Self::Source,
            "reading" => Self::Reading,
            _ => Self::Preview,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExportProfile {
    #[default]
    Document,
    Print,
    Minimal,
    Custom,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ExportOptions {
    pub profile: ExportProfile,
    pub use_front_matter: bool,
    pub include_metadata_tags: bool,
    pub include_document_info: bool,
    pub page_size: String,
    pub orientation: String,
    pub margin: String,
    pub header: String,
    pub footer: String,
}

impl Default for ExportOptions {
    fn default() -> Self {
        Self {
            profile: ExportProfile::Document,
            use_front_matter: true,
            include_metadata_tags: true,
            include_document_info: false,
            page_size: "a4".to_string(),
            orientation: "portrait".to_string(),
            margin: "normal".to_string(),
            header: String::new(),
            footer: String::new(),
        }
    }
}

impl ExportOptions {
    pub fn preset(profile: ExportProfile) -> Self {
        match profile {
            ExportProfile::Document => Self::default(),
            ExportProfile::Print => Self {
                profile: ExportProfile::Print,
                header: "{title}".to_string(),
                footer: "{page} / {pages}".to_string(),
                ..Self::default()
            },
            ExportProfile::Minimal => Self {
                profile: ExportProfile::Minimal,
                use_front_matter: false,
                include_metadata_tags: false,
                margin: "narrow".to_string(),
                ..Self::default()
            },
            ExportProfile::Custom => Self {
                profile: ExportProfile::Custom,
                ..Self::default()
            },
        }
    }

    pub fn normalized(mut self) -> Self {
        if !EXPORT_PAGE_SIZES.contains(&self.page_size.as_str()) {
            self.page_size = "a4".to_string();
        }
        if !EXPORT_ORIENTATIONS.contains(&self.orientation.as_str()) {
            self.orientation = "portrait".to_string();
        }
        if !EXPORT_MARGINS.contains(&self.margin.as_str()) {
            self.margin = "normal".to_string();
        }
        self.header = clean_template_str(&self.header);
        self.footer = clean_template_str(&self.footer);
        if self.profile != ExportProfile::Custom
            && !options_match_preset(&self, &Self::preset(self.profile))
        {
            self.profile = ExportProfile::Custom;
        }
        self
    }

    pub fn page_css(&self, title: &str) -> String {
        let normalized = self.clone().normalized();
        let size = match normalized.page_size.as_str() {
            "letter" => "Letter",
            "legal" => "Legal",
            _ => "A4",
        };
        let orient = normalized.orientation.as_str();
        let margin = match normalized.margin.as_str() {
            "narrow" => "10mm 12mm",
            "wide" => "26mm 24mm",
            _ => "18mm 16mm",
        };
        let mut boxes = String::new();
        let header = normalized.header.trim();
        let footer = normalized.footer.trim();
        if !header.is_empty() {
            boxes.push_str(&format!(
                "  @top-center {{\n    content: {};\n    color: #6f7378;\n    font-family: \"Segoe UI\", system-ui, sans-serif;\n    font-size: 9pt;\n  }}\n",
                css_content_expr(header, title)
            ));
        }
        if !footer.is_empty() {
            boxes.push_str(&format!(
                "  @bottom-center {{\n    content: {};\n    color: #6f7378;\n    font-family: \"Segoe UI\", system-ui, sans-serif;\n    font-size: 9pt;\n  }}\n",
                css_content_expr(footer, title)
            ));
        }
        format!("@page {{\n  size: {size} {orient};\n  margin: {margin};\n{boxes}}}")
    }
}

pub fn normalize_export_options(value: &Value) -> ExportOptions {
    let Some(obj) = value.as_object() else {
        return ExportOptions::default();
    };
    let defaults = ExportOptions::default();
    let profile = match obj.get("profile").and_then(Value::as_str) {
        Some("print") => ExportProfile::Print,
        Some("minimal") => ExportProfile::Minimal,
        Some("custom") => ExportProfile::Custom,
        _ => ExportProfile::Document,
    };
    let pick_str = |key: &str, allowed: &[&str], fallback: &str| -> String {
        obj.get(key)
            .and_then(Value::as_str)
            .filter(|v| allowed.contains(v))
            .unwrap_or(fallback)
            .to_string()
    };
    ExportOptions {
        profile,
        use_front_matter: obj
            .get("useFrontMatter")
            .and_then(Value::as_bool)
            .unwrap_or(defaults.use_front_matter),
        include_metadata_tags: obj
            .get("includeMetadataTags")
            .and_then(Value::as_bool)
            .unwrap_or(defaults.include_metadata_tags),
        include_document_info: obj
            .get("includeDocumentInfo")
            .and_then(Value::as_bool)
            .unwrap_or(defaults.include_document_info),
        page_size: pick_str("pageSize", &EXPORT_PAGE_SIZES, &defaults.page_size),
        orientation: pick_str("orientation", &EXPORT_ORIENTATIONS, &defaults.orientation),
        margin: pick_str("margin", &EXPORT_MARGINS, &defaults.margin),
        header: obj
            .get("header")
            .and_then(Value::as_str)
            .map(clean_template_str)
            .unwrap_or(defaults.header),
        footer: obj
            .get("footer")
            .and_then(Value::as_str)
            .map(clean_template_str)
            .unwrap_or(defaults.footer),
    }
    .normalized()
}

fn options_match_preset(a: &ExportOptions, b: &ExportOptions) -> bool {
    a.use_front_matter == b.use_front_matter
        && a.include_metadata_tags == b.include_metadata_tags
        && a.include_document_info == b.include_document_info
        && a.page_size == b.page_size
        && a.orientation == b.orientation
        && a.margin == b.margin
        && a.header == b.header
        && a.footer == b.footer
}

fn clean_template_str(raw: &str) -> String {
    raw.chars()
        .map(|c| {
            if (c as u32) <= 0x1f || c == '\u{7f}' {
                ' '
            } else {
                c
            }
        })
        .take(120)
        .collect()
}

fn collapse_whitespace(input: &str) -> String {
    input.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn css_escape_str(value: &str) -> String {
    format!(
        "\"{}\"",
        value
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace(['\r', '\n'], " ")
    )
}

fn css_content_expr(template: &str, title: &str) -> String {
    let mut parts = Vec::new();
    let mut rest = template;
    while !rest.is_empty() {
        let next_pos = ["{title}", "{page}", "{pages}"]
            .iter()
            .filter_map(|tok| rest.find(tok).map(|idx| (idx, *tok)))
            .min_by_key(|(idx, _)| *idx);
        match next_pos {
            Some((idx, tok)) => {
                let prefix = collapse_whitespace(&rest[..idx]);
                if !prefix.is_empty() {
                    parts.push(css_escape_str(&prefix));
                }
                match tok {
                    "{title}" => parts.push(css_escape_str(title)),
                    "{page}" => parts.push("counter(page)".to_string()),
                    "{pages}" => parts.push("counter(pages)".to_string()),
                    _ => {}
                }
                rest = &rest[idx + tok.len()..];
            }
            None => {
                let tail = collapse_whitespace(rest);
                if !tail.is_empty() {
                    parts.push(css_escape_str(&tail));
                }
                break;
            }
        }
    }
    if parts.is_empty() {
        "\"\"".to_string()
    } else {
        parts.join(" ")
    }
}
