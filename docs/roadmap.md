# MarkSI roadmap and milestone control

This document is the planning source of truth for milestone scope, order, and
exit criteria. [`docs/features.md`](features.md) remains the detailed feature
inventory. Public security, licensing, and version policies are enforced by
`scripts/publication-audit.mjs`.

## Current snapshot

- Product version: **0.73**
- Technical version: **0.73.0** (`versionCode: 73`)
- Milestones **M0, M1, M2, M3, M4, M5, and M7** are complete; **M8
  (MarkSI 0.73)** implementation is complete and the v0.73 release is approved
  for publication, with manual OS checks not performed in the current
  environment documented honestly as limitations in
  [`docs/verification.md`](verification.md) (third-party image uploaders remain
  explicitly deferred from M5 pending a separate credential and network
  review).
- **M8 (MarkSI 0.73)** migrated the underlying engine to **pure Rust + GPUI
  0.3** across a 3-crate workspace (`crates/marksi-core`, `crates/marksi-render`,
  `crates/marksi-app`) while preserving MarkSI's original UI 1:1 (38px title
  bar, hamburger single-row overlay menu, 270px 3-tab Files/Outline/Search
  sidebar, centered 860px writing column, 30px status bar, all 4 built-in color
  palettes, all original dialogs/settings/shortcuts, and 3-locale i18n). It
  removes WebView2/WebKitGTK, React, and Node.js runtime dependencies, ships
  pure-Rust LaTeX 4.0.2/Mermaid/syntect/CSP HTML5/native PDF 1.7 with embedded
  TrueType/CJK font subsetting/PNG pipelines, adds native CJK IME
  (`EntityInputHandler`), per-revision rendering caches, multi-window settings
  merge, folder handoff, hardened remote image caching, and core reliability
  fixes, and enforces 6 defense-in-depth security controls. Builds pin Rust
  1.101.0 via `rust-toolchain.toml`.
- **M6** platform/release infrastructure is largely complete (Windows NSIS/MSI
  installers, Linux deb/rpm/AppImage/Flatpak, single-instance handoff, CLI open,
  update checks, checksums, CI matrices); code signing, auto-update, and Windows
  11 Snap Layouts polish remain open.

## Milestone definitions

### M0 — Foundation and release governance

Scope: MIT licensing, deterministic third-party notices, security policy,
monotonic `versionCode` bumping, publication audit, and CI workflows.

Status: **complete**. Zero-dependency Node 22 governance scripts (`npm test`,
`npm run audit:public`, `npm run notices:check`, `npm run flatpak:check`,
`npm run version:bump`) guard every commit and release.

### M1 — Desktop foundation

Scope: window shell (38px title bar, hamburger menu, 3-tab sidebar, 30px status
bar), editor, file open/save, encoding/BOM/EOL preservation, atomic writes,
themes, outline, search, recent files, and close protection.

Status: **complete** (preserved 1:1 on the GPUI 0.3 native shell in M8).

### M2 — Editing, preview, and export

Scope: Source / Live Preview / Reading modes, sanitized Markdown rendering,
formatting, find/replace, standalone HTML5 export, PDF/PNG export, and
CommonMark/GFM coverage.

Status: **complete** (upgraded to pure-Rust `comrak`, `ammonia`, `pdf-writer`,
and `resvg` in M8).

### M3 — Workspace and reliability

Scope: preferences, quick open (`Ctrl+P`), workspace search, autosave,
per-window recovery drafts, and external-change detection.

Status: **complete**.

### M4 — Files, history, and workspace operations

Scope: file operations, flat file list, local history snapshots, pinned
locations, encoding reopen, and large-file handling.

Status: **complete** (upgraded with OS Recycle Bin / FreeDesktop Trash
deletion and orphan history pruning in M8).

### M5 — Advanced Markdown, images, and export

Scope: strict/lax Markdown, image asset management, opt-in remote image
handling, PNG export, optional external Pandoc export/import, export profiles,
front matter metadata options, and page setup.

Status: **complete** except for third-party image uploaders, which remain
explicitly **deferred** pending a dedicated credentials and network review.

### M6 — Platform and release

Scope: installers (Windows NSIS/MSI, Linux deb/rpm/AppImage), file
associations, single-instance handoff, CLI open, GitHub Releases publishing,
checksums, update checks, code signing, auto-update, and Windows 11 Snap
Layouts.

