# MarkSI feature inventory

Status values: `todo`, `wip`, `done`, `deferred`, `not-applicable`.

This is a living feature inventory for **MarkSI 0.73** (pure-Rust + GPUI 0.3
native desktop studio). Milestone scope, ordering, and exit criteria are
defined in [`docs/roadmap.md`](roadmap.md). A feature is not `done` until its
implementation and required tests are complete and the full verification gate
passes.

## Shell and window

| Feature | Status | Milestone |
|---|---|---|
| Pure-Rust GPUI 0.3 native window (D3D11 / Wayland-X11 + wgpu) | done | M8 |
| 40px studio title bar with 1-click 7-category menu & 3-mode pill | done | M8 |
| Multi-tab bar (middle-click close, dirty dot, pin indicator) | done | M8 |
| Split View (primary + secondary editor panes) | done | M8 |
| 28px interactive status bar (encoding, EOL, stats, Ln/Col, zoom) | done | M8 |
| Command Palette (`Ctrl+Shift+P`) & Quick Open (`Ctrl+P`) | done | M8 |
| Resizable 5-mode sidebar (180–520px) | done | M8 |
| Built-in themes (Warm Paper Light, Blue-Graphite Dark, Sepia, High Contrast) | done | M8 |
| System appearance following (`WindowAppearance`) | done | M8 |
| Safe typed JSON custom themes (+ legacy `--token: #RRGGBB` CSS import) | done | M8 |
| Zoom in / out / reset (80%–160%) | done | M4/M8 |
| Single-instance CSPRNG 256-bit handoff with 8 KiB bounded reader | done | M6/M8 |
| CLI file/folder open, `--version`, and `--help` | done | M6/M8 |
| Window size/position/session persistence | done | M6/M8 |
| Windows 11 Snap Layouts polish | todo | M6 |

MarkSI 0.73 renders natively through GPUI 0.3 without WebView2, WebKitGTK,
React, or Node.js runtime dependencies. Five built-in theme modes (`System`,
`Warm Paper Light`, `Blue-Graphite Dark`, `Sepia Paper`, `High Contrast`) plus
typed JSON custom palettes (`CustomThemePalette`, up to 48 files / 256 KB each)
apply immediately across the entire studio, Mermaid diagrams, math formulas,
and PNG exports.

## Files, workspace, and knowledge graph

| Feature | Status | Milestone |
|---|---|---|
| Rope-backed canonical document buffer (`ropey::Rope`) | done | M8 |
| New / open / save / save as / H1 default save name | done | M1/M8 |
| Encoding detection, preservation, and explicit encoding reopen | done | M1/M4 |
| Line ending (`LF` / `CRLF`) & BOM detection and preservation | done | M1 |
| Atomic save (temp file + replace) | done | M1 |
| Active document registry preventing silent double-open overwrites | done | M8 |
| Workspace Files panel: New Note, New Folder, Rename, Duplicate | done | M4/M8 |
| Safe delete via OS Recycle Bin / FreeDesktop Trash | done | M8 |
| Tree view & recursive flat file list toggle | done | M4/M8 |
| Recent files & pinned locations | done | M4 |
| Local history snapshots (40/doc, 4 MB cap) + orphan pruning | done | M4/M8 |
| Per-window recovery drafts & autosave | done | M3/M8 |
| Live scroll-synced Outline panel with section word counts | done | M8 |
| Unicode-safe workspace full-text search (`regex::RegexBuilder`) | done | M3/M8 |
| Obsidian-style `[[WikiLinks]]` (with `#heading` & `|alias`) | done | M8 |
| Linked & Unlinked Backlinks with 1-click `[[...]]` conversion | done | M8 |
| Hierarchical `#tag/subtag` tree (ignoring hex colors) | done | M8 |
| Live filesystem watcher (`notify`) integration | wip | M8 |

Workspace file deletion moves files to the OS Recycle Bin on Windows
(`SHFileOperationW` with `FOF_ALLOWUNDO`) or FreeDesktop Trash on Linux rather
than permanently unlinking them. All file mutations verify canonical
workspace-root containment.

Unicode-safe full-text search uses `regex::RegexBuilder` with Unicode
case-folding so byte offsets always land on valid UTF-8 character boundaries
even on length-changing characters (`İ`, `ẞ`, `K`).

## Editor and Markdown

| Feature | Status | Milestone |
|---|---|---|
| 3-mode unified views (`Source` / `Live Preview` / `Reading`) | done | M5/M8 |
| Scroll anchor preservation across view switches | done | M8 |
| WYSIWYG visual editable GFM tables (cell edit, ±row/col, align, CJK width, Undo) | done | M8 |
| `/` Slash Commands menu (17 bilingual block templates) | done | M8 |
| `[[` WikiLink, `#` Tag, and `:` Emoji completion popups | done | M8 |
| Floating Selection Bubble Toolbar (8 inline/link formats) | done | M8 |
| Native CJK IME (`EntityInputHandler`) with UTF-16 ↔ UTF-8 safety | done | M8 |
| Fixed CJK-aware smart quotes (paragraph parity) & smart dashes | done | M8 |
| Multi-cursor editing, auto-pair, and literal-context formatting guards | done | M8 |
| Smart paste (URL-on-selection wrap, TSV-to-table, safe HTML-to-MD) | done | M8 |
| Focus mode (`F8`), Typewriter mode (`F9`), Read-only mode (`Ctrl+Alt+R`) | done | M4/M8 |
| CommonMark + GFM (`comrak 1.4`) + strict/lax normalization toggle | done | M5/M8 |
| Task lists, strikethrough, footnotes, `[TOC]`, YAML front matter, alerts | done | M4/M8 |
| Highlight (`==`), subscript (`~`), superscript (`^`), link references | done | M4/M8 |
| Pure-Rust LaTeX math (`latex-rust` + embedded STIX Two Math) | done | M8 |
| Pure-Rust Mermaid diagrams (`mermaid-rs-renderer`, zero JS) | done | M8 |
| Pure-Rust syntax highlighting (`syntect 5.3`) | done | M8 |
| Document text direction (Auto / LTR / RTL) | done | M7/M8 |

