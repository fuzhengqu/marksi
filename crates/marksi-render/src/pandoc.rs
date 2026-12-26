use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use base64::{engine::general_purpose::STANDARD, Engine as _};
use marksi_core::document::{resolve_write_target, write_atomic};
use marksi_core::security::TrustedToolsConfig;
use regex::Regex;

const MAX_DIAGNOSTIC_BYTES: usize = 4096;
const MAX_OUTPUT_BYTES: u64 = 256 * 1024 * 1024;
const MAX_IMPORT_BYTES: u64 = 64 * 1024 * 1024;
const MAX_EMBEDDED_MEDIA_BYTES: usize = 64 * 1024 * 1024;
const VERSION_TIMEOUT: Duration = Duration::from_secs(10);
const PANDOC_TIMEOUT: Duration = Duration::from_secs(180);
const CUSTOM_EXPORT_TIMEOUT: Duration = Duration::from_secs(60);

#[derive(Debug, Clone)]
pub struct PandocImportResult {
    pub content: String,
    pub media_count: usize,
}

/// Runs the user-authorized external custom export command from
/// `TrustedToolsConfig` directly (never through a shell).
pub fn run_trusted_custom_export(
    tools: &TrustedToolsConfig,
    html_output_path: &Path,
    document_path: Option<&Path>,
    title: &str,
) -> Result<i32, String> {
    let program = tools.custom_export_program.trim();
    if program.is_empty() {
        return Err("Configure a custom export command in Preferences first.".to_string());
    }
    let input_str = html_output_path.to_string_lossy();
    let doc_str = document_path
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    let args: Vec<String> = tools
        .custom_export_args
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|arg| {
            arg.replace("{input}", &input_str)
                .replace("{document}", &doc_str)
                .replace("{title}", title)
        })
        .collect();
    TrustedToolsConfig::validate_command(program, &args)?;
    let workdir = html_output_path.parent();
    let output = run_process(program, &args, workdir, CUSTOM_EXPORT_TIMEOUT)?;
    Ok(output.code)
}

pub fn detect_pandoc_version(tools: &TrustedToolsConfig) -> Result<String, String> {
    let program = pandoc_program(&tools.pandoc_path);
    let output = run_process(&program, &["--version".to_string()], None, VERSION_TIMEOUT)?;
    if output.code != 0 {
        return Err(format!(
            "Pandoc exited with code {}. {}",
            output.code, output.stderr
        ));
    }
    let version = output
        .stdout
        .lines()
        .find(|l| l.trim_start().to_lowercase().starts_with("pandoc "))
        .or_else(|| output.stdout.lines().next())
        .unwrap_or("Pandoc")
        .trim()
        .to_string();
    Ok(version)
}

