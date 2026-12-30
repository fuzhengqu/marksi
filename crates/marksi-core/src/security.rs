use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use url::Url;

use crate::document::write_atomic;
pub use crate::net_security::*;

const BLOCKED_SHELL_EXECUTABLES: &[&str] = &[
    "cmd",
    "cmd.exe",
    "powershell",
    "powershell.exe",
    "pwsh",
    "pwsh.exe",
    "sh",
    "bash",
    "zsh",
    "dash",
    "fish",
    "wsl",
    "wsl.exe",
    "cscript",
    "cscript.exe",
    "wscript",
    "wscript.exe",
    "mshta",
    "mshta.exe",
    "rundll32",
    "rundll32.exe",
];

/// Machine-local trusted external tool paths persisted ONLY in the OS user
/// configuration directory, never read from untrusted workspace files.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrustedToolsConfig {
    #[serde(default)]
    pub pandoc_path: String,
    #[serde(default)]
    pub custom_export_program: String,
    #[serde(default)]
    pub custom_export_args: String,
}

impl TrustedToolsConfig {
    pub fn config_path() -> Option<PathBuf> {
        #[cfg(target_os = "windows")]
        let base = std::env::var_os("APPDATA").map(PathBuf::from)?;

        #[cfg(not(target_os = "windows"))]
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;

        Some(base.join("marksi").join("trusted-tools.json"))
    }

    pub fn load() -> Self {
        Self::config_path()
            .map(|path| Self::load_from(&path))
            .unwrap_or_default()
    }

    pub fn load_from(path: &Path) -> Self {
        fs::read_to_string(path)
            .ok()
            .and_then(|raw| serde_json::from_str::<Self>(&raw).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> Result<(), String> {
        let path = Self::config_path()
            .ok_or_else(|| "Cannot locate user configuration directory.".to_string())?;
        self.save_to(&path)
    }

    pub fn save_to(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Cannot create config directory: {e}"))?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Cannot serialize trusted tools config: {e}"))?;
        write_atomic(path, json.as_bytes())
    }

    pub fn validate_command(program: &str, args: &[String]) -> Result<(), String> {
        let trimmed = program.trim();
        if trimmed.is_empty() {
            return Err("External program path cannot be empty.".to_string());
        }
        if trimmed.chars().any(char::is_control) {
            return Err("External program path contains forbidden control characters.".to_string());
        }
        if is_unc_or_device_path(trimmed) {
            return Err("UNC and Windows device paths are blocked for external tools.".to_string());
        }
        let stem = trimmed
            .split(['/', '\\'])
            .rfind(|part| !part.is_empty())
            .unwrap_or(trimmed)
            .trim_end_matches([' ', '.'])
            .to_ascii_lowercase();
        if BLOCKED_SHELL_EXECUTABLES.contains(&stem.as_str()) {
            return Err(format!(
                "Shell interpreter '{stem}' is blocked. Specify the target executable directly."
            ));
        }
        for arg in args {
            if arg.contains('\0') || arg.contains('\r') || arg.contains('\n') {
                return Err(
                    "External command arguments cannot contain NUL or newline characters."
                        .to_string(),
                );
            }
        }
        Ok(())
    }
}

/// Detects Windows UNC (`\\server\share`), SMB URL (`file://server/share`),
/// device (`\\.\`, `\\?\`), network-relative (`//server/share`), mixed-slash,
/// and percent-encoded variants BEFORE any filesystem call occurs.
pub fn is_unc_or_device_path(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return false;
    }
    let decoded_once = percent_decode_ascii_lossy(trimmed);
    let decoded_twice = percent_decode_ascii_lossy(&decoded_once);
    for candidate in [trimmed, decoded_once.as_str(), decoded_twice.as_str()] {
        let c = candidate.trim();
        let bytes = c.as_bytes();
        if bytes.len() >= 2 && is_slash(bytes[0]) && is_slash(bytes[1]) {
            return true;
        }
        let lower = c.to_ascii_lowercase();
        if lower.starts_with("\\\\?\\") || lower.starts_with("\\\\.\\") {
            return true;
        }
        if let Some(after_file) = lower.strip_prefix("file:") {
            let after_slashes = after_file.trim_start_matches(['/', '\\']);
            let leading_slashes = after_file.bytes().take_while(|&b| is_slash(b)).count();
            if leading_slashes >= 4 {
                return true;
            }
            if leading_slashes == 2 {
                let host = after_slashes.split(['/', '\\']).next().unwrap_or_default();
                let is_drive = host.len() == 2
                    && host.as_bytes()[0].is_ascii_alphabetic()
                    && host.as_bytes()[1] == b':';
                if !host.is_empty() && host != "localhost" && !is_drive {
                    return true;
                }
            }
            if after_slashes.starts_with("\\\\")
                || after_slashes.starts_with("//")
                || after_slashes.starts_with("unc/")
                || after_slashes.starts_with("unc\\")
            {
                return true;
            }
        }
    }
    false
}

