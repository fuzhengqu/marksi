# Verification and delivery gate

MarkSI uses a repeatable, zero-warning automated verification gate before any
change or release is considered complete. A feature is not "done" because it
appears to work once by hand; it requires automated coverage across every
automatable layer plus honest documentation of manual OS-level checks.

## Required 10-gate verification suite (MarkSI 0.73)

All Rust gates run on the repository-pinned toolchain declared in
`rust-toolchain.toml` (`1.101.0` with `rustfmt` and `clippy`); CI installs that
toolchain with `rustup show` instead of a floating `stable` default.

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
2. Domain, security, parser, i18n, and filesystem changes have tests in
   `crates/marksi-core`.
3. Math, Mermaid, syntax highlighting, HTML/PDF/PNG export, and Pandoc changes
   have tests in `crates/marksi-render`.
4. User-visible UI changes have headless `#[gpui::test]` coverage in
   `crates/marksi-app/src/ui_tests.rs`.
5. Governance script changes have `node:test` coverage in `scripts/__tests__/`.
6. Fixed bugs include a regression test that would have caught them.
7. All 10 gates exit `0` with zero warnings on the pinned Rust 1.101.0
   toolchain.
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
    code fences, and completion trigger detection.
  - `round_trips_encodings_rope_utf16_tables_knowledge_and_gallery`: verifies
    GB18030 + CRLF and UTF-16LE BOM round-trips, Rope UTF-16 IME offsets and
    multi-cursor undo/redo, and CJK-aligned GFM table edits (along with core
    indexing and asset-helper round-trips).
  - `global_active_document_registry_blocks_duplicate_acquires`: verifies the
    process-wide registry rejects a second acquire of the same canonical path
    across windows and releases the path on drop.
- **Core module unit tests**:
  - `i18n*.rs` & `tests/i18n_tests.rs`: 535-key and 17-search-phrase parity
    across `en`, `zh-Hans`, and `zh-Hant`, placeholder preservation, legacy
    `zh-CN`/`zh-TW` normalization, and system-language detection.
  - `tests/settings_tests.rs` & `settings.rs`: default and original `main`
    parity, shortcuts/JSON/export-option validation, backward-compatible parsing,
    custom theme sanitization, and
    `merged_settings_save_preserves_other_window_changes` (top-level-key
    three-way merge against a per-window baseline).
  - `single_instance.rs`: loopback file handoff, folder handoff acceptance,
    UNC/device/non-text rejection, and live 64 KiB DoS resilience verifying
    legitimate secondary launches still succeed.
  - `history.rs` (including `prune_orphan_history`), `markdown.rs` (including
    `rope_stats_match_str_stats` proving Rope-based word/char/line counts match
    `&str` output), `paste.rs` (URL wrap, TSV-to-table, safe HTML-to-Markdown),
    `strict_markdown.rs`, `table_model.rs`, and `update.rs` (monotonic version
    parsing and repo URL prefix validation).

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
- `pdf_font_tests.rs`: `embeds_subset_cjk_truetype_font_when_available` verifies
  a real system TrueType font is subsetted (under 1.5 MB) and referenced as
  Type0/CIDFontType2 with `/Identity-H`, `/CIDToGIDMap`, `/ToUnicode`,
  `/FontFile2`, and the requested CJK codepoint (gracefully skips assertions
  when a host has no usable system TrueType CJK font; exercised on the Windows
  verification host); `ascii_documents_keep_type1_path_and_missing_fonts_are_rejected`
  and `sanitizes_non_ascii_when_no_true_type_font_is_used` verify the compact
  Type1/ASCII fallback path.
- `math.rs` / render suite on `latex-rust 4.0.2`: verifies SVG and RGBA output,
  malformed-TeX graceful errors, Mermaid diagrams, and empty-diagram errors.
- `highlight.rs`: unit coverage for HTML escaping and syntax token spans.

### `crates/marksi-app` (headless `#[gpui::test]` UI fidelity suite)

Headless GPUI integration tests in `crates/marksi-app/src/ui_tests.rs` execute
against a real GPUI `TestAppContext` / `VisualTestContext` and assert parity
with the original MarkSI UI specification:

- **Original shell structure**: 38px title bar elements (hamburger, wordmark,
  document title + dirty indicator, theme toggle, custom/native window
  controls), single-row `MenuOverlay` sections (`File`, `Edit`, `Format`,
  `View`, `Help`), exactly 3 sidebar tabs (`Files`, `Outline`, `Search`), and
  30px status bar facts/counts.
- **3-mode unified editor & CJK IME**: `LivePreview` default boot, switching
  `LivePreview` ↔ `Source` ↔ `Reading` with `scroll_anchor_line` and actual
  `ScrollHandle::set_offset` assertions (`ui_4_three_view_modes_and_scroll_anchor_preservation`),
  real `EntityInputHandler` CJK preedit (`replace_and_mark_text_in_range`) →
  commit (`replace_text_in_range`) followed by Chinese smart quotes, and
  single-instance file/folder handoff routed into the running window
  (`ui_9_handoff_opens_files_and_workspace_folders`).
