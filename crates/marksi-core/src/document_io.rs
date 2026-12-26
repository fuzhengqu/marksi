use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use chardetng::EncodingDetector;
use encoding_rs::{Encoding, UTF_8};

use crate::document::{DocumentPayload, FileMeta, LineEnding, MAX_BINARY_EXPORT_BYTES};

pub fn read_document(path: &Path) -> Result<DocumentPayload, String> {
    let target = dunce::canonicalize(path)
        .map_err(|error| format!("Cannot open {}: {error}", path.display()))?;
    if !target.is_file() {
        return Err(format!("{} is not a file", target.display()));
    }
    let bytes =
        fs::read(&target).map_err(|error| format!("Cannot read {}: {error}", target.display()))?;
    let (content, encoding, has_bom, had_errors) = decode_bytes(&bytes);
    build_payload(&target, content, encoding, has_bom, had_errors)
}

pub fn read_document_with_encoding(path: &Path, encoding: &str) -> Result<DocumentPayload, String> {
    let target = dunce::canonicalize(path)
        .map_err(|error| format!("Cannot open {}: {error}", path.display()))?;
    if !target.is_file() {
        return Err(format!("{} is not a file", target.display()));
    }
    let encoding = Encoding::for_label(encoding.trim().as_bytes())
        .ok_or_else(|| format!("Unsupported encoding: {encoding}"))?;
    let bytes =
        fs::read(&target).map_err(|error| format!("Cannot read {}: {error}", target.display()))?;
    let has_bom = bom_matches(&bytes, encoding);
    let (decoded, _, had_errors) = encoding.decode(&bytes);
    build_payload(&target, decoded.into_owned(), encoding, has_bom, had_errors)
}

pub fn write_document(
    path: &Path,
    content: &str,
    encoding: &str,
    line_ending: LineEnding,
    has_bom: bool,
) -> Result<FileMeta, String> {
    let target = resolve_write_target(path)?;
    let normalized = normalize_newlines(content);
    let encoded = encode_text(
        &normalized,
        encoding,
        line_ending == LineEnding::Crlf,
        has_bom,
    )?;
    write_atomic(&target, &encoded)?;
    let metadata = fs::metadata(&target)
        .map_err(|error| format!("Cannot inspect {} after save: {error}", target.display()))?;
    Ok(FileMeta {
        path: target.to_string_lossy().into_owned(),
        size: metadata.len(),
        modified_ms: modified_ms(&metadata),
    })
}

pub fn write_export_bytes(path: &Path, bytes: &[u8]) -> Result<FileMeta, String> {
    if bytes.is_empty() {
        return Err("Export data is empty.".to_string());
    }
    if bytes.len() > MAX_BINARY_EXPORT_BYTES {
        return Err("Export data is larger than 128 MB.".to_string());
    }
    let target = resolve_write_target(path)?;
    write_atomic(&target, bytes)?;
    let metadata = fs::metadata(&target)
        .map_err(|error| format!("Cannot inspect {} after export: {error}", target.display()))?;
    Ok(FileMeta {
        path: target.to_string_lossy().into_owned(),
        size: metadata.len(),
        modified_ms: modified_ms(&metadata),
    })
}

pub fn decode_bytes(bytes: &[u8]) -> (String, &'static Encoding, bool, bool) {
    if let Some((encoding, _)) = Encoding::for_bom(bytes) {
        let (decoded, _, had_errors) = encoding.decode(bytes);
        return (decoded.into_owned(), encoding, true, had_errors);
    }
    let mut detector = EncodingDetector::new();
    detector.feed(bytes, true);
    let encoding = detector.guess(None, true);
    let (decoded, _, had_errors) = encoding.decode(bytes);
    (decoded.into_owned(), encoding, false, had_errors)
}

fn build_payload(
    target: &Path,
    content: String,
    encoding: &'static Encoding,
    has_bom: bool,
    had_errors: bool,
) -> Result<DocumentPayload, String> {
    let (normalized, line_ending) = normalize_line_endings(&content);
    let metadata = fs::metadata(target)
        .map_err(|error| format!("Cannot inspect {}: {error}", target.display()))?;
    Ok(DocumentPayload {
        path: target.to_string_lossy().into_owned(),
        content: normalized,
        encoding: encoding.name().to_string(),
        line_ending,
        has_bom,
        had_errors,
        size: metadata.len(),
        modified_ms: modified_ms(&metadata),
    })
}

fn bom_matches(bytes: &[u8], encoding: &'static Encoding) -> bool {
    match encoding.name() {
        "UTF-8" => bytes.starts_with(&[0xEF, 0xBB, 0xBF]),
        "UTF-16LE" => bytes.starts_with(&[0xFF, 0xFE]),
        "UTF-16BE" => bytes.starts_with(&[0xFE, 0xFF]),
        _ => false,
    }
}

