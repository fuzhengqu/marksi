# MarkSI feature inventory

Status values: `todo`, `wip`, `done`, `deferred`, `not-applicable`.

This is a living feature inventory for **MarkSI 0.73** (the original MarkSI UI
powered by the pure-Rust + GPUI 0.3 engine). Milestone scope, ordering, and
exit criteria are defined in [`docs/roadmap.md`](roadmap.md). A feature is not
`done` until its implementation and required tests are complete and the full
verification gate passes.

## Shell and window

| Feature | Status | Milestone |
|---|---|---|
| Pure-Rust GPUI 0.3 native window (D3D11 / Wayland-X11 + wgpu) | done | M8 |
| Custom 38px title bar with drag region | done | M1/M8 |
| Hamburger overlay menu (File / Edit / Format / View / Help) | done | M1/M8 |
| Minimize / maximize / close controls | done | M1/M8 |
| Native title bar option (GPUI OS decorations) | done | M6/M8 |
| Multiple document windows (per-window recovery drafts) | done | M6/M8 |
| Fullscreen (`F11`) / always on top | done | M6/M8 |
| Window size / position / session restore | done | M6/M8 |
| Quiet 30px status bar (encoding, EOL, mode, counts) | done | M1/M8 |
| Resizable 3-tab sidebar (Files / Outline / Search, 270px default) | done | M1/M8 |
| Built-in themes (Light, Dark, Sepia, High contrast) | done | M1/M6/M8 |
| System appearance following (`WindowAppearance`) | done | M6/M8 |
| Safe typed JSON custom themes (+ legacy `--token: #RRGGBB` CSS import) | done | M6/M8 |
| Zoom in / out / reset (80%–160%) | done | M4/M8 |
| Keyboard shortcut editor & customization | done | M6/M8 |
| Advanced JSON settings editor | done | M6/M8 |
| Single-instance CSPRNG 256-bit handoff with 8 KiB bounded reader (files & open workspace folders) | done | M6/M8 |
| CLI file open, `--version`, and `--help` | done | M6/M8 |
| Windows 11 Snap Layouts polish | todo | M6 |

MarkSI 0.73 preserves the original shell 1:1 (38px title bar, hamburger
single-row overlay menu, 270px 3-tab Files/Outline/Search sidebar, centered
860px writing column, and 30px status bar) while rendering natively through
GPUI 0.3 without WebView2, WebKitGTK, React, or Node.js runtime dependencies.
Builds pin Rust 1.101.0 through `rust-toolchain.toml`; pure-Rust math uses
`latex-rust 4.0.2`.

Secondary launches forward both Markdown file paths and workspace folder paths
to the running window after validating the target (UNC/device paths and non-text
files are rejected); the running window opens folders as workspaces and files as
documents.

Five appearances are available: System, Light (`#fbfbfa` / `#2f6f62`), Dark
(`#1d2024` / `#78c6b5`), Sepia (`#f4ecd8` / `#8a5a2b`), and High contrast
(`#000000` / `#66e0ff`). Custom themes in the app data `themes` folder (up to
48 files, 256 KB each) are validated as typed JSON palettes (`CustomThemePalette`,
`#RRGGBB` / `#RRGGBBAA` hex tokens only); legacy `.css` files import only
literal `--token: #RRGGBB` lines and ignore `@import`, `url()`, and CSS rules.

## Files and workspace

| Feature | Status | Milestone |
|---|---|---|
| Rope-backed canonical document buffer (`ropey::Rope`) | done | M8 |
| New / open / save / save as / H1 default save name | done | M1/M5/M8 |
| Encoding detection, preservation, and explicit encoding reopen | done | M1/M4/M8 |
| Line ending (`LF` / `CRLF`) & BOM detection and preservation | done | M1/M8 |
| Atomic save (temp file + replace) | done | M1/M8 |
| Process-wide active document registry preventing silent double-open overwrites across windows | done | M8 |
| Recent files & pinned files/folders in Files tab | done | M1/M4/M8 |
| Open folder & drag/drop file or folder to open | done | M1/M8 |
| Unsaved-change close protection | done | M1/M8 |
| File tree with lazy expansion & recursive flat file list toggle | done | M1/M4/M8 |
| File operations (rename / duplicate / move / safe delete via OS Recycle Bin) | done | M4/M8 |
| External change detection | done | M3/M8 |
| Autosave and per-window recovery drafts | done | M3/M8 |
| Local history snapshots (40/doc, 4 MB cap) + orphan pruning | done | M4/M8 |
| Quick open (`Ctrl+P`) across recent files and workspace | done | M3/M8 |
| Unicode-safe workspace full-text search (`regex::RegexBuilder`) | done | M3/M8 |
| Large file mode (500,000-char threshold + Reading confirmation card) | done | M4/M7/M8 |
| File associations / installer integration | done | M6 |
| Live filesystem watcher (`notify`) integration | wip | M8 |