fn is_slash(b: u8) -> bool {
    b == b'/' || b == b'\\'
}

fn percent_decode_ascii_lossy(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((hi << 4) | lo);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// Validates and canonicalizes a local asset path, blocking UNC/device paths
/// and enforcing strict containment inside the active document, workspace, or image root.
pub fn validate_local_asset_path(
    raw: &str,
    doc_dir: Option<&Path>,
    workspace_root: Option<&Path>,
    image_root: Option<&Path>,
) -> Result<PathBuf, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.contains('\0') {
        return Err("Invalid empty or malformed asset path.".to_string());
    }
    if is_unc_or_device_path(trimmed) {
        return Err("Blocked UNC/SMB or device path.".to_string());
    }
    let stripped = trimmed.split(['?', '#']).next().unwrap_or(trimmed).trim();
    let decoded = percent_decode_ascii_lossy(stripped);
    if is_unc_or_device_path(&decoded) || decoded.contains('\0') {
        return Err("Blocked UNC/SMB or malformed asset path.".to_string());
    }
    let normalized = strip_local_file_scheme(&decoded)?;
    let raw_path = PathBuf::from(&normalized);

    let allowed_roots: Vec<PathBuf> = [workspace_root, doc_dir, image_root]
        .into_iter()
        .flatten()
        .filter_map(|root| dunce::canonicalize(root).ok())
        .collect();
    if allowed_roots.is_empty() {
        return Err(
            "Local asset access denied without an active document, workspace, or image root."
                .to_string(),
        );
    }

    let candidates: Vec<PathBuf> = if raw_path.is_absolute() {
        vec![raw_path]
    } else {
        let mut list = Vec::new();
        if let Some(dir) = doc_dir {
            list.push(dir.join(&raw_path));
        }
        if let Some(img_root) = image_root {
            list.push(img_root.join(&raw_path));
        }
        if let Some(ws) = workspace_root {
            list.push(ws.join(&raw_path));
        }
        list
    };

    for candidate in candidates {
        let Ok(canonical) = dunce::canonicalize(&candidate) else {
            continue;
        };
        if !canonical.is_file() {
            continue;
        }
        if allowed_roots.iter().any(|root| canonical.starts_with(root)) {
            return Ok(canonical);
        }
        return Err(
            "Blocked local asset outside the active workspace or document root.".to_string(),
        );
    }

    Err("Local asset not found within allowed roots.".to_string())
}

fn strip_local_file_scheme(raw: &str) -> Result<String, String> {
    if !raw.to_ascii_lowercase().starts_with("file:") {
        return Ok(raw.to_string());
    }
    let parsed = Url::parse(raw).map_err(|e| format!("Invalid file URL: {e}"))?;
    if let Some(host) = parsed.host_str() {
        if !host.is_empty() && !host.eq_ignore_ascii_case("localhost") {
            return Err("Blocked remote file:// host.".to_string());
        }
    }
    parsed
        .to_file_path()
        .map(|p| p.to_string_lossy().into_owned())
        .map_err(|_| "Cannot convert file URL to local path.".to_string())
}

/// Generates a 256-bit cryptographically random hex token from OS CSPRNG.
pub fn generate_csprng_token() -> Result<String, String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|e| format!("OS CSPRNG error: {e}"))?;
    let mut out = String::with_capacity(64);
    for b in bytes {
        out.push_str(&format!("{b:02x}"));
    }
    Ok(out)
}

/// Reads a single UTF-8 line capped at `max_bytes`, rejecting oversized lines
/// without unbounded allocation (defeating loopback OOM DoS).
pub fn read_bounded_line<R: Read>(reader: &mut R, max_bytes: usize) -> io::Result<String> {
    let mut buf = Vec::with_capacity(max_bytes.min(1024));
    let mut limited = reader.take((max_bytes + 1) as u64);
    let mut byte = [0u8; 1];
    loop {
        match limited.read(&mut byte)? {
            0 => break,
            _ => {
                buf.push(byte[0]);
                if buf.len() > max_bytes {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "Line exceeded maximum permitted byte length",
                    ));
                }
                if byte[0] == b'\n' {
                    break;
                }
            }
        }
    }
    String::from_utf8(buf)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, format!("Invalid UTF-8: {e}")))
}
