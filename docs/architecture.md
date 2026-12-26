# MarkSI architecture

## Goals

MarkSI 0.73 is a local-first, pure-Rust native desktop Markdown studio for
Windows 10/11 and mainstream Linux distributions. It targets comprehensive
Markdown editing, knowledge management, asset management, and offline export
with a distinct visual identity, zero WebView/React/Node runtime dependencies,
and an independently written, security-hardened Rust codebase.

## 3-crate workspace architecture

```text
+----------------------------------------------------------------------+
| crates/marksi-app (binary: `marksi`, GPUI 0.3 native UI)             |
|   Windows: Direct3D 11   |   Linux: Wayland / X11 + wgpu             |
|   Shell (40px title bar, 34px tab bar, 28px status bar, Split View)  |
|   5-mode resizable sidebar (Files/Outline/Search/Knowledge/Gallery)  |
|   3-mode editor (Source / Live Preview / Reading), Visual GFM Tables |
|   Overlays (Floating Bubble Toolbar, /, [[, #, : popups) & Dialogs   |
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
|   `pdf-writer 0.16` PDF 1.7   |         |   Knowledge (`[[Wiki]]`/tag)|
|   `resvg 0.49` high-DPI PNG   |         |   Gallery & OS Recycle Bin |
|   Optional Pandoc wrapper     |         |   Visual GFM `TableModel`  |
+-------------------------------+         |   Smart typing & paste     |
                                          |   Local history & settings |
                                          +----------------------------+

vendored GPU UI patches: vendor/{gpui,gpui-macros,gpui_platform_linux}
governance scripts:      scripts/ (zero-dependency Node.js 22 only)
```

### Modularity discipline

Every `.rs` source file under `crates/` is kept at or below **500 lines**.
Features split cleanly by responsibility (`document.rs` / `document_io.rs`,
`security.rs` / `net_security.rs`, `settings.rs` / `custom_themes.rs`,
`smart_typing.rs` / `smart_typing_catalog.rs`, `workspace.rs` /
`workspace_search.rs`, `app_state.rs` / `app_state_ops.rs`, per-panel sidebar
modules, per-dialog modal modules). `crates/marksi-core` has zero dependency on
GPUI so all domain, security, and parsing logic remains fast to test headlessly
across platforms.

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
  remembering original `LF` or `CRLF`. Explicit reopen (`Reopen with encoding`)
  decodes read-only without touching disk.
- **Atomic writes**: `write_atomic` writes to a temporary file in the target
  directory and atomically replaces the destination so interrupted writes never
  truncate the original document.
- **Duplicate-open protection**: `ActiveDocumentRegistry` tracks open canonical
  paths in-process to prevent silent concurrent overwrites across tabs/windows.

## Security architecture

MarkSI is designed around defense-in-depth for opening untrusted Markdown
documents from arbitrary repositories or downloads.

### Zero WebView DOM and IPC XSS surface

Moving to pure-Rust + GPUI 0.3 eliminates WebView2, WebKitGTK, Chromium DOM,
JavaScript execution, and frontend/backend IPC serialization surfaces. All
editor views, inline math, Mermaid diagrams, and syntax cards paint natively on
the GPU. Raw HTML stays inert by default; when explicitly enabled for standalone
HTML5 export, user HTML passes through Servo's `ammonia` strict tag/attribute
allowlist and the exported document enforces a strict `Content-Security-Policy`
(`default-src 'none'; img-src data: https: http:; style-src 'unsafe-inline';`).

### Windows UNC/SMB Net-NTLMv2 zero-click leak defense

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

### SSRF-hardened remote image fetcher (`marksi-core::net_security`)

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

### Typed JSON custom themes (`marksi-core::custom_themes`)

Custom themes under the app-data `themes/` folder (capped at 48 files, 256 KB
each) are parsed as typed `CustomThemePalette` JSON records whose 11 color
fields must strictly match `#RRGGBB` or `#RRGGBBAA` hex values. Because no CSS
engine evaluates user stylesheets, CSS `@import`, `url()`, CSS hex escape
bypasses (`@\69mport`, `\75rl(...)`), and script expressions are impossible.
Legacy `.css` files in the folder are safely imported via
`import_safe_legacy_css_tokens`, which extracts only literal `--token: #RRGGBB`
lines and ignores everything else.

### Single-instance loopback IPC (`marksi-core::single_instance`)

The primary process binds `127.0.0.1:0` and writes `single-instance.json`
(mode `0600` on Unix) containing the ephemeral port and a **256-bit OS CSPRNG
token** from `getrandom` (`generate_csprng_token`). Incoming handoffs enforce:

- Constant-time token verification (`constant_time_eq`)
- **8 KiB bounded reader** (`read_bounded_line`) preventing unbounded memory
  allocation DoS from local processes
