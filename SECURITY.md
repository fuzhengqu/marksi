# Security policy

## Reporting a vulnerability

Please report security issues privately through
[GitHub Security Advisories](https://github.com/fuzhengqu/marksi/security/advisories/new).
Do not disclose sensitive details in a public issue or pull request.

Please include:

- The affected version and platform
- A description of the impact
- Steps to reproduce
- Any relevant logs or proof-of-concept details, with secrets removed

Reports will be acknowledged as soon as practical. Please allow time for a fix
and coordinated disclosure before publishing details.

## Security architecture and scope

MarkSI 0.73 is a local-first, pure-Rust + GPUI native desktop Markdown studio.
Security-sensitive areas include local path containment, remote image fetching,
HTML export sanitization, custom theme parsing, single-instance loopback IPC,
external tool execution, and local snapshot storage.

### Zero WebView DOM and IPC XSS surface

MarkSI does not embed WebView2, WebKitGTK, Chromium, or a JavaScript runtime.
Document editing, live preview, reading view, LaTeX math (`latex-rust`),
Mermaid diagrams (`mermaid-rs-renderer`), and syntax highlighting (`syntect`)
run entirely in native Rust with zero DOM or IPC script execution surface.
When the user explicitly enables raw HTML during standalone HTML5 export,
output is sanitized through Servo's `ammonia` strict allowlist (stripping
scripts, styles, images, forms, iframes, embeds, event handlers, classes, ids,
and unsafe URL schemes) and emitted with a strict `Content-Security-Policy`
(`default-src 'none'; img-src data: https: http:; style-src 'unsafe-inline';`).

### Windows UNC/SMB Net-NTLMv2 zero-click leak protection

Opening an untrusted Markdown document referencing network paths such as
`\\server\share\img.png`, `//server/share/img.png`, `\\?\UNC\...`, `\\.\...`,
`file://server/share/...`, mixed slashes, or single/double percent-encoded
variants (`%5c%5c...`, `%255c%255c...`) must never trigger outbound SMB
authentication on Windows. `marksi_core::security::is_unc_or_device_path`
rejects all such patterns **prior to any filesystem syscall**. Local image and
asset resolution additionally passes through `validate_local_asset_path`,
enforcing canonical containment within the active document directory, open
workspace root, or configured image root.

### SSRF-hardened remote image loading

Remote HTTP(S) image loading is **opt-in and disabled by default**. When
enabled, `marksi_core::net_security::fetch_remote_image_hardened` fetches via
pure-Rust `ureq` with OS native TLS and enforces:

- Scheme validation (`http` and `https` only) and rejection of embedded
  credentials (`user:pass@host`).
- Rejection of `localhost`, `.localhost`, `.local`, `.internal`, `.home.arpa`,
  and all loopback, RFC 1918 private, link-local (including cloud metadata
  `169.254.169.254`), CGNAT, multicast, unspecified, documentation, and
  IPv4-mapped private IPv6 addresses.
- **DNS IP pinning**: DNS is resolved up front, every returned address is
  checked against `is_private_ip`, and the HTTP client connects exclusively to
  those verified socket addresses through a custom `PinnedResolver`, defeating
  DNS rebinding TOCTOU attacks.
- **Manual redirect validation**: automatic redirects are disabled; up to 3
  redirect hops are followed manually, re-running URL, private-IP, and DNS
  pinning validation on every hop.
- **Bounded streaming and magic-byte verification**: response bodies are capped
  at 10 MB while streaming (never buffering unbounded payloads), untrusted HTTP
  `Content-Type` headers are ignored, and `sniff_safe_image_mime` verifies
  actual raster magic bytes or static SVG strictly free of `<script>`,
  `<foreignObject>`, `<iframe>`, `<object>`, `<embed>`, event handlers,
  `javascript:`/`vbscript:`/`data:text/html`, and external `href` references.

MarkSI never uploads images or sends document telemetry.

### Typed JSON custom themes

Custom themes are loaded strictly as typed JSON hex palettes
(`CustomThemePalette`, `#RRGGBB` / `#RRGGBBAA` validation only, capped at 48
files and 256 KB per file). Because MarkSI does not evaluate user CSS rules,
CSS `@import`, `url()`, CSS hex escapes (`@\69mport`, `\75rl(...)`), and
script-capable declarations are structurally neutralized. Legacy `.css` theme
files placed in the app themes folder are imported conservatively by extracting
only `--token: #RRGGBB` hex lines and discarding all other syntax.

### Single-instance loopback IPC hardening

Single-instance handoff (`marksi_core::single_instance`) binds an ephemeral
`127.0.0.1` port and authenticates peers with a 256-bit cryptographically
random token generated from the OS CSPRNG (`getrandom`), verified in constant
time. Lock files are written with owner-only (`0600`) permissions on Unix. The
listener caps concurrent handoffs (max 4), enforces 1-second I/O timeouts,
reads requests through an 8 KiB bounded reader (`read_bounded_line`) to defeat
loopback OOM denial-of-service attacks, and rejects UNC/device paths and
unsupported extensions before opening any forwarded file.

### Machine-local external tool isolation

Optional Pandoc export/import and user-configured custom export commands are
stored exclusively in the machine-local user configuration file
(`trusted-tools.json` under the OS user config directory) via
`TrustedToolsConfig`—never loaded from untrusted workspace files or document
front matter. `TrustedToolsConfig::validate_command` blocks shell interpreters
(`cmd.exe`, `powershell.exe`, `pwsh`, `sh`, `bash`, `zsh`, `dash`, `fish`,
`wsl`, `cscript`, `wscript`, `mshta`, `rundll32`), UNC/device paths, and
NUL/newline/control characters. Executables are spawned directly with an
argument vector (never through a shell) under strict timeouts (60 s custom
export, 180 s Pandoc). Pandoc is not bundled; when you opt into Pandoc, note
that Pandoc itself may fetch remote resources referenced by a document.

### Local history and recovery drafts

Local history snapshots (up to 40 snapshots per document, capped at 4 MB each)
and per-window recovery drafts are stored as plaintext in the user's
application data directory and are never uploaded. Protect access to your OS
user profile accordingly.

## Supported versions

Security fixes target the latest published source version. Older source
snapshots may not receive backports.
