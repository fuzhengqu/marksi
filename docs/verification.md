# Verification and delivery gate

MarkSI uses a repeatable, zero-warning automated verification gate before any
change or release is considered complete. A feature is not "done" because it
appears to work once by hand; it requires automated coverage across every
automatable layer plus honest documentation of manual OS-level checks.

## Required 10-gate verification suite (MarkSI 0.73)

Run from the repository root:

1. **Modularity gate**: verify every `.rs` file under `crates/` has `<= 500`
   lines (`vendor/` excluded).
2. **Rust formatting gate**:
   ```bash
   cargo fmt -p marksi-core -p marksi-render -p marksi -- --check
   ```
3. **Rust lint gate (zero warnings)**:
   ```bash
   cargo clippy --workspace --all-targets -- -D warnings
   ```
4. **Rust workspace unit, security, render, and headless GPUI UI test gate**:
   ```bash
   cargo test --workspace
   ```
5. **Release build gate**:
   ```bash
   cargo build --release --locked
   ```
6. **Release binary CLI smoke gate**:
   ```bash
   ./target/release/marksi --version   # prints: MarkSI 0.73.0
   ./target/release/marksi --help      # exits 0
   ```
7. **Governance script unit tests (zero-dependency Node.js 22)**:
   ```bash
   npm test
   ```
8. **Flatpak metadata & staging validation**:
   ```bash
   npm run flatpak:check
   ```
9. **Third-party notices parity check**:
   ```bash
   npm run notices:check
   ```
10. **Publication & copyleft audit**:
    ```bash
    npm run audit:public
    ```

## Definition of done

A change is deliverable only when all of these are true:

1. Every `.rs` file in `crates/` stays at or below 500 lines.
2. Domain, security, parser, and filesystem changes have tests in
   `crates/marksi-core`.
3. Math, Mermaid, syntax highlighting, HTML/PDF/PNG export, and Pandoc changes
   have tests in `crates/marksi-render`.
4. User-visible studio UI changes have headless `#[gpui::test]` coverage in
   `crates/marksi-app/src/ui_tests.rs`.
5. Governance script changes have `node:test` coverage in `scripts/__tests__/`.
6. Fixed bugs include a regression test that would have caught them.
7. All 10 gates exit `0` with zero warnings.
8. Manual OS-level limitations are recorded honestly below rather than claimed
   as automated.

## Current automated coverage

### `crates/marksi-core` (unit tests + `tests/security_and_bugs.rs`)

- **Security & threat-model regression suite (`tests/security_and_bugs.rs`)**:
  - `blocks_unc_smb_and_device_paths_including_encoded_variants`: verifies
    `is_unc_or_device_path` rejects UNC (`\\server\share`), network-relative
    (`//server/share`), `\\?\UNC\...`, `\\.\PhysicalDrive0`, remote
    `file://` / `file:////`, mixed slashes, and single/double percent-encoded
    variants prior to filesystem syscalls while allowing safe relative and
    local `file:///C:/...` paths.
  - `enforces_local_asset_containment_within_workspace_or_doc_root`: verifies
    `validate_local_asset_path` permits assets inside active roots and blocks
    outside absolute paths, `..` traversal, UNC paths, and rootless reads.
  - `custom_css_importer_neutralizes_hex_escapes_and_import_url`: verifies
    `import_safe_legacy_css_tokens` discards `@\69mport`, `\75rl(...)`, and
    `expression(...)` while importing only validated `#RRGGBB` hex tokens.
  - `csprng_token_and_bounded_line_reader_defeat_dos`: verifies 64-hex-char
    (256-bit) non-repeating OS CSPRNG tokens from `getrandom` and confirms
    `read_bounded_line` rejects oversized 10 KB payloads above the 8 KiB cap.
  - `ssrf_ip_and_magic_byte_mime_checks_reject_attacks`: verifies `is_private_ip`
    across IPv4 loopback, RFC 1918, link-local (`169.254.169.254`), CGNAT,
    IPv6 loopback, ULA, link-local, and IPv4-mapped private ranges; verifies
    `validate_remote_url` rejects localhost, metadata IPs, credentials, and
    `file:` schemes; verifies `sniff_safe_image_mime` accepts PNG/JPEG/safe SVG
    and rejects HTML, `<script>`, `onload`, `<foreignObject>`, and external
    SVG `href`.
  - `trusted_tools_blocks_shells_and_round_trips`: verifies `TrustedToolsConfig`
    rejects `cmd.exe`, `powershell.exe`, `/bin/sh`, UNC paths, and newline
    argument injection while round-tripping atomic JSON persistence.
  - `unicode_case_insensitive_search_never_panics_and_creates_folders`:
    verifies `create_workspace_folder`, `create_workspace_file`, and Unicode
    case-insensitive search over `İ`, `ẞ`, and `K` without UTF-8 boundary
    panics.
  - `chinese_smart_quotes_multi_cursor_and_completion_triggers`: verifies
    Chinese smart-quote parity (`他说“你好”`), multi-cursor formatting that skips
    code fences, and `/` / `[[` / `#` / `:` completion trigger detection.
  - `round_trips_encodings_rope_utf16_tables_knowledge_and_gallery`: verifies
    GB18030 + CRLF and UTF-16LE BOM round-trips, Rope UTF-16 IME offsets and
    multi-cursor undo/redo, CJK-aligned GFM table edits, `KnowledgeIndex`
    resolution and tag trees, and `scan_workspace_gallery` +
    `rename_gallery_asset` link rewriting.
