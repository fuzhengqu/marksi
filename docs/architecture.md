# MarkSI architecture

## Goals

MarkSI 0.73 is a local-first, pure-Rust native desktop Markdown editor for
Windows 10/11 and mainstream Linux distributions. It preserves MarkSI's
original content-first UI, layout, color tokens, menus, dialogs, and shortcuts
1:1 while replacing the legacy WebView/React/Tauri runtime with a pure-Rust +
GPUI 0.3 engine and defense-in-depth security hardening.

## 3-crate workspace architecture

```text
+----------------------------------------------------------------------+
| crates/marksi-app (binary: `marksi`, GPUI 0.3 native UI)             |
|   Windows: Direct3D 11   |   Linux: Wayland / X11 + wgpu             |
|   Original shell: 38px TitleBar, single-row MenuOverlay,             |
|                   270px 3-tab Sidebar (Files / Outline / Search),    |
|                   centered 860px editor column, 30px StatusBar       |
|   3-mode writing surface (Source / Live Preview / Reading)           |
|   Original modals (Settings + Shortcuts, Export, Encoding, Pandoc,   |
|                    History, QuickOpen, DraftRecovery, Update, About, |
|                    Image Lightbox, Toast)                            |
|   Native IME (`EntityInputHandler`) & Headless `#[gpui::test]` suite |
+----------------------------------+-----------------------------------+
                                   |
              +--------------------+--------------------+
              v                                         v
+-------------------------------+         +----------------------------+
| crates/marksi-render          |         | crates/marksi-core         |
|   `comrak 1.4` CommonMark/GFM |-------->|   `ropey::Rope` buffer     |
|   `latex-rust` (STIX 2 Math)  |         |   Encoding/EOL/BOM + I/O   |
|   `mermaid-rs-renderer` SVG   |         |   Security & SSRF fetcher  |
|   `syntect 5.3` highlighting  |         |   Single-instance CSPRNG   |
|   `ammonia 4.2` + CSP HTML5   |         |   Workspace & Unicode search|
|   `pdf-writer 0.16` PDF 1.7   |         |   OS Recycle Bin / Trash   |
|   `resvg 0.49` high-DPI PNG   |         |   GFM `TableModel`         |
|   Optional Pandoc wrapper     |         |   Smart typing & paste     |
+-------------------------------+         |   Local history & settings |
                                          |   3-locale i18n dictionary |
                                          +----------------------------+