fn encode_text(
    content: &str,
    encoding_label: &str,
    crlf: bool,
    has_bom: bool,
) -> Result<Vec<u8>, String> {
    let text = if crlf {
        content.replace('\n', "\r\n")
    } else {
        content.to_string()
    };
    let encoding = Encoding::for_label(encoding_label.as_bytes()).unwrap_or(UTF_8);
    let name = encoding.name();

    if name.eq_ignore_ascii_case("UTF-16LE") || name.eq_ignore_ascii_case("UTF-16BE") {
        let little_endian = name.eq_ignore_ascii_case("UTF-16LE");
        let mut output = Vec::with_capacity(text.len() * 2 + 2);
        if has_bom {
            output.extend_from_slice(if little_endian {
                &[0xFF, 0xFE]
            } else {
                &[0xFE, 0xFF]
            });
        }
        for unit in text.encode_utf16() {
            let bytes = if little_endian {
                unit.to_le_bytes()
            } else {
                unit.to_be_bytes()
            };
            output.extend_from_slice(&bytes);
        }
        return Ok(output);
    }

    let (encoded, _, had_errors) = encoding.encode(&text);
    if had_errors {
        return Err(format!(
            "Some characters cannot be represented in {name}. Save the file as UTF-8 instead."
        ));
    }
    let mut output = encoded.into_owned();
    if has_bom && name.eq_ignore_ascii_case("UTF-8") {
        output.splice(0..0, [0xEF, 0xBB, 0xBF]);
    }
    Ok(output)
}

pub fn normalize_newlines(content: &str) -> String {
    content.replace("\r\n", "\n").replace('\r', "\n")
}

pub fn normalize_line_endings(content: &str) -> (String, LineEnding) {
    let crlf = content.matches("\r\n").count();
    let lf = content.matches('\n').count().saturating_sub(crlf);
    let line_ending = if crlf > 0 && crlf >= lf {
        LineEnding::Crlf
    } else {
        LineEnding::Lf
    };
    (normalize_newlines(content), line_ending)
}

pub fn write_atomic(target: &Path, bytes: &[u8]) -> Result<(), String> {
    let parent = target
        .parent()
        .ok_or_else(|| format!("{} has no parent directory", target.display()))?;
    if !parent.is_dir() {
        return Err(format!("{} is not a directory", parent.display()));
    }
    let mut temp = tempfile::Builder::new()
        .prefix(".marksi-")
        .suffix(".tmp")
        .tempfile_in(parent)
        .map_err(|error| format!("Cannot create a temporary file: {error}"))?;
    temp.as_file_mut()
        .write_all(bytes)
        .map_err(|error| format!("Cannot write temporary file: {error}"))?;
    temp.as_file()
        .sync_all()
        .map_err(|error| format!("Cannot flush temporary file: {error}"))?;
    if let Ok(metadata) = fs::metadata(target) {
        let _ = fs::set_permissions(temp.path(), metadata.permissions());
    }
    let temp_path = temp
        .into_temp_path()
        .keep()
        .map_err(|error| format!("Cannot prepare temporary file: {error}"))?;
    if let Err(error) = replace_file(&temp_path, target) {
        let _ = fs::remove_file(&temp_path);
        return Err(format!("Cannot save {}: {error}", target.display()));
    }
    Ok(())
}

pub fn resolve_write_target(path: &Path) -> Result<PathBuf, String> {
    if path.exists() {
        return dunce::canonicalize(path)
            .map_err(|error| format!("Cannot resolve {}: {error}", path.display()));
    }
    let parent = path
        .parent()
        .ok_or_else(|| format!("{} has no parent directory", path.display()))?;
    let parent = dunce::canonicalize(parent)
        .map_err(|error| format!("Cannot resolve destination folder: {error}"))?;
    let name = path
        .file_name()
        .ok_or_else(|| format!("{} has no file name", path.display()))?;
    Ok(parent.join(name))
}

pub fn modified_ms(metadata: &fs::Metadata) -> Option<u64> {
    metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_millis() as u64)
}

pub fn should_skip_dir_name(name: &str) -> bool {
    matches!(
        name,
        ".git"
            | ".hg"
            | ".svn"
            | ".marksi"
            | "node_modules"
            | "target"
            | ".DS_Store"
            | "Thumbs.db"
            | "desktop.ini"
    )
}

#[cfg(windows)]
fn replace_file(source: &Path, destination: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{
        MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
    };

    let source: Vec<u16> = source
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let destination: Vec<u16> = destination
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let result = unsafe {
        MoveFileExW(
            source.as_ptr(),
            destination.as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    };
    if result == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

#[cfg(not(windows))]
fn replace_file(source: &Path, destination: &Path) -> io::Result<()> {
    fs::rename(source, destination)
}