- **App unit regressions**: `tab_state` cache reuse
  (`caches_stats_and_outline_until_revision_changes`), `markdown_parse`
  UNC/device/remote `file://` image-source classification
  (`image_source_classification_rejects_unc_and_remote_file_urls`), and
  `sidebar::icons` embedded SVG validation
  (`embedded_icons_are_valid_svg_documents`).
- **Original dialogs & settings**: Settings groups (including ShortcutEditor
  recording/conflict/reset and Advanced JSON settings), Quick Open (`Ctrl+P`),
  Reopen with encoding, Export dialog profiles/options, Pandoc dialog, Local
  history dialog, Draft recovery, Update dialog/notice, About dialog, and
  Image lightbox.
- **Original 4 color token palettes & custom themes**: Light (`#fbfbfa` /
  `#2f6f62`), Dark (`#1d2024` / `#78c6b5`), Sepia (`#f4ecd8` / `#8a5a2b`),
  High contrast (`#000000` / `#66e0ff`), System resolution, and typed JSON
  `CustomThemePalette` overrides.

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
  matrices with the `rust-toolchain.toml`-pinned Rust 1.101.0 toolchain
  (`rustup show`) and Node.js 22 (`npm test`, `cargo fmt --check`,
  `cargo test --workspace --locked`, `cargo build --release --locked`, plus
  `npm run notices:check` on Windows).
- `.github/workflows/flatpak.yml`: builds the pure-Rust Linux release binary,
  stages it (`npm run flatpak:stage`), validates AppStream metadata, builds the
  `com.marksi.app` Flatpak bundle on Ubuntu, and runs sandbox `ldd` checks.
- `.github/workflows/release-package.yml`: builds unsigned Windows (`.exe` NSIS
  and `.msi` WiX) and Linux (`.deb`, `.rpm`, `.AppImage`, `.flatpak`) packages
  on manual dispatch or `v*` tags (provisioning NSIS via Chocolatey when the
  Windows runner image omits `makensis`), keeps the Explorer `open` verb under
  a single ProgId extension so WiX does not emit duplicate `Registry` rows
  (locally validated with WiX 3.14.1 `candle`/`light`), normalizes artifact
  names, generates per-platform `THIRD_PARTY_NOTICES.md` and combined
  `SHA256SUMS.txt`, and publishes GitHub Releases using curated notes from
  `docs/releases/<tag>.md`.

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

The **v0.73** release artifacts build the pure-Rust + GPUI 0.3 native binary
preserving the original MarkSI UI 1:1 without WebView2 or WebKitGTK runtime
dependencies (release approved with the unperformed manual checks below
recorded as limitations).

### Published v0.73 release record (2027-01-01)

