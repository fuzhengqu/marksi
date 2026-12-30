use std::fs;
use std::path::{Path, PathBuf};

use gpui::Context;
use marksi_core::net_security::{
    fetch_remote_image_hardened, remote_image_cache_stem, MAX_REMOTE_IMAGE_BYTES,
};

use crate::app_state::StudioApp;

pub enum RemoteImageResolution {
    Cached(PathBuf),
    Pending,
    Unavailable,
}

const CACHE_EXTENSIONS: [&str; 8] = ["png", "jpg", "gif", "webp", "bmp", "ico", "svg", "avif"];

impl StudioApp {
    /// Resolves a Markdown image source to a remote URL: explicit http(s)
    /// sources are used directly, protocol-relative URLs become https, and
    /// relative paths join the optional `image_root_url` base.
    pub fn resolve_remote_image_url(&self, raw: &str) -> Option<String> {
        let trimmed = raw.trim();
        let lower = trimmed.to_ascii_lowercase();
        if lower.starts_with("http://") || lower.starts_with("https://") {
            return Some(trimmed.to_string());
        }
        if trimmed.starts_with("//") {
            return Some(format!("https:{}", trimmed));
        }
        let root = self.settings.image_root_url.trim().trim_end_matches('/');
        if root.is_empty() {
            return None;
        }
        Some(format!("{root}/{}", trimmed.trim_start_matches('/')))
    }

    pub fn remote_image_cache_dir(&self) -> PathBuf {
        self.data_dir.join("remote-image-cache")
    }

    fn cached_remote_image(&self, url: &str) -> Option<PathBuf> {
        let dir = self.remote_image_cache_dir();
        let stem = remote_image_cache_stem(url);
        CACHE_EXTENSIONS
            .iter()
            .map(|ext| dir.join(format!("{stem}.{ext}")))
            .find(|candidate| candidate.is_file())
    }

    /// Returns a cached file for a remote image, or schedules one hardened
    /// background download (SSRF-guarded, DNS-pinned, 10 MB cap, magic-byte
    /// MIME check) and reports `Pending` until it finishes.
    pub fn resolve_remote_image(
        &mut self,
        raw: &str,
        cx: &mut Context<Self>,
    ) -> RemoteImageResolution {
        let Some(url) = self.resolve_remote_image_url(raw) else {
            return RemoteImageResolution::Unavailable;
        };
        if let Some(path) = self.cached_remote_image(&url) {
            return RemoteImageResolution::Cached(path);
        }
        if self.remote_image_failures.contains(&url) {
            return RemoteImageResolution::Unavailable;
        }
        if self.remote_image_requests.insert(url.clone()) {
            let cache_dir = self.remote_image_cache_dir();
            cx.spawn(async move |this, cx| {
                let fetch_url = url.clone();
                let fetch_dir = cache_dir.clone();
                let result = cx
                    .background_executor()
                    .spawn(async move { fetch_and_store_remote_image(&fetch_url, &fetch_dir) })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.remote_image_requests.remove(&url);
                    if result.is_err() {
                        app.remote_image_failures.insert(url.clone());
                    }
                    cx.notify();
                });
            })
            .detach();
        }
        RemoteImageResolution::Pending
    }
}

fn fetch_and_store_remote_image(url: &str, cache_dir: &Path) -> Result<PathBuf, String> {
    let (bytes, mime) = fetch_remote_image_hardened(url, MAX_REMOTE_IMAGE_BYTES)?;
    let ext = match mime {
        "image/png" => "png",
        "image/jpeg" => "jpg",
        "image/gif" => "gif",
        "image/webp" => "webp",
        "image/bmp" => "bmp",
        "image/x-icon" => "ico",
        "image/svg+xml" => "svg",
        "image/avif" => "avif",
        _ => return Err("Unsupported remote image type.".to_string()),
    };
    fs::create_dir_all(cache_dir).map_err(|e| format!("Cannot create image cache: {e}"))?;
    let path = cache_dir.join(format!("{}.{ext}", remote_image_cache_stem(url)));
    let temp = cache_dir.join(format!("{}.{ext}.tmp", remote_image_cache_stem(url)));
    fs::write(&temp, &bytes).map_err(|e| format!("Cannot cache remote image: {e}"))?;
    fs::rename(&temp, &path).map_err(|e| format!("Cannot cache remote image: {e}"))?;
    Ok(path)
}