Status: **in progress**. Installers, per-machine migration, checksums,
two-part tags, single-instance CSPRNG handoff, CLI `--version`/`--help`/open,
and opt-in GitHub update checks are complete. **Code signing**,
**auto-update**, and **Windows 11 Snap Layouts** remain open.

### M7 — Performance, accessibility, and internationalization depth

Scope: CJK/IME input coverage, keyboard/focus accessibility, document-level RTL
support, large-document responsiveness, live-preview rich blocks, and Linux
Flatpak packaging.

Status: **complete** (with native `EntityInputHandler` CJK IME, Rope O(log N)
buffer performance, and per-revision text/parse/outline caches landed in M8).

### M8 — Pure-Rust + GPUI 0.3 Native Engine (MarkSI 0.73)

Scope: preserve MarkSI's original UI, layout, color tokens, menus, dialogs,
settings, shortcuts, and 3-locale strings 1:1 while replacing the legacy
WebView/Tauri/React runtime with a 3-crate pure-Rust + GPUI 0.3 engine
(`Direct3D 11` on Windows, `Wayland`/`X11` + `wgpu` on Linux), `<= 500`
lines/file modularity discipline, pure-Rust LaTeX 4.0.2/Mermaid/syntect/CSP HTML5/
native PDF 1.7 (with embedded TrueType/CJK font subsetting)/PNG engines, zero
third-party npm dependencies, pinned Rust 1.101.0 toolchain, core reliability
fixes (CJK IME, Chinese smart quotes, Unicode case-folding search, scroll
anchor preservation, OS Recycle Bin, process-wide duplicate-open guard,
multi-window settings merge, folder handoff, hardened remote image cache,
orphan history pruning, CJK table alignment), per-revision text/parse/outline
caches, and 6 defense-in-depth security controls (zero WebView DOM/IPC XSS,
UNC/SMB Net-NTLMv2 blocking, DNS-pinned SSRF fetcher, typed JSON custom themes,
CSPRNG + 8 KiB bounded single-instance IPC, machine-local `TrustedToolsConfig`).

Exit criteria:

- Every `.rs` file in `crates/` is `<= 500` lines.
- `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  and `cargo test --workspace` (including headless `#[gpui::test]` UI fidelity
  tests) pass on the pinned Rust 1.101.0 toolchain.
- Release binary builds cleanly and passes `--version` / `--help` smoke checks.
- `npm test`, `npm run flatpak:check`, `npm run notices:check`, and
  `npm run audit:public` all pass with zero third-party npm packages.
- Manual OS-level checks that cannot run headlessly are recorded honestly in
  `docs/verification.md` before tagging.

Status: **implementation complete** for v0.73; release approved for
publication with the remaining unperformed manual OS checks documented in
`docs/verification.md`.

### M9 — Post-0.73 native depth (next)

Planned candidates (not yet scheduled):

- Viewport culling/virtualization for Live Preview and Reading on multi-megabyte
  documents (per-revision parse/text/outline caches are already in M8).
- CFF/OpenType-CFF and variable-font embedding in native PDF 1.7 beyond the
  TrueType `glyf` subsetting landed in M8.
- Live filesystem watcher (`notify`) debounced refresh for active documents
  and workspace file lists.
- Live accessibility tree & screen-reader integration in GPUI.
- Signed release artifacts and Windows 11 Snap Layouts polish (closing M6).

## Delivery rules

Every change follows this order:

1. Reproduce the bug or define the feature acceptance check.
2. Keep every `.rs` file in `crates/` at or below 500 lines.
3. Add `marksi-core` / `marksi-render` tests for domain, security, and export
   paths, headless `#[gpui::test]` checks in `marksi-app/src/ui_tests.rs` for
   UI flows, and `node:test` checks in `scripts/__tests__/` for script changes.
4. Run the complete 10-gate verification suite (`docs/verification.md`).
5. Update `docs/features.md`, this roadmap if scope changes, and
   `docs/verification.md` when coverage or limitations change.
6. For a user-visible feature or bugfix release, run `npm run version:bump`
   exactly once (and `npm run notices:generate` if dependencies changed). Never
   skip a version step.
7. Push; the `.githooks` pre-push hook and GitHub Actions publication audit
   must pass.

Documentation-only changes do not require a version bump.

## Planning change policy

- A milestone status changes to `complete` only when all exit criteria are met.
- Partial work stays `wip`; it is not counted as done.
- Feature tables are updated in the same change as implementation.
- No schedule claim is made from raw feature counts.
