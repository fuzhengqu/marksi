use std::io::Read;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, ToSocketAddrs};
use std::time::Duration;

use ureq::config::Config;
use ureq::http::Uri;
use ureq::unversioned::resolver::{ArrayVec, ResolvedSocketAddrs, Resolver};
use ureq::unversioned::transport::DefaultConnector;
use url::{Host, Url};

pub const MAX_REMOTE_IMAGE_BYTES: usize = 10 * 1024 * 1024;
const MAX_REDIRECTS: usize = 3;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(8);
const GLOBAL_TIMEOUT: Duration = Duration::from_secs(20);

/// Stable SHA-256 cache stem for a remote image URL.
pub fn remote_image_cache_stem(url: &str) -> String {
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(url.as_bytes());
    let mut out = String::with_capacity(64);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// Returns `true` if `ip` belongs to loopback, private, link-local, CGNAT,
/// multicast, documentation, broadcast, unspecified, or IPv4-mapped private space.
pub fn is_private_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_private_ipv4(v4),
        IpAddr::V6(v6) => is_private_ipv6(v6),
    }
}

fn is_private_ipv4(v4: Ipv4Addr) -> bool {
    let [a, b, c, _] = v4.octets();
    v4.is_loopback()
        || v4.is_private()
        || v4.is_link_local()
        || v4.is_broadcast()
        || v4.is_multicast()
        || v4.is_unspecified()
        || a == 0
        || (a == 100 && (64..=127).contains(&b))
        || (a == 192 && b == 0 && c == 0)
        || (a == 192 && b == 0 && c == 2)
        || (a == 198 && (18..=19).contains(&b))
        || (a == 198 && b == 51 && c == 100)
        || (a == 203 && b == 0 && c == 113)
        || a >= 240
}

fn is_private_ipv6(v6: Ipv6Addr) -> bool {
    if let Some(mapped) = v6.to_ipv4_mapped() {
        return is_private_ipv4(mapped);
    }
    let seg = v6.segments();
    v6.is_loopback()
        || v6.is_unspecified()
        || v6.is_multicast()
        || (seg[0] & 0xfe00) == 0xfc00
        || (seg[0] & 0xffc0) == 0xfe80
        || (seg[0] & 0xffc0) == 0xfec0
        || (seg[0] == 0x2001 && seg[1] == 0x0db8)
        || (seg[0] == 0 && seg[1] == 0 && seg[2] == 0 && seg[3] == 0 && seg[4] == 0 && seg[5] == 0)
}

/// Validates that a remote image URL uses HTTP(S), has no embedded credentials,
/// and does not target localhost, local domains, or private/reserved IP literals.
pub fn validate_remote_url(raw: &str) -> Result<Url, String> {
    let url = Url::parse(raw.trim()).map_err(|e| format!("Invalid URL: {e}"))?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(format!("Unsupported URL scheme '{}'.", url.scheme()));
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err("Credentials in remote image URLs are not permitted.".to_string());
    }
    match url.host() {
        Some(Host::Ipv4(v4)) => {
            if is_private_ipv4(v4) {
                return Err("Blocked private or reserved IPv4 address.".to_string());
            }
        }
        Some(Host::Ipv6(v6)) => {
            if is_private_ipv6(v6) {
                return Err("Blocked private or reserved IPv6 address.".to_string());
            }
        }
        Some(Host::Domain(domain)) => {
            let lower = domain.trim_end_matches('.').to_ascii_lowercase();
            if lower.is_empty()
                || lower == "localhost"
                || lower.ends_with(".localhost")
                || lower.ends_with(".local")
                || lower.ends_with(".internal")
                || lower.ends_with(".home.arpa")
            {
                return Err(format!("Blocked local host '{lower}'."));
            }
        }
        None => return Err("URL is missing a host.".to_string()),
    }
    Ok(url)
}

/// Magic-byte image MIME sniffer (ignores untrusted HTTP `Content-Type` headers).
/// Accepts raster image signatures and static script-free SVG only.
pub fn sniff_safe_image_mime(bytes: &[u8]) -> Option<&'static str> {
    if bytes.len() >= 8 && bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some("image/png");
    }
    if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        return Some("image/jpeg");
    }
    if bytes.len() >= 6 && (bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a")) {
        return Some("image/gif");
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some("image/webp");
    }
    if bytes.len() >= 26 && &bytes[0..2] == b"BM" {
        return Some("image/bmp");
    }
    if bytes.len() >= 4 && bytes[0..4] == [0x00, 0x00, 0x01, 0x00] {
        return Some("image/x-icon");
    }
    if bytes.len() >= 12
        && &bytes[4..8] == b"ftyp"
        && (&bytes[8..12] == b"avif" || &bytes[8..12] == b"avis")
    {
        return Some("image/avif");
    }
    if let Ok(text) = std::str::from_utf8(bytes) {
        let trimmed = text.trim_start_matches('\u{feff}').trim_start();
        let lower = trimmed.to_ascii_lowercase();
        if (lower.starts_with("<svg") || (lower.starts_with("<?xml") && lower.contains("<svg")))
            && is_safe_svg_text(&lower)
        {
            return Some("image/svg+xml");
        }
    }
    None
}