- **Core module unit tests**:
  - `single_instance.rs`: loopback file handoff + live 64 KiB DoS resilience
    test verifying legitimate secondary launches still succeed.
  - `gallery.rs`, `history.rs` (including `prune_orphan_history`),
    `knowledge.rs`, `markdown.rs`, `paste.rs` (URL wrap, TSV-to-table, safe
    HTML-to-Markdown), `strict_markdown.rs`, `table_model.rs`, `update.rs`
    (monotonic version parsing and repo URL prefix validation).

### `crates/marksi-render` (unit tests + `tests/render_suite.rs`)

- `highlights_rust_and_sanitizes_html_export_with_csp_and_hydrated_svgs`:
  verifies `syntect` HTML spans, `ammonia` raw-HTML script/onerror stripping,
  escaped front-matter metadata, strict `Content-Security-Policy` header, and
  hydrated Math + Mermaid `<svg>` blocks in standalone HTML5 export.
- `renders_math_and_mermaid_svgs_and_bitmaps_with_graceful_errors`: verifies
  `latex-rust` SVG and `resvg` RGBA rendering, graceful `Err` on malformed TeX,
  `mermaid-rs-renderer` SVG/RGBA rendering, and empty-diagram error handling.
- `exports_valid_multipage_pdf_and_bounded_png`: verifies multi-page `%PDF-1.`
  output terminating with `%%EOF` from `pdf-writer` and valid `\x89PNG` output
  from `resvg` + `image`.
- `highlight.rs`: unit coverage for HTML escaping and syntax token spans.

### `crates/marksi-app` (10 headless `#[gpui::test]` UI integration tests)

All 10 tests in `crates/marksi-app/src/ui_tests.rs` execute against a real
GPUI `TestAppContext` / `VisualTestContext` with `StudioApp`:

1. `ui_1_studio_window_boots_with_welcome_doc_and_sidebar`: default 1 tab,
   `ViewMode::LivePreview`, open sidebar, and welcome content.
2. `ui_2_cjk_ime_preedit_commit_and_chinese_smart_quotes`: real
   `EntityInputHandler` marked preedit (`replace_and_mark_text_in_range`) →
   commit (`replace_text_in_range`) for CJK text followed by Chinese smart
   quotes (`他说你好“世界”`).
3. `ui_3_three_mode_view_switch_preserves_scroll_anchor_line`: jumping to line
   18 and switching `LivePreview` → `Source` → `Reading` → `LivePreview`
   preserves `scroll_anchor_line == 18`.