GitHub Release
[`v0.73`](https://github.com/fuzhengqu/marksi/releases/tag/v0.73) was published
as the repository's latest release from commit
`879b7632ef268452db5f8e8a653069c490b59478` by release workflow run
`53068141136`. The Windows job provisioned NSIS via Chocolatey and built both
installers; the WiX MSI source was also validated locally with WiX 3.14.1
`candle`/`light`. Tag and `main` `Build and test`, `Publication audit`,
`Flatpak`, and release workflow runs all passed.

| Asset | Size (bytes) | SHA-256 |
| --- | ---: | --- |
| `MarkSI_0.73_x64-setup.exe` | 8467714 | `9d2bb7c8db91567cd1bc0a615ab072e3732875c94f71c522290432415d2f3c88` |
| `MarkSI_0.73_x64.msi` | 12451840 | `1e9d15139208fe3efc325976ed2ef8e2a79ab1aa8997a58972efe5a348152d5a` |
| `MarkSI_0.73_amd64.deb` | 13629918 | `701736ecd9774d786ad6d454d44cb6e584a671d7af7b3b3cc43211497d5058cb` |
| `MarkSI-0.73-1.x86_64.rpm` | 13641594 | `5b17145b93c21f1065165fe669ce5d4622fe68b09280b717bc4e236e5a65eae1` |
| `MarkSI_0.73_amd64.AppImage` | 17168888 | `7cbed958d6e8817a409a06378410764554f4b9f8bc274f87cee6c84c37c98b5c` |
| `MarkSI_0.73_x86_64.flatpak` | 12257448 | `7d910f89f7fb9f38db7b1fe30b85a522f4c982ebae599c2809ff468ee0886134` |
| `SHA256SUMS.txt` | 735 | `dac07371b083e8401f3c90d901bb24819808c626f2c941c59081b2c54e4235cd` |
| `THIRD_PARTY_NOTICES-windows.md` | 396505 | `bd229c7eeaefa7c3ec29fbdbc0de1b3709b3abd2f3bc6b6a5a3ce819db34201f` |
| `THIRD_PARTY_NOTICES-linux.md` | 505978 | `db0b20d466bbc137e48f31f1d4ab846310dde4f4194a3524fbf02196324bfc08` |

Every digest listed in `SHA256SUMS.txt` was verified against the GitHub
Release asset digest, and the release body matched `docs/releases/v0.73.md`.

## Limits and manual release checks

Headless `#[gpui::test]` and Rust integration suites verify core logic,
security boundaries, rendering outputs, and GPUI view state transitions, but
several OS-level paths cannot be fully automated in a headless CI environment
and remain mandatory manual release checks before tagging.

### Manual smoke checks performed for this v0.73 candidate (2026-12-30)

On Windows 11 Pro (`10.0.26300`) with AMD Radeon graphics:

- `target/release/marksi.exe --version` printed `MarkSI 0.73.0` and exited 0;
  `--help` printed usage and exited 0.
- Launching the release binary with a UTF-8 CJK Markdown fixture created a
  visible top-level window and visually rendered the custom title bar, 3-tab
  sidebar, Live Preview heading/paragraph/GFM table/code card, and 30px status
  bar (`实时预览`, `UTF-8`, `LF`, counts) on Direct3D 11 without crashing.
- Single-instance handoff: launching a second process with another Markdown
  file exited 0 and the primary window title changed from `smoke-a.md — MarkSI`
  to `smoke-b.md — MarkSI`; launching a second process with a workspace folder
  exited 0 while the primary window stayed alive.
- After replacing the sidebar glyphs with embedded SVG icons, a fresh release
  launch and screenshot verified the `文件` tab renders the folder outline and
  the `大纲` / `搜索` tabs render list and magnifier icons with no hollow
  placeholder box.

Not yet performed in this environment (remain manual before/after tagging as
applicable): theme/view/dialog interaction sweeps, live Microsoft Pinyin
candidate window, native `rfd` pickers, OS drag-and-drop, Recycle Bin restore,
installer UAC/SmartScreen checks, Linux Wayland/X11 + wgpu sessions, and
Flatpak runtime validation.

The following OS-level checks remain the manual release checklist. For the
v0.73 release, maintainer approval was given with the unperformed checks below
recorded explicitly as limitations rather than claimed as verified:

- **Live GPU presentation & visual parity**: launch the release binary
  interactively on Windows 10/11 (Direct3D 11) and Linux (Wayland and X11 +
  Vulkan/wgpu), verifying HiDPI scaling, font rendering, all four built-in
  themes, custom JSON theme loading, and side-by-side parity with the README
  screenshots across Live Preview, Source, Reading, MenuOverlay, and Settings.
- **Native OS dialogs and shell integration**: verify `rfd` native Open File,
  Open Folder, Save As, and Export pickers; OS drag-and-drop; `open::that`
  reveal-in-folder / external link opening; and OS Recycle Bin / Trash restore
  after deleting a workspace file.
- **Live OS CJK IME candidate windows**: headless tests verify
  `EntityInputHandler` preedit/commit flows; real Windows Microsoft Pinyin /
  Wubi, Japanese/Korean IMEs, and Linux IBus / Fcitx5 candidate window
  positioning (`bounds_for_range`) remain manual release checks.
- **Native PDF 1.7 fonts**: non-ASCII documents now embed a subsetted TrueType
  (`glyf`) system font as Type0/CIDFontType2 (automated tests assert the subset
  size, font dictionaries, and CJK codepoint). Remaining limits are honest:
  CFF/OpenType-CFF fonts (for example `NotoSansCJK` `.ttc`/`.otf`) and
  variable-only fonts are skipped, and when no usable `glyf` font is present the
  export falls back to Type 1 fonts with `pdf_ascii_safe` transliteration.
  Verify visually that headers/footers, bold headings (`FillStroke`), code
  blocks, and CJK glyph advances render correctly in a real PDF viewer on
  Windows and Linux, and set `MARKSI_PDF_CJK_FONT` where the default font search
  needs an override (e.g., minimal Linux containers).
- **Large-document rendering limits**: per-revision caches avoid per-frame
  document copies and re-parsing, but Live Preview and Reading still construct
  all rows/blocks for the document (no viewport virtualization yet); documents
  above 500,000 characters trigger Large File Mode and are best edited in Source
  view. Interactive scroll/typing smoothness on multi-megabyte documents remains
  a manual check.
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
gates, plus completion (or explicit maintainer acceptance with the gaps
documented) of the manual release checks above.

## Bug workflow

1. Reproduce the bug with a failing automated test when possible.
2. Fix the smallest responsible path while keeping `.rs` files `<= 500` lines.
3. Re-run the focused test and the full 10-gate verification suite.
4. Keep the regression test in the repository.
5. Do not start the next feature while any gate is red.
