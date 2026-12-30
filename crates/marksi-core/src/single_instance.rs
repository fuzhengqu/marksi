use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::security::{generate_csprng_token, is_unc_or_device_path, read_bounded_line};
use crate::workspace::is_text_file;

const LOCK_FILE: &str = "single-instance.json";
const CONNECT_TIMEOUT: Duration = Duration::from_millis(500);
const IO_TIMEOUT: Duration = Duration::from_secs(1);
const MAX_HANDOFF_BYTES: usize = 8 * 1024;
const MAX_CONCURRENT_HANDOFFS: usize = 4;
const MAX_CLAIM_ATTEMPTS: usize = 8;
const RETRY_DELAY: Duration = Duration::from_millis(60);

pub enum Claim {
    Primary(PrimaryInstance),
    Secondary,
    Unavailable,
}

pub struct PrimaryInstance {
    listener: TcpListener,
    token: String,
    lock_path: PathBuf,
}

#[derive(Serialize, Deserialize)]
struct LockInfo {
    token: String,
    port: u16,
}

#[derive(Serialize, Deserialize)]
struct Handoff {
    token: String,
    path: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct Ack {
    ok: bool,
}

impl Drop for PrimaryInstance {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.lock_path);
    }
}

pub fn app_data_dir(identifier: &str) -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .map(|base| base.join(identifier))
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Some(xdg) = std::env::var_os("XDG_DATA_HOME") {
            let path = PathBuf::from(xdg);
            if !path.as_os_str().is_empty() {
                return Some(path.join(identifier));
            }
        }
        std::env::var_os("HOME")
            .map(PathBuf::from)
            .map(|home| home.join(".local").join("share").join(identifier))
    }
}

pub fn app_cache_dir(identifier: &str) -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("LOCALAPPDATA")
            .or_else(|| std::env::var_os("APPDATA"))
            .map(PathBuf::from)
            .map(|base| base.join(identifier).join("cache"))
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Some(xdg) = std::env::var_os("XDG_CACHE_HOME") {
            let path = PathBuf::from(xdg);
            if !path.as_os_str().is_empty() {
                return Some(path.join(identifier));
            }
        }
        std::env::var_os("HOME")
            .map(PathBuf::from)
            .map(|home| home.join(".cache").join(identifier))
    }
}

pub fn claim(data_dir: &Path, startup_file: Option<&str>) -> Claim {
    if fs::create_dir_all(data_dir).is_err() {
        return Claim::Unavailable;
    }
    let lock_path = data_dir.join(LOCK_FILE);
    if forward(&lock_path, startup_file) {
        return Claim::Secondary;
    }

    let listener = match TcpListener::bind(("127.0.0.1", 0)) {
        Ok(listener) => listener,
        Err(_) => return Claim::Unavailable,
    };
    let port = match listener.local_addr() {
        Ok(address) => address.port(),
        Err(_) => return Claim::Unavailable,
    };
    let token = match generate_csprng_token() {
        Ok(token) => token,
        Err(_) => return Claim::Unavailable,
    };

    for _ in 0..MAX_CLAIM_ATTEMPTS {
        match write_lock(&lock_path, &token, port) {
            Ok(()) => {
                return Claim::Primary(PrimaryInstance {
                    listener,
                    token,
                    lock_path,
                });
            }
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                if forward(&lock_path, startup_file) {
                    return Claim::Secondary;
                }
                std::thread::sleep(RETRY_DELAY);
            }
            Err(_) => return Claim::Unavailable,
        }
    }

    let _ = fs::remove_file(&lock_path);
    match write_lock(&lock_path, &token, port) {
        Ok(()) => Claim::Primary(PrimaryInstance {
            listener,
            token,
            lock_path,
        }),
        Err(_) => Claim::Unavailable,
    }
}

impl PrimaryInstance {
    /// Starts the hardened loopback handoff listener. Connections are bounded in
    /// concurrency and byte length so local processes cannot OOM or stall the loop.
    pub fn start<F>(self, on_open: F) -> std::io::Result<()>
    where
        F: Fn(Option<String>) + Send + Sync + 'static,
    {
        let on_open = Arc::new(on_open);
        let active = Arc::new(AtomicUsize::new(0));
        let token = Arc::new(self.token.clone());
        let listener = self.listener.try_clone()?;

        std::thread::Builder::new()
            .name("marksi-single-instance".to_string())
            .spawn(move || {
                // Keep `_guard` alive for the listener thread's lifetime so Drop removes lock on exit.
                let _guard = self;
                for stream in listener.incoming() {
                    let Ok(mut stream) = stream else {
                        continue;
                    };
                    if active.load(Ordering::SeqCst) >= MAX_CONCURRENT_HANDOFFS {
                        let _ = write_ack(&mut stream, false);
                        continue;
                    }
                    active.fetch_add(1, Ordering::SeqCst);
                    let active_clone = Arc::clone(&active);
                    let token_clone = Arc::clone(&token);
                    let callback = Arc::clone(&on_open);
                    let _ = std::thread::Builder::new()
                        .name("marksi-handoff".to_string())
                        .spawn(move || {
                            let _ = serve(&mut stream, &token_clone, &*callback);
                            active_clone.fetch_sub(1, Ordering::SeqCst);
                        });
                }
            })?;
        Ok(())
    }
}