4. `ui_4_multi_tabs_dirty_tracking_and_split_view_toggle`: creating tabs,
   marking dirty state, toggling Split View secondary pane, and closing tabs.
5. `ui_5_visual_table_cell_edit_row_insert_alignment_and_undo`: inline CJK
   cell edit, row insertion, column alignment cycling, Markdown write-back, and
   multi-step Undo restoration.
6. `ui_6_slash_command_filter_and_block_insertion`: `/merm` slash trigger
   filtering and inserting a fenced Mermaid block.
7. `ui_7_wikilinks_backlinks_unlinked_mention_conversion_and_tags`: workspace
   indexing, hierarchical `#core/rust` tags, unlinked mention detection,
   1-click conversion to `[[Architecture]]`, and `[[WikiLink]]` navigation.
8. `ui_8_gallery_scan_orphan_filter_and_link_rewriting_rename`: gallery scan,
   `GalleryFilter::Orphan` filtering, and `rename_gallery_image` rewriting note
   references atomically.
9. `ui_9_command_palette_fuzzy_filter_and_action_execution`: fuzzy filtering
   (`gallery`, `split`) and dispatching studio actions.
10. `ui_10_all_builtin_themes_and_safe_custom_json_theme_switch`: switching all
    built-in palettes (`Light`, `Dark`, `Sepia`, `Contrast`) plus overriding
    with a typed `CustomThemePalette` JSON theme.

### Zero-dependency Node 22 governance suite (`scripts/__tests__/*.test.mjs`)

`npm test` runs Node's built-in test runner (`node --test`) with zero
third-party npm packages across:

- `versioning.test.mjs`: two-part product versions, monotonic `versionCode`,
  `0.99.0 → 1.0.0`, milestone jumps, and rejection of `0.100.0` or non-increasing
  codes.
- `artifact-names.test.mjs`: two-part product filename normalization, stripping
  WiX language suffixes, and idempotent reruns.
- `checksums.test.mjs`: recursive artifact discovery, extension filtering,
  uppercase SHA-256 formatting, and empty-bundle error handling.
- `flatpak.test.mjs`: `com.marksi.app` manifest, desktop entry, AppStream ID,
  release version parity, and staging icon verification.
- `notices.test.mjs`: root `Cargo.toml` + `vendor/` + Cargo registry license
  collection, copyright filtering, license deduplication, and deterministic
  `THIRD_PARTY_NOTICES.md` rendering.

## Continuous integration

- `.github/workflows/publication-audit.yml`: runs `npm run audit:public` on
  Ubuntu with Node.js 22 only (verifying zero credentials, local paths,
  forbidden terms, version sync across manifests/lockfiles, bilingual READMEs,
  MIT license, and zero copyleft dependencies across `vendor/*/Cargo.toml` and
  `THIRD_PARTY_NOTICES.md`).
- `.github/workflows/build-test.yml`: runs Windows and Ubuntu build/test
  matrices with Rust stable and Node.js 22 (`npm test`, `cargo fmt --check`,
  `cargo test --workspace --locked`, `cargo build --release --locked`, plus
  `npm run notices:check` on Windows).
- `.github/workflows/flatpak.yml`: builds the pure-Rust Linux release binary,
  stages it (`npm run flatpak:stage`), validates AppStream metadata, builds the
  `com.marksi.app` Flatpak bundle on Ubuntu, and runs sandbox `ldd` checks.
- `.github/workflows/release-package.yml`: builds unsigned Windows (`.exe` NSIS
  and `.msi` WiX) and Linux (`.deb`, `.rpm`, `.AppImage`, `.flatpak`) packages
  on manual dispatch or `v*` tags, normalizes artifact names, generates
  per-platform `THIRD_PARTY_NOTICES.md` and combined `SHA256SUMS.txt`, and
  publishes GitHub Releases using curated notes from `docs/releases/<tag>.md`.

## Historical release lineage (v0.41–v0.72)

