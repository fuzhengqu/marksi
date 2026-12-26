use std::path::Path;

/// Moves a file or directory to the operating system's Recycle Bin / Trash
/// rather than permanently unlinking it.
pub fn move_to_trash(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Err(format!("{} does not exist.", path.display()));
    }
    move_to_trash_impl(path)
}

#[cfg(windows)]
fn move_to_trash_impl(path: &Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::{
        SHFileOperationW, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, FO_DELETE,
        SHFILEOPSTRUCTW,
    };

    let canonical = dunce::canonicalize(path)
        .map_err(|error| format!("Cannot resolve {}: {error}", path.display()))?;
    // SHFileOperationW requires a double-NUL terminated UTF-16 path list.
    let mut wide: Vec<u16> = canonical.as_os_str().encode_wide().collect();
    wide.push(0);
    wide.push(0);

    let mut op = SHFILEOPSTRUCTW {
        hwnd: std::ptr::null_mut(),
        wFunc: FO_DELETE,
        pFrom: wide.as_ptr(),
        pTo: std::ptr::null(),
        fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_NOERRORUI | FOF_SILENT) as u16,
        fAnyOperationsAborted: 0,
        hNameMappings: std::ptr::null_mut(),
        lpszProgressTitle: std::ptr::null(),
    };

    let status = unsafe { SHFileOperationW(&mut op) };
    if status != 0 {
        return Err(format!(
            "Cannot move {} to the Recycle Bin (code {status}).",
            canonical.display()
        ));
    }
    if op.fAnyOperationsAborted != 0 {
        return Err("Move to Recycle Bin was aborted.".to_string());
    }
    Ok(())
}

#[cfg(not(windows))]
fn move_to_trash_impl(path: &Path) -> Result<(), String> {
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    let canonical = dunce::canonicalize(path)
        .map_err(|error| format!("Cannot resolve {}: {error}", path.display()))?;
    let data_home = std::env::var_os("XDG_DATA_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local").join("share"))
        })
        .ok_or_else(|| "Cannot locate the user Trash directory.".to_string())?;
    let trash_files = data_home.join("Trash").join("files");
    let trash_info = data_home.join("Trash").join("info");
    fs::create_dir_all(&trash_files)
        .map_err(|error| format!("Cannot create Trash files directory: {error}"))?;
    fs::create_dir_all(&trash_info)
        .map_err(|error| format!("Cannot create Trash info directory: {error}"))?;

    let base_name = canonical
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .ok_or_else(|| "Target has no filename.".to_string())?;
    let mut candidate = base_name.clone();
    let mut idx = 1usize;
    while trash_files.join(&candidate).exists()
        || trash_info.join(format!("{candidate}.trashinfo")).exists()
    {
        candidate = format!("{base_name}.{idx}");
        idx += 1;
        if idx > 10_000 {
            return Err("Cannot allocate a unique Trash entry name.".to_string());
        }
    }

    let now_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let encoded_path = percent_encode_path(&canonical.to_string_lossy());
    let info_content = format!(
        "[Trash Info]\nPath={encoded_path}\nDeletionDate={}\n",
        format_unix_seconds(now_secs)
    );
    let info_path = trash_info.join(format!("{candidate}.trashinfo"));
    fs::write(&info_path, info_content)
        .map_err(|error| format!("Cannot write Trash metadata: {error}"))?;
    if let Err(error) = fs::rename(&canonical, trash_files.join(&candidate)) {
        let _ = fs::remove_file(&info_path);
        return Err(format!(
            "Cannot move {} to Trash: {error}",
            canonical.display()
        ));
    }
    Ok(())
}

#[cfg(not(windows))]
fn percent_encode_path(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for byte in path.bytes() {
        let safe = byte.is_ascii_alphanumeric() || matches!(byte, b'/' | b'-' | b'_' | b'.' | b'~');
        if safe {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

#[cfg(not(windows))]
fn format_unix_seconds(secs: u64) -> String {
    // Simple UTC ISO-8601 formatter without external datetime dependency.
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let hour = rem / 3600;
    let minute = (rem % 3600) / 60;
    let second = rem % 60;
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    format!("{year:04}-{m:02}-{d:02}T{hour:02}:{minute:02}:{second:02}")
}