All three views operate on the single canonical `DocumentBuffer`. Visual GFM
tables rewrite exact source byte spans with `unicode-width`-aligned columns as
single undoable transactions. Completion popups, auto-pairing, and formatting
guards automatically stay inactive inside YAML front matter, fenced code
blocks, inline code, and active IME composition.

## Images and gallery

| Feature | Status | Milestone |
|---|---|---|
| 5th sidebar mode: Workspace Image Gallery | done | M8 |
| Pixel dimensions, file size, and per-note reference counting | done | M8 |
| Gallery filters: `All` / `In Note` / `Orphans` | done | M8 |
| In-app Lightbox modal with 50%–250% zoom, copy Markdown, reveal | done | M4/M8 |
| Atomic link-rewriting image asset rename across workspace notes | done | M8 |
| Batch multi-image import into document-relative asset folder | done | M8 |
| Batch Orphan Move-to-Recycle-Bin cleanup | done | M8 |
| Paste image from clipboard & configurable relative asset folder | done | M4/M8 |
| Windows UNC/SMB zero-click Net-NTLMv2 blocking before syscalls | done | M8 |
| Strict local asset containment (`validate_local_asset_path`) | done | M8 |
| Opt-in SSRF-hardened remote image fetcher (DNS pin, redirects, 10 MB, magic-byte MIME/SVG) | done | M5/M8 |
| Image root path & optional remote root URL fallback | done | M5 |
| Third-party image uploader integration (PicGo/PicList/custom) | deferred | M5 |

Remote image loading is disabled by default and never uploads assets. Third-party
uploaders remain explicitly deferred pending a separate credentials and network
security review.

## Export and import

| Feature | Status | Milestone |
|---|---|---|
| Standalone HTML5 export with strict CSP & hydrated Math/Mermaid SVG | done | M2/M8 |
| Opt-in raw HTML export sanitized by Servo `ammonia` strict allowlist | done | M8 |
| Export profiles (`Document`, `Print`, `Minimal`, `Custom`) & `@page` CSS | done | M5/M8 |
| Front matter export options (title, meta tags, localized info panel) | done | M5/M8 |
| Native paginated PDF 1.7 export (`pdf-writer`, headers/footers, bookmarks) | done | M8 |
| High-DPI long PNG export (`resvg 0.49`, bounded pixels) | done | M5/M8 |
| Optional external Pandoc export (`docx`, `odt`, `epub`, `latex`, `rtf`) | done | M5/M8 |
| Optional external Pandoc import (`docx`, `odt`, `epub`, `rtf`, `html`, `htm`) | done | M5/M8 |
| Machine-local `TrustedToolsConfig` custom export (shell interpreters blocked) | done | M5/M8 |
| Embedded CJK/TrueType font subsetting in native PDF 1.7 | todo | M9 |

Pandoc is optional and never bundled. All external tool paths live exclusively
in machine-local `trusted-tools.json` and execute directly without a shell.

## Localization, security, and release governance

| Feature | Status | Milestone |
|---|---|---|
| 3 interface languages (`简体中文`, `繁體中文`, `English`) + system first-run | done | M6/M8 |
| Zero WebView / React / Node runtime dependencies | done | M8 |
| Zero third-party npm packages (pure Node 22 governance scripts) | done | M8 |
| `<= 500` lines per `.rs` file modularity enforcement | done | M8 |
| Headless `#[gpui::test]` UI integration suite (`ui_1`..`ui_10`) | done | M8 |
| Security & regression suite (`tests/security_and_bugs.rs`, `render_suite.rs`) | done | M8 |
| Publication & copyleft audit (`npm run audit:public`) | done | M0/M8 |
| Deterministic third-party notices (`npm run notices:generate` / `notices:check`) | done | M0/M8 |
| Monotonic `versionCode` & one-step bump (`npm run version:bump`) | done | M6/M8 |
| Windows per-machine NSIS (3-language) & MSI installers with branding | done | M6 |
| Linux `.deb`, `.rpm`, `.AppImage`, and Flatpak (`com.marksi.app`) | done | M6/M7/M8 |
| Opt-in GitHub Releases update check (zero telemetry) | done | M6/M8 |
| Release checksums (`SHA256SUMS.txt`) | done | M6 |
| Code signing | wip | M6 |
| Auto-update | todo | M6 |
| No telemetry / no account / no activation / no paid gates | done | M0 |

## Explicit non-goals

- Proprietary activation, license server, account system, or update entitlement.
- Third-party branding, icons, themes, translations, or proprietary assets.
- Bundling GPL Pandoc; Pandoc is optional and externally installed.
- Cloud sync in v1.
- Executing arbitrary scripts embedded in Markdown or user themes.