fn is_safe_svg_text(lower: &str) -> bool {
    const FORBIDDEN_PATTERNS: &[&str] = &[
        "<script",
        "</script",
        "<foreignobject",
        "<iframe",
        "<object",
        "<embed",
        "javascript:",
        "vbscript:",
        "data:text/html",
        "onload",
        "onerror",
        "onclick",
        "onmouseover",
        "onfocus",
        "onbegin",
    ];
    if FORBIDDEN_PATTERNS.iter().any(|p| lower.contains(p)) {
        return false;
    }
    let mut rest = lower;
    while let Some(pos) = rest.find("href") {
        rest = &rest[pos + 4..];
        let trimmed = rest.trim_start();
        if let Some(after_eq) = trimmed.strip_prefix('=') {
            let val = after_eq
                .trim_start()
                .trim_start_matches(['"', '\''])
                .trim_start();
            if val.starts_with("http://")
                || val.starts_with("https://")
                || val.starts_with("file:")
                || val.starts_with("//")
                || val.starts_with("\\\\")
            {
                return false;
            }
        }
    }
    true
}

#[derive(Debug)]
struct PinnedResolver {
    addrs: Vec<SocketAddr>,
}

impl Resolver for PinnedResolver {
    fn resolve(
        &self,
        _uri: &Uri,
        _config: &Config,
        _timeout: ureq::unversioned::transport::NextTimeout,
    ) -> Result<ResolvedSocketAddrs, ureq::Error> {
        let mut out: ResolvedSocketAddrs =
            ArrayVec::from_fn(|_| SocketAddr::new(IpAddr::V4(Ipv4Addr::new(0, 0, 0, 0)), 0));
        for addr in self.addrs.iter().take(16) {
            out.push(*addr);
        }
        if out.is_empty() {
            return Err(ureq::Error::HostNotFound);
        }
        Ok(out)
    }
}

/// Fetches a remote image with SSRF protection, DNS-pinning (defeating DNS
/// rebinding TOCTOU), manual redirect re-validation, bounded streaming reads,
/// and magic-byte MIME verification.
pub fn fetch_remote_image_hardened(
    raw_url: &str,
    max_bytes: usize,
) -> Result<(Vec<u8>, &'static str), String> {
    let cap = max_bytes.min(MAX_REMOTE_IMAGE_BYTES);
    let mut current = validate_remote_url(raw_url)?;

    for hop in 0..=MAX_REDIRECTS {
        let host = current
            .host_str()
            .ok_or_else(|| "Missing host in URL.".to_string())?;
        let port = current
            .port_or_known_default()
            .ok_or_else(|| "Unknown port for URL.".to_string())?;
        let resolved: Vec<SocketAddr> = (host, port)
            .to_socket_addrs()
            .map_err(|e| format!("DNS resolution failed for {host}: {e}"))?
            .collect();
        if resolved.is_empty() {
            return Err(format!("No IP addresses found for {host}."));
        }
        for addr in &resolved {
            if is_private_ip(addr.ip()) {
                return Err(format!(
                    "Blocked remote image resolving to private IP {}.",
                    addr.ip()
                ));
            }
        }

        let config = Config::builder()
            .max_redirects(0)
            .http_status_as_error(false)
            .timeout_connect(Some(CONNECT_TIMEOUT))
            .timeout_global(Some(GLOBAL_TIMEOUT))
            .build();
        let agent = ureq::Agent::with_parts(
            config,
            DefaultConnector::default(),
            PinnedResolver { addrs: resolved },
        );
        let response = agent
            .get(current.as_str())
            .call()
            .map_err(|e| format!("Remote image request failed: {e}"))?;
        let status = response.status().as_u16();
        if (300..400).contains(&status) {
            if hop >= MAX_REDIRECTS {
                return Err("Too many redirects while loading remote image.".to_string());
            }
            let location = response
                .headers()
                .get("location")
                .and_then(|v| v.to_str().ok())
                .ok_or_else(|| "Redirect response missing Location header.".to_string())?;
            let joined = current
                .join(location)
                .map_err(|e| format!("Invalid redirect URL: {e}"))?;
            current = validate_remote_url(joined.as_str())?;
            continue;
        }
        if !(200..300).contains(&status) {
            return Err(format!("Remote image server returned HTTP {status}."));
        }

        let mut reader = response.into_body().into_reader().take((cap + 1) as u64);
        let mut bytes = Vec::new();
        reader
            .read_to_end(&mut bytes)
            .map_err(|e| format!("Failed reading remote image body: {e}"))?;
        if bytes.len() > cap {
            return Err(format!(
                "Remote image exceeded maximum size limit ({cap} bytes)."
            ));
        }
        let mime = sniff_safe_image_mime(&bytes)
            .ok_or_else(|| "Remote payload is not a supported or safe image format.".to_string())?;
        return Ok((bytes, mime));
    }

    Err("Remote image request failed after redirects.".to_string())
}