- Concurrency cap (`MAX_CONCURRENT_HANDOFFS = 4`) and 1-second read/write
  timeouts
- Rejection of UNC/device paths and unsupported file extensions before opening

### Machine-local `TrustedToolsConfig` isolation (`marksi-core::security`)

Pandoc and custom export executables live strictly in the OS user config
directory (`trusted-tools.json`) via `TrustedToolsConfig`—never loaded from
workspace files. `TrustedToolsConfig::validate_command` rejects control/NUL/
newline injection, UNC/device paths, and shell interpreters (`cmd`, `cmd.exe`,
`powershell`, `powershell.exe`, `pwsh`, `sh`, `bash`, `zsh`, `dash`, `fish`,
`wsl`, `cscript`, `wscript`, `mshta`, `rundll32`). Approved tools execute
directly via `std::process::Command` with an argument vector and strict
timeouts (60 s custom export, 180 s Pandoc, 10 s version probe).

## Editing, views, and native CJK input

### 3-mode unified views (`marksi-app::editor`)

`ViewMode::Source`, `ViewMode::LivePreview` (default), and `ViewMode::Reading`
all read from the active tab's `DocumentBuffer` and track `scroll_anchor_line`,
preserving your reading/editing location across every view switch. Focus mode
(`F8`), Typewriter mode (`F9`), Read-only mode (`Ctrl+Alt+R`), and multi-tab
Split View (`Ctrl+\`) apply directly without duplicating or mutating the
underlying Markdown text.

### WYSIWYG visual editable GFM tables (`table_model.rs`, `table_editor.rs`)

`parse_tables` locates top-level GFM pipe tables outside fenced code blocks and
records exact byte ranges in `DocumentBuffer`. `TableModel` supports inline
cell editing, `+Row` / `−Row`, `+Col` / `−Col`, and `Left` / `Center` / `Right`
/ `None` alignment cycling. Every mutation serializes cleanly back through
`TableModel::to_markdown`, computing column widths with `unicode-width` so CJK
double-width characters stay cleanly aligned in raw Markdown, and commits as a
single undoable `DocumentBuffer::replace_byte_range` transaction.

### Slash commands, completions, bubble toolbar, and smart typing

- **Completion triggers (`detect_completion_trigger`)**: detects `/` Slash
  Commands (17 bilingual block insertions such as headings, 3×3 table, task
  list, code/math/Mermaid/sequence blocks, callouts, divider, `[TOC]`), `[[`
  WikiLink note completion, `#` tag completion, and `:` emoji shortcodes (30
  curated aliases). All triggers stay inactive inside YAML front matter, fenced
  code blocks, and inline code spans.
- **Floating Selection Bubble Toolbar (`overlays.rs`)**: appears on non-empty
  selections (when not read-only) for 1-click Bold, Italic, Strikethrough,
  Inline Code, Highlight, Inline Math, Link, and `[[WikiLink]]` formatting.
- **Native CJK IME (`editor/input.rs`)**: `StudioApp` implements GPUI's
  `EntityInputHandler` (`text_for_range`, `selected_text_range`,
  `marked_text_range`, `unmark_text`, `replace_text_in_range`,
  `replace_and_mark_text_in_range`, `bounds_for_range`,
  `character_index_for_point`) for Windows TSF and Linux XIM/Wayland. Marked
  preedit spans translate safely via Rope UTF-16 offsets without splitting
  multi-byte UTF-8 characters.
- **CJK-aware smart punctuation (`smart_typing.rs`)**: `smart_quote_for_context`
  tracks open/close quote parity within the active paragraph so typing `"` right
  after Chinese characters reliably opens `“` and closes `”`. Auto-pairing and
  smart dashes (`--` → `–`, `---` → `—`) respect literal contexts and suppress
  automatically during IME composition.
- **Smart paste (`paste.rs`)**: pasting an `http(s)://` URL onto selected text
  wraps `[selection](url)`; pasting TSV spreadsheet data generates a formatted
  GFM pipe table; pasting HTML strips `<script>`/`<style>` blocks and converts
  common rich-text structure into clean Markdown.

## 5-mode workspace sidebar, knowledge graph, and gallery

The resizable sidebar (default `270px`, range `180–520px`) hosts five modes:

1. **Files (`files_panel.rs`, `workspace.rs`, `recycle_bin.rs`)**: tree or flat
   file list, New Note, New Folder, inline Rename, Duplicate, and safe deletion
   via OS Recycle Bin / Trash (`SHFileOperationW` with `FOF_ALLOWUNDO` on
   Windows; FreeDesktop `Trash/files` + `.trashinfo` on Linux). All workspace
   mutations enforce canonical workspace-root containment.
2. **Outline (`outline_panel.rs`, `markdown.rs`)**: live ATX/Setext heading
   outline highlighting the active heading synced to `scroll_anchor_line`, with
   per-section word counts and 1-click line jumps.
3. **Search (`search_panel.rs`, `workspace_search.rs`)**: Unicode-safe
   case-insensitive search using `regex::RegexBuilder` with Unicode case-folding
   so matched offsets always land on valid UTF-8 character boundaries (never
   panicking on length-changing characters like `İ`, `ẞ`, `K`), capped at 2 MB
   per file and bounded result counts (default 200, max 500).
4. **Knowledge (`knowledge_panel.rs`, `knowledge.rs`)**: Obsidian-style
   workspace `KnowledgeIndex` parsing `[[WikiLinks]]` (with `#heading` and
   `|alias`, resolving by stem, relative path, H1/front-matter title, or
   aliases), computing **Linked Mentions** and **Unlinked Mentions** (with
   1-click conversion into `[[Note]]`), and building a hierarchical
   `#tag/subtag` tree (excluding CSS hex color tokens like `#2f6f62`).
5. **Gallery (`gallery_panel.rs`, `gallery.rs`, `lightbox.rs`)**: scans
   workspace images (`png`, `jpg`, `jpeg`, `gif`, `webp`, `bmp`, `svg`, `avif`,
   `ico`), reads pixel dimensions from headers, cross-references every Markdown
   note for usage counts and orphan detection, filters by `All` / `In Note` /
   `Orphans`, opens an in-app zoomable Lightbox (50%–250% with copy-Markdown
   and reveal-in-folder), supports batch multi-image import
   (`import_image_batch`), performs atomic link-rewriting asset renames
   (`rename_gallery_asset`), and moves unreferenced orphan images to the OS
   Recycle Bin in one batch (`trash_orphan_images`).

## Pure-Rust rendering and export pipeline (`marksi-render`)

- **Markdown parser (`comrak 1.4`)**: CommonMark + GFM (tables, task lists,
  strikethrough, footnotes, autolinks, shortcodes, attributes) plus optional
  rendering-only lax heading/nested-list normalization (`strict_markdown.rs`).
- **LaTeX math (`math.rs`)**: `latex-rust 3.1` with the embedded STIX Two Math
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
- **Native paginated PDF 1.7 (`export_pdf.rs`)**: `pdf-writer 0.16` generates
  multi-page PDF 1.7 binaries with configurable `A4`/`Letter`/`Legal` sizes,
  portrait/landscape orientation, narrow/normal/wide margins, running
  `{title}` / `{page}` / `{pages}` headers and footers, styled headings, code
  blocks, blockquotes, rules, and PDF outline bookmarks.
- **High-DPI PNG export (`export_png.rs`)**: renders themed Markdown to SVG and
  rasterizes via `resvg 0.49` + `image` PNG encoder with safe bounds
  (`MAX_PNG_HEIGHT = 32,768`, `MAX_PNG_PIXELS = 67,108,864`).
- **Optional Pandoc & custom export (`pandoc.rs`)**: executes externally
  installed Pandoc (`docx`, `odt`, `epub`, `latex`, `rtf` export; `docx`,
  `odt`, `epub`, `rtf`, `html`, `htm` import with `--extract-media` canonical
  containment and magic-byte MIME verification) and user-configured custom
  export commands strictly through `TrustedToolsConfig`.

## Persistence, themes, localization, and release governance

- **Local persistence (`settings.rs`, `history.rs`)**: `AppSettings` persists
  atomically as JSON in user app data (clamped ranges for font size `14–22px`,
  writing column `680–1100px`, sidebar width `180–520px`, zoom `0.8–1.6`).
  Local history stores SHA-256 path-keyed snapshots (40 snapshots, 4 MB cap),
  relocates snapshots on rename, and supports `prune_orphan_history`. Recovery
  drafts are isolated per window ID.
- **Themes & i18n (`theme.rs`, `i18n.rs`)**: five built-in theme modes
  (`System`, `Warm Paper Light`, `Blue-Graphite Dark`, `Sepia Paper`,
  `High Contrast`) plus typed JSON custom themes; Simplified Chinese
  (`zh-Hans`), Traditional Chinese (`zh-Hant`), and English (`en`) with
  system-locale first-run detection.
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
- Embedded TrueType/CJK font subsetting in native PDF 1.7 export (`pdf-writer`)
  for full Unicode/CJK native PDF typography without Pandoc or print-to-PDF.
- Windows 11 Snap Layouts native frame integration and signed release pipelines.
- Opt-in third-party image uploaders pending a dedicated credential & network
  security review.