vendored GPUI 0.3.0 crates: vendor/{gpui,gpui-macros,gpui_platform_linux}
pinned toolchain:           rust-toolchain.toml (Rust 1.101.0 + clippy/rustfmt)
governance scripts:         scripts/ (zero-dependency Node.js 22 only)
```

### Modularity discipline

Every `.rs` source file under `crates/` is kept at or below **500 lines**.
Features split cleanly by responsibility (`document.rs` / `document_io.rs`,
`security.rs` / `net_security.rs`, `settings.rs` / `custom_themes.rs`,
`i18n.rs` + per-locale tables, `smart_typing.rs` / `smart_typing_catalog.rs`,
`workspace.rs` / `workspace_search.rs`, `app_state.rs` / `app_state_ops.rs`,
per-panel sidebar modules, and per-dialog modal modules). `crates/marksi-core`
has zero dependency on GPUI so all domain, security, localization, and parsing
logic remains fast to test headlessly across platforms.

## Canonical document engine (`marksi-core::document`)

The Markdown plain text is the single canonical document model—no
HTML-to-Markdown round trip is ever used for editing.

- **Rope buffer (`DocumentBuffer`)**: backed by `ropey::Rope` for O(log N)
  insertions, deletions, and line/column queries. Supports multi-cursor
  selections (`SmallVec<[Selection; 1]>`), atomic multi-cursor edit batches
  sorted high-to-low, UTF-16 ↔ UTF-8 byte boundary conversion (`byte_to_utf16`,
  `utf16_to_byte`) for OS IME handlers, and a 512-entry undo/redo stack.
- **Encoding & EOL preservation (`document_io.rs`)**: opening a file inspects
  BOM markers (`UTF-8 BOM`, `UTF-16 LE/BE`) and falls back to `chardetng` +
  `encoding_rs` decoding; line endings normalize to LF inside the buffer while
  remembering original `LF` or `CRLF`. Explicit reopen (`File > Reopen with
  encoding`) decodes read-only without touching disk.
- **Atomic writes**: `write_atomic` writes to a temporary file in the target
  directory and atomically replaces the destination so interrupted writes never
  truncate the original document.
- **Duplicate-open protection**: a process-wide `ActiveDocumentRegistry::global()`
  tracks open canonical paths across all windows and checks them on open, save,
  and rename, releasing them when the owning window closes to prevent silent
  concurrent overwrites.

## Security architecture

MarkSI is designed around defense-in-depth for opening untrusted Markdown
documents from arbitrary repositories or downloads. Six core security controls
protect the pure-Rust engine:

### 1. Zero WebView DOM and IPC XSS surface

Moving to pure-Rust + GPUI 0.3 eliminates WebView2, WebKitGTK, Chromium DOM,
JavaScript execution, and frontend/backend IPC serialization surfaces. All
editor views, inline math, Mermaid diagrams, and syntax cards paint natively on
the GPU. Raw HTML stays inert by default; when explicitly enabled for standalone
HTML5 export, user HTML passes through Servo's `ammonia` strict tag/attribute
allowlist and the exported document enforces a strict `Content-Security-Policy`
(`default-src 'none'; img-src data: https: http:; style-src 'unsafe-inline';`).

### 2. Windows UNC/SMB Net-NTLMv2 zero-click leak defense

`marksi_core::security::is_unc_or_device_path` inspects raw asset and tool
paths **before any filesystem syscall** (`stat`, `canonicalize`, `open`),
blocking:

- Windows UNC (`\\server\share`) and network-relative (`//server/share`) paths
- Mixed slashes (`/\server\share`)
- Windows device/extended paths (`\\.\`, `\\?\`)
- Remote `file://server/share` and `file:////server/share` URLs
- Single- and double-percent-encoded variants (`%5c%5c...`, `%255c%255c...`)

Local asset resolution then runs through `validate_local_asset_path`, which
canonicalizes paths with `dunce::canonicalize` and enforces strict containment
within the active document directory, open workspace root, or configured local
image root. Requests with no active root or escaping via `..` are rejected.

### 3. SSRF-hardened remote image fetcher (`marksi-core::net_security`)

Remote HTTP(S) image loading is **off by default**. When opted in,
`fetch_remote_image_hardened` uses pure-Rust `ureq 3.6` with OS native TLS and
enforces five layers of protection:

1. **URL & host validation (`validate_remote_url`)**: allows only `http`/`https`,
   rejects embedded credentials (`user:pass@host`), rejects `localhost`,
   `.localhost`, `.local`, `.internal`, `.home.arpa`, and literal private IPs.
2. **Private IP rejection (`is_private_ip`)**: blocks loopback, RFC 1918
   private, link-local (including `169.254.169.254`), CGNAT (`100.64.0.0/10`),
   broadcast, multicast, unspecified, documentation/benchmark ranges, IPv6 ULA
   (`fc00::/7`), link-local (`fe80::/10`), and IPv4-mapped private IPv6
   (`::ffff:127.0.0.1`, etc.).
3. **DNS IP pinning (`PinnedResolver`)**: resolves the host up front, verifies
   every returned `SocketAddr` against `is_private_ip`, and pins those verified
   IPs into `ureq`'s resolver—defeating DNS rebinding TOCTOU attacks.
4. **Manual redirect validation**: disables automatic redirects and manually
   follows at most 3 `3xx` hops, re-validating every redirect target URL, IP,
   and DNS pin.
5. **Bounded streaming & magic-byte MIME verification**: enforces connect (8 s)
   and global (20 s) timeouts, reads at most **10 MB** (`MAX_REMOTE_IMAGE_BYTES`)
   via `.take(cap + 1)`, ignores untrusted HTTP `Content-Type` headers, and runs
   `sniff_safe_image_mime` on actual payload bytes (PNG, JPEG, GIF, WebP, BMP,
   ICO, AVIF, or static SVG strictly free of `<script>`, `<foreignObject>`,
   `<iframe>`, `<object>`, `<embed>`, event handlers, `javascript:`/`vbscript:`/
   `data:text/html`, and remote `href` attributes).

Fetched images are written under the app-data `remote-image-cache` directory
using SHA-256-derived filenames so render frames resolve cached bytes without
blocking on the network; failed requests are memoized per session and failures
are cleared when the opt-in setting toggles. Relative remote image URLs join
onto an optional `image_root_url` root, and local asset classification marks
UNC/device and remote `file://` forms unsafe before rendering.

### 4. Typed JSON custom themes (`marksi-core::custom_themes`)

Custom themes under the app-data `themes/` folder (capped at 48 files, 256 KB
each) are parsed as typed `CustomThemePalette` JSON records whose 11 color
fields must strictly match `#RRGGBB` or `#RRGGBBAA` hex values. Because no CSS
engine evaluates user stylesheets, CSS `@import`, `url()`, CSS hex escape
bypasses (`@\69mport`, `\75rl(...)`), and script expressions are impossible.
Legacy `.css` files in the folder are safely imported via
`import_safe_legacy_css_tokens`, which extracts only literal `--token: #RRGGBB`
lines and ignores everything else.

### 5. Single-instance loopback IPC (`marksi-core::single_instance`)

The primary process binds `127.0.0.1:0` and writes `single-instance.json`
(mode `0600` on Unix) containing the ephemeral port and a **256-bit OS CSPRNG
token** from `getrandom` (`generate_csprng_token`). Incoming handoffs enforce:

- Constant-time token verification (`constant_time_eq`)
- **8 KiB bounded reader** (`read_bounded_line`) preventing unbounded memory
  allocation DoS from local processes
- Concurrency cap (`MAX_CONCURRENT_HANDOFFS = 4`) and 1-second read/write
  timeouts
- Target validation (`valid_handoff_target`): accepts existing folders (opened
  as workspaces) and text-extension files, and rejects UNC/device paths and
  unsupported files before opening; the single running window receives them over
  an internal channel shared by the window registry

### 6. Machine-local `TrustedToolsConfig` isolation (`marksi-core::security`)

Pandoc and custom export executables live strictly in the OS user config
directory (`trusted-tools.json`) via `TrustedToolsConfig`—never loaded from
workspace files. `TrustedToolsConfig::validate_command` rejects control/NUL/
newline injection, UNC/device paths, and shell interpreters (`cmd`, `cmd.exe`,
`powershell`, `powershell.exe`, `pwsh`, `sh`, `bash`, `zsh`, `dash`, `fish`,
`wsl`, `cscript`, `wscript`, `mshta`, `rundll32`). Approved tools execute
directly via `std::process::Command` with an argument vector and strict
timeouts (60 s custom export, 180 s Pandoc, 10 s version probe).

## Shell, views, and native CJK input

### Original window shell (`marksi-app::shell`, `marksi-app::sidebar`)

MarkSI uses a single-document-per-window shell matching the original design:

- **Title bar (`38px`)**: custom drag region when `nativeTitleBar` is off,
  hamburger menu toggle, MarkSI brand mark and wordmark, centered document
  title with dirty dot, resolved light/dark theme toggle, and custom
  minimize/maximize/close buttons (replaced by GPUI native OS window
  decorations when `nativeTitleBar` is enabled).
- **Overlay menu (`MenuOverlay`)**: triggered by the hamburger button; replaces
  the hamburger with the single-row `File | Edit | Format | View | Help` bar
  and per-category dropdowns, plus About MarkSI (with collapsed
  `THIRD_PARTY_NOTICES.md` viewer).
- **Sidebar (`270px` default, resizable `180–520px`)**: three segmented tabs—
  **Files** (pinned items, empty-workspace quick actions, recent files, lazy
  file tree or flat list, and Rename / Duplicate / Move / Delete actions using
  OS Recycle Bin / FreeDesktop Trash where supported), **Outline** (live
  heading tree synced with the document), and **Search** (Unicode-safe
  case-insensitive full-text search via `regex::RegexBuilder` so byte offsets
  always land on valid UTF-8 boundaries even for length-changing characters
  like `İ`, `ẞ`, and `K`).
- **Status bar (`30px`)**: quiet information strip showing Markdown/encoding/EOL
  facts, large-file / read-only badges, view toggle, and word/character counts.
- **Dialogs (`marksi-app::dialogs`)**: Settings (including ShortcutEditor,
  custom theme selector, and Advanced JSON settings), Export, Reopen with
  encoding, Pandoc export/import, Local history, Quick Open (`Ctrl+P`), Draft
  recovery, Update dialog & non-modal notice, About, Image Lightbox, and
  transient Toast notifications.

### 3-mode unified views (`marksi-app::editor`)

`ViewMode::Source`, `ViewMode::LivePreview` (default), and `ViewMode::Reading`
all read from the active document's `DocumentBuffer` inside the centered
writing column (default `860px`, range `680–1100px`) and track
`scroll_anchor_line`, preserving the writer's position across mode switches.
Focus mode (`Ctrl+Alt+F`), Typewriter mode (`Ctrl+Alt+T`), and Read-only mode
(`Ctrl+Alt+R`) reconfigure the editor without altering the document.

- **Source mode**: canonical Markdown with theme-derived syntax coloring and
  inline find/replace (`Ctrl+F` / `Ctrl+H`).
- **Live preview**: source-preserving editing that hides formatting punctuation
  on inactive lines while keeping the active line literal, rendering headings,
  block quotes, GitHub alerts, horizontal rules, fenced code cards (with
  language badge + copy button), top-level GFM tables (`TableModel` with CJK
  width alignment), YAML front matter cards, inline/display LaTeX math,
  Mermaid diagram cards (with copy-source button), footnote badges/cards, local
  images, list bullets/numbering, and interactive task checkboxes.
- **Reading view**: read-only rendered GPUI surface with full typography, code
  copy headers, collapsible Mermaid source disclosures, image lightbox &
  context menu, and a confirmation card above the 500,000-character large-file
  threshold.
- **Per-revision caches**: `StudioApp::cached_source` and
  `editor::view_cache::cached_view_parse` keep the text snapshot, line ranges,
  parsed tables, footnote definitions, link references, and outline keyed by
  `(doc_id, buffer_revision)`; `DocTab` separately memoizes stats and outline.
  View rendering no longer clones `DocTab` (and its undo/redo history) on each
  frame, and status-bar counts are computed directly from the Rope. Find hits
  highlight whole Live Preview blocks through `LiveHighlight`, and view switches
  apply `scroll_anchor_line` as a real scroll offset.

### Native CJK IME and smart typing (`editor/input.rs`, `smart_typing.rs`)

- **Native CJK IME**: `StudioApp` implements GPUI's `EntityInputHandler`
  (`text_for_range`, `selected_text_range`, `marked_text_range`, `unmark_text`,
  `replace_text_in_range`, `replace_and_mark_text_in_range`,
  `bounds_for_range`, `character_index_for_point`) for Windows TSF and Linux
  XIM/Wayland. Marked preedit spans map safely through Rope UTF-16 offsets
  without splitting multi-byte UTF-8 characters; global shortcuts and smart
  typing suppress automatically during composition.
- **CJK-aware smart punctuation & auto-pair**: `smart_quote_for_context` tracks
  open/close quote parity within the active paragraph so typing `"` right after
  Chinese characters opens `“` and closes `”`. Auto-pairing, smart dashes, and
  emoji completion (`:alias`) respect literal contexts (code, links, front
  matter).
- **Smart paste (`paste.rs`)**: handles image clipboard saves, URL-on-selection
  link wrapping, TSV-to-GFM table conversion, and sanitized HTML-to-Markdown
  conversion.

## Pure-Rust rendering and export pipeline (`marksi-render`)

- **Markdown parser (`comrak 1.4`)**: CommonMark + GFM (tables, task lists,
  strikethrough, footnotes, autolinks, shortcodes, attributes) plus optional
  rendering-only lax heading/nested-list normalization (`strict_markdown.rs`).
- **LaTeX math (`math.rs`)**: `latex-rust 4.0.2` with the embedded STIX Two Math
  OpenType font renders theme-colored standalone SVG and `resvg` RGBA bitmaps
  with bounded caching (256 entries, 4096 px raster cap) and graceful error
  reporting on invalid TeX.
- **Mermaid diagrams (`mermaid.rs`)**: `mermaid-rs-renderer 0.3.1` parses and
  lays out diagrams into static, theme-matched SVG and `resvg` RGBA bitmaps
  using the shared system `fontdb` for CJK/Latin labels (128-entry cache, zero
  JavaScript execution).
- **Syntax highlighting (`highlight.rs`)**: `syntect 5.3` themed HTML and token
  spans with escaped fallback for unknown languages.
- **Standalone HTML5 export (`export_html.rs`)**: hydrates syntax highlighting,
  math SVGs, and Mermaid SVGs into a single self-contained HTML5 file with
  strict `Content-Security-Policy`, `@page` print rules, front-matter metadata
  tags, optional localized document-info panel, and four presets (`Document`,
  `Print`, `Minimal`, `Custom`).
- **Native paginated PDF 1.7 (`export_pdf.rs`, `pdf_font*.rs`)**: `pdf-writer
  0.16` generates multi-page PDF 1.7 binaries with configurable
  `A4`/`Letter`/`Legal` sizes, portrait/landscape orientation,
  narrow/normal/wide margins, running `{title}` / `{page}` / `{pages}` headers
  and footers, styled headings, code blocks, blockquotes, rules, and PDF outline
  bookmarks. When a document contains non-ASCII text, `pdf_font.rs` discovers a
  usable TrueType (`glyf`) system font (`MARKSI_PDF_CJK_FONT` overrides the
  search), `pdf_font_subset.rs` builds a GID-preserving `glyf`/`loca` subset
  with composite-glyph closure and fixed checksums, and `pdf_font_write.rs`
  emits a Type0/CIDFontType2 font with `/Identity-H`, `/CIDToGIDMap`,
  `/ToUnicode`, `/W` widths, and a Flate-compressed `/FontFile2`. CFF and
  variable-only fonts are skipped; ASCII-only documents and fallback runs keep
  the standard Type1 fonts and `pdf_ascii_safe` transliteration, and headings use
  `FillStroke` synthetic bold.
- **High-DPI PNG export (`export_png.rs`)**: renders themed Markdown to SVG and
  rasterizes via `resvg 0.49` + `image` PNG encoder with safe bounds
  (`MAX_PNG_HEIGHT = 32,768`, `MAX_PNG_PIXELS = 67,108,864`).
- **Optional Pandoc & custom export (`pandoc.rs`)**: executes externally
  installed Pandoc (`docx`, `odt`, `epub`, `latex`, `rtf` export; `docx`,
  `odt`, `epub`, `rtf`, `html`, `htm` import with `--extract-media` canonical
  containment and magic-byte MIME verification) and user-configured custom
  export commands strictly through `TrustedToolsConfig`.

## Persistence, themes, localization, and release governance

- **Local persistence (`settings.rs`, `history.rs`)**: `AppSettings` stays
  backward-compatible with the original 33-key JSON settings format (plus
  persisted shell state: theme, sidebar state/width, recents, pins, window
  bounds, and path-only session `{ document_path, workspace_path, view_mode }`)
  and persists atomically in user app data (clamped ranges for font size
  `14–22px`, writing column `680–1100px`, sidebar width `180–520px`, zoom
  `0.8–1.6`, autosave delay `800 / 1500 / 3000 / 5000ms`, exact 23 shortcut
  bindings). Multi-window saves use `AppSettings::save_merged_to` to three-way
  merge top-level keys against a per-window baseline, so changing settings in one
  window does not overwrite unrelated changes from another. Local history stores
  SHA-256 path-keyed snapshots (40 snapshots,
  4 MB cap), relocates snapshots on rename/move, and supports
  `prune_orphan_history`. Recovery drafts are isolated per window ID.
- **Themes & i18n (`theme.rs`, `i18n*.rs`)**: five built-in theme modes
  (`System`, `Light`, `Dark`, `Sepia`, `Contrast`) using the exact original
  MarkSI palette tokens (`#fbfbfa` / `#2f6f62` light, `#1d2024` / `#78c6b5`
  dark, `#f4ecd8` / `#8a5a2b` sepia, `#000000` / `#66e0ff` contrast) plus typed
  JSON custom themes; full 1:1 Simplified Chinese (`zh-Hans`), Traditional
  Chinese (`zh-Hant`), and English (`en`) dictionary (all 535 UI keys + 17
  search phrases) with `zh-Hant → zh-Hans → en` fallback and system-locale
  first-run detection.
- **Opt-in update checks (`update.rs`)**: manual or opt-in checks against the
  fixed GitHub Releases API (`10 s` timeout, `0` redirects, strict repo URL
  prefix validation, monotonic `versionCode` comparison). No telemetry or
  document data is ever transmitted.
- **Zero-dependency Node 22 governance (`scripts/`)**: `package.json` holds
  zero `dependencies` and zero `devDependencies`. Scripts cover unit tests
  (`npm test`), publication & copyleft audit (`npm run audit:public`), third-party
  notices generation/check from root `Cargo.toml` + `vendor/` + Cargo registry
  (`npm run notices:generate`, `npm run notices:check`), Flatpak checks/staging
  (`npm run flatpak:check`, `npm run flatpak:stage`), artifact naming & SHA-256
  checksums, and single-step `versionCode` bumping (`npm run version:bump`).

## Future modules

- Live filesystem watcher integration (`notify`) with debounce for instant
  external-change refresh alongside mtime polling.
- Viewport culling/virtualization for multi-megabyte Live Preview/Reading views,
  and CFF/OpenType-CFF plus variable-font embedding in native PDF 1.7.
- Windows 11 Snap Layouts native frame integration and signed release pipelines.
- Opt-in third-party image uploaders pending a dedicated credential & network
  security review.