Releases `v0.41` through `v0.72` were built on the legacy Tauri/WebView stack
and published six verified unsigned installers per tag (`MarkSI_<ver>_x64.msi`,
`MarkSI_<ver>_x64-setup.exe`, `MarkSI_<ver>_amd64.deb`,
`MarkSI-<ver>-1.x86_64.rpm`, `MarkSI_<ver>_amd64.AppImage`,
`MarkSI_<ver>_x86_64.flatpak`) along with matching `SHA256SUMS.txt` digests
and per-platform `THIRD_PARTY_NOTICES.md` snapshots (including `v0.70`
per-machine migration, `v0.71` WiX banner/welcome artwork revision, and `v0.72`
NSIS header-slot removal). Full historical SHA-256 digests remain recorded in
each GitHub Release's `SHA256SUMS.txt` and git history.

Starting with **v0.73**, all six platform installers ship the pure-Rust + GPUI
0.3 native binary without WebView2 or WebKitGTK runtime dependencies.

## Limits and manual release checks

Headless `#[gpui::test]` and Rust integration suites verify core logic,
security boundaries, rendering outputs, and GPUI view state transitions, but
several OS-level paths cannot be fully automated in a headless CI environment
and remain mandatory manual release checks before tagging:

- **Live GPU presentation**: launch the release binary interactively on Windows
  10/11 (Direct3D 11) and Linux (Wayland and X11 + Vulkan/wgpu), checking HiDPI
  scaling, font rendering, all five built-in themes, Split View, and custom
  JSON theme loading.
- **Native OS dialogs and shell integration**: verify `rfd` native Open File,
  Open Folder, Save As, and Export pickers; OS drag-and-drop; `open::that`
  reveal-in-folder / external link opening; and OS Recycle Bin / Trash restore
  after deleting a workspace file or orphan gallery image.
- **Live OS CJK IME candidate windows**: `ui_2` verifies `EntityInputHandler`
  preedit/commit flows headlessly; real Windows Microsoft Pinyin / Wubi,
  Japanese/Korean IMEs, and Linux IBus / Fcitx5 candidate window positioning
  (`bounds_for_range`) remain manual release checks.
- **Native PDF 1.7 CJK glyph limitation**: `pdf-writer` currently uses PDF
  standard Type 1 fonts (`Helvetica`, `Helvetica-Bold`, `Courier`) and
  transliterates non-ASCII characters via `pdf_ascii_safe`. Documents heavy in
  CJK characters should use standalone HTML5 print-to-PDF or optional Pandoc
  until embedded TrueType font subsetting lands in M9.
- **External Pandoc & custom export**: Pandoc is external (GPL-2.0-or-later as
  a separate program), not bundled, and may fetch remote images referenced by a
  document; verify DOCX/EPUB export and import on a fresh host with Pandoc
  installed. Custom export timeouts (60 s) terminate the direct child process
  only.
- **Remote image fetching (opt-in)**: `fetch_remote_image_hardened` is off by
  default and tested for URL, private-IP, DNS pinning logic, and magic-byte
  MIME/SVG validation; verify live HTTPS image fetching and cache clearing on
  both Windows and Linux when testing the opt-in flow.
- **Windows installers & UAC**: installers are unsigned (`NotSigned`
  Authenticode), so SmartScreen warnings, elevated per-machine upgrades from
  older releases, Apps & Features single-entry migration, Explorer Markdown
  double-click handoff, and clean uninstall remain manual checks.
- **Linux Flatpak build**: `flatpak-builder` runs on Ubuntu CI; Windows hosts
  run `npm run flatpak:check` and staging validation only.
- **Accessibility & screen readers**: real sessions with NVDA, Narrator, and
  Orca plus OS high-contrast API integration remain manual / future work.

No finite test suite can prove mathematical zero-defect status. The MarkSI
delivery standard is zero known reproducible failures across all 10 automated
gates, plus completion of the manual release checks above.

## Bug workflow

1. Reproduce the bug with a failing automated test when possible.
2. Fix the smallest responsible path while keeping `.rs` files `<= 500` lines.
3. Re-run the focused test and the full 10-gate verification suite.
4. Keep the regression test in the repository.
5. Do not start the next feature while any gate is red.