Workspace file operations verify canonical containment inside the open
workspace root, reject traversal, reserved names, and unsupported extensions,
and update the open document, recent entries, pins, and history snapshots on
rename or move. Workspace deletion uses the OS Recycle Bin on Windows
(`SHFileOperationW` with `FOF_ALLOWUNDO`) or FreeDesktop Trash on Linux where
supported, with explicit confirmation.

Unicode-safe workspace search uses `regex::RegexBuilder` with Unicode
case-folding so matched offsets always land on valid UTF-8 character boundaries
even on length-changing characters (`İ`, `ẞ`, `K`), with per-file size and
result caps.

## Editor and Markdown

| Feature | Status | Milestone |
|---|---|---|
| 3-mode unified views (`Source` / `Live Preview` / `Reading`) | done | M2/M5/M8 |
| Scroll anchor preservation across view switches | done | M8 |
| Markdown source editor with syntax highlighting (`syntect 5.3`) | done | M1/M8 |
| Live preview headings, quotes, rules, alerts, lists, task checkboxes | done | M5/M7/M8 |
| Live preview code cards with language badge & copy button | done | M7/M8 |
| Reading-view code copy button (omitted from print/PNG/HTML export) | done | M7/M8 |
| Tables in live preview & reading view (CJK display-width alignment) | done | M2/M7/M8 |
| YAML front matter card & metadata extraction | done | M4/M7/M8 |
| Pure-Rust LaTeX math (`latex-rust` + embedded STIX Two Math) | done | M4/M7/M8 |
| Pure-Rust Mermaid diagrams (`mermaid-rs-renderer`, zero JS) + source copy | done | M5/M7/M8 |
| Ctrl+Click external links, anchor jumps, local Markdown links & fragments | done | M7/M8 |
| Footnotes & footnote definition cards in live preview | done | M4/M7/M8 |
| Formatting shortcuts, undo/redo, find and replace, multi-cursor editing | done | M1/M2/M8 |
| Focus mode (`Ctrl+Alt+F`), Typewriter mode (`Ctrl+Alt+T`), Read-only (`Ctrl+Alt+R`) | done | M4/M8 |
| Auto pair brackets and Markdown markers (literal-context guarded) | done | M4/M8 |
| Smart punctuation (opt-in, fixed CJK paragraph quote parity) | done | M4/M8 |
| Emoji autocomplete (`:`) & smart paste (URL wrap, TSV table, safe HTML) | done | M4/M8 |
| Native CJK IME (`EntityInputHandler`) with UTF-16 ↔ UTF-8 safety | done | M7/M8 |
| CommonMark + GFM (`comrak 1.4`) + strict/lax normalization toggle | done | M2/M5/M8 |
| `[TOC]` table of contents, highlight (`==`), sub (`~`), sup (`^`), link refs | done | M4/M8 |
| Opt-in raw HTML sanitization (`ammonia` allowlist + strict CSP on export) | done | M2/M8 |
| Document text direction (Automatic / LTR / RTL) | done | M7/M8 |
| Outline panel & word / character / line counts | done | M1/M8 |
| Per-revision text, parse, stats, and outline caches (no per-frame document clone) | done | M7/M8 |

All three views read from the single canonical `DocumentBuffer` (`ropey::Rope`)
with no HTML-to-Markdown round trip. During IME composition, global shortcuts,
auto-pair, smart punctuation, and emoji autocomplete stay inactive so committed
CJK text and punctuation appear exactly once.

To keep scrolling, cursor movement, and theme updates responsive on large
documents, the app caches the document text snapshot, line ranges, parsed tables,
footnote definitions, link references, outline, and status-bar statistics per
`(doc_id, buffer_revision)`; rendering never clones the full `DocTab` (and its
undo history) on each frame. Extreme multi-megabyte documents are still rendered
without viewport virtualization, and the 500,000-character Large File Mode gate
caps optional rich analysis.

## Images