pub fn pandoc_export(
    tools: &TrustedToolsConfig,
    content: &str,
    document_path: Option<&Path>,
    output_path: &Path,
    format: &str,
) -> Result<u64, String> {
    if content.trim().is_empty() {
        return Err("There is nothing to export yet.".to_string());
    }
    let (writer, ext, standalone) = writer_for(format)?;
    let target = resolve_write_target(output_path)?;
    let target_ext = target
        .extension()
        .and_then(|v| v.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if target_ext != ext {
        return Err(format!("Pandoc output must use the .{ext} extension."));
    }

    let tmp = tempfile::tempdir().map_err(|e| format!("Cannot create temp folder: {e}"))?;
    let input = tmp.path().join("input.md");
    fs::write(&input, content.as_bytes()).map_err(|e| format!("Cannot write input: {e}"))?;
    let out = tmp.path().join(format!("output.{ext}"));
    let resource_dir: PathBuf = document_path
        .and_then(Path::parent)
        .filter(|p| p.is_dir())
        .map(Path::to_path_buf)
        .unwrap_or_else(|| tmp.path().to_path_buf());

    let mut args = vec![
        "--from=markdown+tex_math_dollars+task_lists+strikeout".to_string(),
        format!("--to={writer}"),
        format!("--output={}", out.to_string_lossy()),
        format!("--resource-path={}", resource_dir.to_string_lossy()),
    ];
    if standalone {
        args.push("--standalone".to_string());
    }
    args.push(input.to_string_lossy().into_owned());

    let program = pandoc_program(&tools.pandoc_path);
    let res = run_process(&program, &args, Some(tmp.path()), PANDOC_TIMEOUT)?;
    if res.code != 0 {
        return Err(format!(
            "Pandoc exited with code {}. {}",
            res.code, res.stderr
        ));
    }
    let meta = fs::metadata(&out).map_err(|e| format!("Pandoc did not produce output: {e}"))?;
    if meta.len() == 0 || meta.len() > MAX_OUTPUT_BYTES {
        return Err("Pandoc produced an empty or oversized file.".to_string());
    }
    let bytes = fs::read(&out).map_err(|e| format!("Cannot read Pandoc output: {e}"))?;
    write_atomic(&target, &bytes)?;
    Ok(bytes.len() as u64)
}

pub fn pandoc_import(
    tools: &TrustedToolsConfig,
    input_path: &Path,
) -> Result<PandocImportResult, String> {
    let input =
        dunce::canonicalize(input_path).map_err(|e| format!("Cannot open Pandoc input: {e}"))?;
    if !input.is_file() {
        return Err("Pandoc input is not a file.".to_string());
    }
    let ext = input
        .extension()
        .and_then(|v| v.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let format = match ext.as_str() {
        "docx" => "docx",
        "odt" => "odt",
        "epub" => "epub",
        "rtf" => "rtf",
        "html" | "htm" => "html",
        _ => return Err(format!("Unsupported Pandoc import format: .{ext}")),
    };
    let resource_dir = input
        .parent()
        .filter(|p| p.is_dir())
        .ok_or_else(|| "Pandoc input has no parent folder.".to_string())?;
    let tmp = tempfile::tempdir().map_err(|e| format!("Cannot create temp folder: {e}"))?;
    let out = tmp.path().join("output.md");
    let args = vec![
        format!("--from={format}"),
        "--to=markdown+pipe_tables+task_lists+strikeout".to_string(),
        format!("--output={}", out.to_string_lossy()),
        "--extract-media=media".to_string(),
        format!("--resource-path={}", resource_dir.to_string_lossy()),
        input.to_string_lossy().into_owned(),
    ];
    let program = pandoc_program(&tools.pandoc_path);
    let res = run_process(&program, &args, Some(tmp.path()), PANDOC_TIMEOUT)?;
    if res.code != 0 {
        return Err(format!(
            "Pandoc exited with code {}. {}",
            res.code, res.stderr
        ));
    }
    let meta = fs::metadata(&out).map_err(|e| format!("Pandoc did not write Markdown: {e}"))?;
    if meta.len() == 0 || meta.len() > MAX_IMPORT_BYTES {
        return Err("Pandoc import produced an empty or oversized file.".to_string());
    }
    let markdown = fs::read_to_string(&out).map_err(|e| format!("Cannot read Markdown: {e}"))?;
    let (content, media_count) = embed_extracted_media(&markdown, &tmp.path().join("media"));
    Ok(PandocImportResult {
        content,
        media_count,
    })
}

fn embed_extracted_media(markdown: &str, media_root: &Path) -> (String, usize) {
    let re = Regex::new(r"\]\(<(media/[^>]+)>|\]\((media/[^)\s]+)").expect("media re");
    let mut embedded_bytes = 0usize;
    let mut count = 0usize;
    let content = re
        .replace_all(markdown, |caps: &regex::Captures| {
            let Some(rel_raw) = caps.get(1).or_else(|| caps.get(2)).map(|m| m.as_str()) else {
                return caps[0].to_string();
            };
            let rel = rel_raw.strip_prefix("media/").unwrap_or("");
            if rel.is_empty() {
                return caps[0].to_string();
            }
            let Ok(root) = dunce::canonicalize(media_root) else {
                return caps[0].to_string();
            };
            let Ok(file) = dunce::canonicalize(media_root.join(rel.replace("%20", " "))) else {
                return caps[0].to_string();
            };
            if !file.starts_with(&root) || !file.is_file() {
                return caps[0].to_string();
            }
            let Ok(bytes) = fs::read(&file) else {
                return caps[0].to_string();
            };
            if bytes.is_empty()
                || bytes.len() > MAX_EMBEDDED_MEDIA_BYTES.saturating_sub(embedded_bytes)
            {
                return caps[0].to_string();
            }
            let Some(mime) = marksi_core::security::sniff_safe_image_mime(&bytes) else {
                return caps[0].to_string();
            };
            embedded_bytes += bytes.len();
            count += 1;
            format!("](data:{mime};base64,{}", STANDARD.encode(bytes))
        })
        .into_owned();
    (content, count)
}

fn pandoc_program(raw: &str) -> String {
    let t = raw.trim();
    if t.is_empty() {
        "pandoc".to_string()
    } else {
        t.to_string()
    }
}

fn writer_for(format: &str) -> Result<(&'static str, &'static str, bool), String> {
    match format {
        "docx" => Ok(("docx", "docx", false)),
        "odt" => Ok(("odt", "odt", false)),
        "epub" => Ok(("epub", "epub", false)),
        "latex" => Ok(("latex", "tex", true)),
        "rtf" => Ok(("rtf", "rtf", true)),
        _ => Err(format!("Unsupported Pandoc format: {format}")),
    }
}

struct ProcessOutput {
    code: i32,
    stdout: String,
    stderr: String,
}

fn run_process(
    program: &str,
    args: &[String],
    working_dir: Option<&Path>,
    timeout: Duration,
) -> Result<ProcessOutput, String> {
    TrustedToolsConfig::validate_command(program, args)?;
    let mut cmd = Command::new(program);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(dir) = working_dir {
        cmd.current_dir(dir);
    }
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Cannot start process {program}: {e}"))?;
    let stdout = child.stdout.take().ok_or("Cannot read stdout.")?;
    let stderr = child.stderr.take().ok_or("Cannot read stderr.")?;
    let out_h = std::thread::spawn(move || read_limited(stdout, MAX_DIAGNOSTIC_BYTES));
    let err_h = std::thread::spawn(move || read_limited(stderr, MAX_DIAGNOSTIC_BYTES));

    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s,
            Ok(None) => {
                if started.elapsed() >= timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = out_h.join();
                    let _ = err_h.join();
                    return Err(format!("Process timed out after {}s.", timeout.as_secs()));
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("Cannot wait for process: {e}"));
            }
        }
    };
    Ok(ProcessOutput {
        code: status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out_h.join().unwrap_or_default())
            .trim()
            .to_string(),
        stderr: String::from_utf8_lossy(&err_h.join().unwrap_or_default())
            .trim()
            .to_string(),
    })
}

fn read_limited<R: Read>(mut reader: R, limit: usize) -> Vec<u8> {
    let mut buf = Vec::new();
    let _ = reader.by_ref().take(limit as u64).read_to_end(&mut buf);
    buf
}