fn forward(lock_path: &Path, startup_file: Option<&str>) -> bool {
    let info = match fs::read_to_string(lock_path)
        .ok()
        .and_then(|text| serde_json::from_str::<LockInfo>(&text).ok())
    {
        Some(info) => info,
        None => return false,
    };
    let address = SocketAddr::from(([127, 0, 0, 1], info.port));
    let mut stream = match TcpStream::connect_timeout(&address, CONNECT_TIMEOUT) {
        Ok(stream) => stream,
        Err(_) => return false,
    };
    if stream.set_read_timeout(Some(IO_TIMEOUT)).is_err()
        || stream.set_write_timeout(Some(IO_TIMEOUT)).is_err()
    {
        return false;
    }
    let handoff = Handoff {
        token: info.token,
        path: startup_file.map(str::to_owned),
    };
    let Ok(payload) = serde_json::to_vec(&handoff) else {
        return false;
    };
    if payload.len() >= MAX_HANDOFF_BYTES {
        return false;
    }
    if stream.write_all(&payload).is_err()
        || stream.write_all(b"\n").is_err()
        || stream.flush().is_err()
    {
        return false;
    }
    let Ok(response) = read_bounded_line(&mut stream, 512) else {
        return false;
    };
    serde_json::from_str::<Ack>(response.trim())
        .map(|ack| ack.ok)
        .unwrap_or(false)
}

fn serve<F>(stream: &mut TcpStream, expected_token: &str, on_open: &F) -> std::io::Result<()>
where
    F: Fn(Option<String>),
{
    stream.set_read_timeout(Some(IO_TIMEOUT))?;
    stream.set_write_timeout(Some(IO_TIMEOUT))?;
    let line = match read_bounded_line(&mut *stream, MAX_HANDOFF_BYTES) {
        Ok(line) => line,
        Err(_) => {
            let _ = write_ack(stream, false);
            return Ok(());
        }
    };
    let handoff: Handoff = match serde_json::from_str(line.trim()) {
        Ok(handoff) => handoff,
        Err(_) => {
            write_ack(stream, false)?;
            return Ok(());
        }
    };
    if !constant_time_eq(handoff.token.as_bytes(), expected_token.as_bytes()) {
        write_ack(stream, false)?;
        return Ok(());
    }
    let path = handoff.path.filter(|path| valid_handoff_target(path));
    write_ack(stream, true)?;
    on_open(path);
    Ok(())
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&a, &b) in left.iter().zip(right.iter()) {
        diff |= a ^ b;
    }
    diff == 0
}

/// A forwarded startup target may be a folder (workspace) or a readable text
/// document. UNC/device paths are rejected before any filesystem probe.
fn valid_handoff_target(raw: &str) -> bool {
    if is_unc_or_device_path(raw) {
        return false;
    }
    let path = Path::new(raw);
    path.is_dir() || (path.is_file() && is_text_file(path))
}

fn write_lock(path: &Path, token: &str, port: u16) -> std::io::Result<()> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
    }
    let info = LockInfo {
        token: token.to_string(),
        port,
    };
    serde_json::to_writer(&mut file, &info)
        .map_err(|error| std::io::Error::new(ErrorKind::InvalidData, error))?;
    file.write_all(b"\n")?;
    file.sync_all()?;
    Ok(())
}

fn write_ack(stream: &mut TcpStream, ok: bool) -> std::io::Result<()> {
    let payload = serde_json::to_vec(&Ack { ok })
        .map_err(|error| std::io::Error::new(ErrorKind::InvalidData, error))?;
    stream.write_all(&payload)?;
    stream.write_all(b"\n")?;
    stream.flush()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn forwards_file_and_rejects_oversized_dos_stream() {
        let dir = tempfile::tempdir().expect("tempdir");
        let note = dir.path().join("hello.md");
        fs::write(&note, "# Hi\n").expect("write note");
        let primary = match claim(dir.path(), None) {
            Claim::Primary(primary) => primary,
            _ => panic!("expected primary"),
        };
        let lock_text = fs::read_to_string(dir.path().join(LOCK_FILE)).expect("lock");
        let info: LockInfo = serde_json::from_str(&lock_text).expect("lock json");
        assert_eq!(info.token.len(), 64);

        let (tx, rx) = mpsc::channel();
        primary
            .start(move |path| {
                let _ = tx.send(path);
            })
            .expect("start listener");

        // Attempt a 64 KiB line without newline (DoS attack).
        let mut rogue =
            TcpStream::connect(SocketAddr::from(([127, 0, 0, 1], info.port))).expect("connect");
        let _ = rogue.write_all(&vec![b'A'; 65_536]);
        let _ = rogue.shutdown(std::net::Shutdown::Write);
        drop(rogue);

        // Legitimate secondary launch must still succeed immediately.
        let second = claim(dir.path(), Some(note.to_str().expect("utf8")));
        assert!(matches!(second, Claim::Secondary));
        let received = rx.recv_timeout(Duration::from_secs(2)).expect("handoff");
        assert_eq!(received.as_deref(), Some(note.to_str().expect("utf8")));

        // Folder targets (workspaces) are forwarded as well.
        let folder = dir.path().join("vault");
        fs::create_dir_all(&folder).expect("vault");
        let third = claim(dir.path(), Some(folder.to_str().expect("utf8")));
        assert!(matches!(third, Claim::Secondary));
        let received = rx.recv_timeout(Duration::from_secs(2)).expect("folder");
        assert_eq!(received.as_deref(), Some(folder.to_str().expect("utf8")));
    }

    #[test]
    fn rejects_unc_device_and_non_text_handoffs() {
        assert!(!valid_handoff_target(r"\\server\share\note.md"));
        assert!(!valid_handoff_target(r"/\server\share\note.md"));
        assert!(!valid_handoff_target(r"\\?\C:\Windows\win.ini"));
        assert!(!valid_handoff_target(""));
        let dir = tempfile::tempdir().expect("tempdir");
        let binary = dir.path().join("image.png");
        fs::write(&binary, [0x89, b'P', b'N', b'G', 0]).expect("write png");
        assert!(!valid_handoff_target(&binary.to_string_lossy()));
        assert!(valid_handoff_target(&dir.path().to_string_lossy()));
    }
}