| Feature | Status | Milestone |
|---|---|---|
| Insert local image (`Ctrl+Shift+I`), drag/drop, clipboard paste | done | M4/M8 |
| Copy image to configurable document-relative asset folder | done | M4/M8 |
| Windows UNC/SMB zero-click Net-NTLMv2 blocking before syscalls | done | M8 |
| Strict local asset containment (`validate_local_asset_path`) | done | M8 |
| Inline local images in live preview & reading view | done | M4/M7/M8 |
| Remote & missing-image inert placeholders by default | done | M4/M8 |
| Image lightbox (`50%–400%` zoom, `+`/`-`/`0`/`Esc`) | done | M4/M8 |
| Image context menu (view, contain/cover fit, original size, local actions) | done | M5/M8 |
| Image width & height attributes (`{width=... height=... fit=...}`) | done | M5/M8 |
| Opt-in SSRF-hardened remote image fetcher (DNS pin, redirects, 10 MB, magic-byte MIME/SVG) | done | M5/M8 |
| Image root path mode & optional remote root URL fallback | done | M5/M8 |
| Third-party image uploader integration (PicGo/PicList/custom) | deferred | M5 |

Remote image loading is disabled by default and never uploads assets. When
enabled, `fetch_remote_image_hardened` validates URLs and private IPs, pins
verified DNS addresses, validates up to 3 manual redirects, streams at most
10 MB, and checks payload magic bytes and script-free SVGs. Fetched images are
cached by SHA-256-derived filenames under the app-data `remote-image-cache`
folder and failed requests are memoized for the session; relative image URLs can
resolve against an optional `image_root_url`. Third-party uploaders remain
deferred pending a separate credentials and network review.

## Export and import

| Feature | Status | Milestone |
|---|---|---|
| Standalone HTML5 export with strict CSP & hydrated Math/Mermaid SVG | done | M2/M8 |
| Export profiles (`Document`, `Print`, `Minimal`, `Custom`) & `@page` CSS | done | M5/M8 |
| Front matter export options (title, meta tags, localized info panel) | done | M5/M8 |
| Native paginated PDF 1.7 export (`pdf-writer`, paper, headers/footers, bookmarks, embedded TrueType/CJK font subsetting) | done | M2/M8 |
| High-DPI PNG export (`resvg 0.49`, bounded dimensions/pixels) | done | M5/M8 |
| Copy as Markdown / HTML / plain text (`Ctrl+Alt+C/H/P`) | done | M4/M8 |
| Optional external Pandoc export (`docx`, `odt`, `epub`, `latex`, `rtf`) | done | M5/M8 |
| Optional external Pandoc import (`docx`, `odt`, `epub`, `rtf`, `html`, `htm`) | done | M5/M8 |
| Machine-local `TrustedToolsConfig` custom export (shell interpreters blocked) | done | M5/M8 |
| Embedded CJK/TrueType font subsetting in native PDF 1.7 | done | M8 |

Native PDF 1.7 export embeds a subsetted TrueType (`glyf`) system font as a
Type0/CIDFontType2 font with `/Identity-H`, `/CIDToGIDMap`, `/ToUnicode`, glyph
widths and a Flate-compressed `/FontFile2` whenever a document contains
non-ASCII text. ASCII-only documents keep the compact Type1 path; CFF,
variable-only, or unavailable fonts are skipped and the Type1 transliteration
fallback is used. Set `MARKSI_PDF_CJK_FONT` to override the candidate system
font.

Pandoc is optional and never bundled. External tool paths live strictly in
machine-local `trusted-tools.json` and execute directly with an argument vector
without a shell.

## Localization, security, and release governance

| Feature | Status | Milestone |
|---|---|---|
| 3 interface languages (`简体中文`, `繁體中文`, `English`) + system first-run | done | M5/M6/M8 |
| Zero WebView / React / Node runtime dependencies | done | M8 |
| Zero third-party npm packages (pure Node 22 governance scripts) | done | M8 |
| `<= 500` lines per `.rs` file modularity enforcement | done | M8 |
| Headless `#[gpui::test]` UI integration suite (`crates/marksi-app/src/ui_tests.rs`) | done | M8 |
| Security & regression suite (`tests/security_and_bugs.rs`, `render_suite.rs`) | done | M8 |
| Publication & copyleft audit (`npm run audit:public`) | done | M0/M8 |
| Deterministic third-party notices (`npm run notices:generate` / `notices:check`) | done | M0/M8 |
| Monotonic `versionCode` & one-step bump (`npm run version:bump`) | done | M6/M8 |
| Windows per-machine NSIS (3-language) & MSI installers with branding | done | M6 |
| Linux `.deb`, `.rpm`, `.AppImage`, and Flatpak (`com.marksi.app`) | done | M6/M7/M8 |
| Opt-in GitHub Releases update check (manual + 24h automatic, zero telemetry) | done | M6/M8 |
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
