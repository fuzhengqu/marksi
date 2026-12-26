# MarkSI roadmap and milestone control

This document is the planning source of truth for milestone scope, order, and
exit criteria. [`docs/features.md`](features.md) remains the detailed feature
inventory. Public security, licensing, and version policies are enforced by
`scripts/publication-audit.mjs`.

## Current snapshot

- Product version: **0.73**
- Technical version: **0.73.0** (`versionCode: 73`)
- Milestones **M0, M1, M2, M3, M4, M5, M7, and M8** are complete (with third-party
  image uploaders explicitly deferred from M5 pending a separate credential and
  network review).
- **M8 (MarkSI 0.73)** completed the architectural transition to a **pure-Rust +
  GPUI 0.3 native desktop studio** across a 3-crate workspace
  (`crates/marksi-core`, `crates/marksi-render`, `crates/marksi-app`),
  eliminating WebView2/WebKitGTK, React, and Node.js runtime dependencies,
  introducing WYSIWYG visual editable GFM tables, `/` Slash Commands & Floating
  Selection Bubble Toolbar, multi-tabs & Split View, native CJK IME
  (`EntityInputHandler`) & fixed Chinese smart quotes, the 5-mode sidebar
  (`Files` with OS Recycle Bin, scroll-synced `Outline`, Unicode-safe `Search`,
  Obsidian-style `Knowledge` with `[[WikiLinks]]`/Backlinks/`#tag/subtag`, and
  `Gallery` with Lightbox/link-rewriting rename/batch Orphan cleanup),
  pure-Rust LaTeX/Mermaid/syntect/CSP HTML5/native PDF 1.7/high-DPI PNG export,
  and comprehensive defense-in-depth security hardening.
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

Scope: window shell, editor, file open/save, encoding/BOM/EOL preservation,
atomic writes, themes, sidebar, outline, search, recent files, and close
protection.

Status: **complete** (superseded and upgraded natively in M8).

### M2 — Editing, preview, and export

Scope: Source / Live Preview / Reading modes, sanitized Markdown rendering,
formatting, find/replace, standalone HTML5 export, PDF/PNG export, and
CommonMark/GFM coverage.

Status: **complete** (upgraded to pure-Rust `comrak`, `ammonia`, `pdf-writer`,
and `resvg` in M8).

### M3 — Workspace and reliability

Scope: preferences, quick open, workspace search, autosave, per-window recovery
drafts, and external-change detection.

Status: **complete**.

### M4 — Files, history, and workspace operations

Scope: file operations, flat file list, local history snapshots, pinned
locations, encoding reopen, and large-file handling.

Status: **complete** (upgraded with safe OS Recycle Bin deletion and orphan
history pruning in M8).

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
support, large-document responsiveness, and Linux Flatpak packaging.

Status: **complete** (with native `EntityInputHandler` CJK IME and Rope O(log N)
buffer performance landed in M8).

### M8 — Pure-Rust + GPUI 0.3 Native Studio (MarkSI 0.73)

Scope: complete replacement of the legacy WebView/Tauri/React stack with a
3-crate pure-Rust + GPUI 0.3 desktop studio (`Direct3D 11` on Windows,
`Wayland`/`X11` + `wgpu` on Linux), `<= 500` lines/file modularity discipline,
WYSIWYG visual GFM tables, Slash Commands & Floating Bubble Toolbar, multi-tabs
& Split View, 5-mode sidebar (Files + Recycle Bin, Outline, Unicode Search,
Knowledge Graph, Image Gallery), pure-Rust LaTeX/Mermaid/PDF 1.7/PNG engines,
zero third-party npm dependencies, and full defense-in-depth security hardening
(UNC/SMB Net-NTLMv2 blocking, DNS-pinned SSRF fetcher, typed JSON custom
themes, CSPRNG + 8 KiB bounded single-instance IPC, machine-local
`TrustedToolsConfig`).

Exit criteria:

- Every `.rs` file in `crates/` is `<= 500` lines.
- `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  and `cargo test --workspace` (including all 10 `#[gpui::test]` UI tests) pass.
- Release binary builds cleanly and passes `--version` / `--help` smoke checks.
- `npm test`, `npm run flatpak:check`, `npm run notices:check`, and
  `npm run audit:public` all pass with zero third-party npm packages.

Status: **complete** (released in **v0.73**).

### M9 — Post-0.73 native depth (next)

Planned candidates (not yet scheduled):

- Embedded TrueType/CJK font subsetting in `marksi-render::export_pdf` so
  native PDF 1.7 embeds full CJK & Unicode glyphs directly.
- Live filesystem watcher (`notify`) debounced refresh for active documents,
  knowledge index, and gallery.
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
