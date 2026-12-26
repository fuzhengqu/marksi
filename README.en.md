![MarkSI: a local-first Markdown desk](assets/readme/hero.en.svg)

[简体中文](README.md) | **English**

MarkSI is a free, open-source, pure-Rust native desktop Markdown studio built on
GPUI 0.3 (`Direct3D 11` on Windows, `Wayland`/`X11` + `wgpu` on Linux) with zero
WebView, React, or Node.js runtime dependencies. Source, live preview, and
reading view share one canonical Rope-backed plain-text buffer, and every
document stays on your machine.

[Download the latest release](https://github.com/fuzhengqu/marksi/releases/latest) ·
[Feature inventory](docs/features.md) · [Architecture](docs/architecture.md) ·
[Contributing](CONTRIBUTING.md)

## One document, three ways to read it

![Live preview rendering headings, a task list, and a code block](assets/readme/en/live-preview.webp)

*Live preview: headings, task lists, visual editable tables, math, and diagrams
render in place on the canonical buffer while preserving your scroll anchor.*

![Reading view in the dark theme showing a table, a Mermaid diagram, and a quote](assets/readme/en/reading.webp)

*Reading view: pure-Rust typographic reading surface with LaTeX math, Mermaid
diagrams, syntax highlighting, and callout alerts.*

![Source view showing Markdown and syntax colors](assets/readme/en/source.webp)

*Source view: canonical Markdown with syntax styling, multi-cursor editing,
optional line numbers, and native CJK IME composition.*

## Why it is different

- **Pure-Rust native performance**: 3-crate Rust workspace (`marksi-core`,
  `marksi-render`, `marksi-app`) with no embedded browser process or WebView
  memory overhead.
- **The file is yours**: every document is a standard `.md` file on disk—no
  accounts, no cloud lock-in, no telemetry, and no paid activation gates.
- **Defense-in-depth security**: zero WebView DOM/IPC XSS surface; zero-click
  Windows UNC/SMB Net-NTLMv2 credential leaks blocked before filesystem
  syscalls; opt-in remote image fetcher hardened with DNS IP pinning, manual
  redirect validation, a 10 MB stream cap, and magic-byte MIME / script-free
  SVG verification; typed JSON custom themes neutralizing CSS `@import`/`url()`
  escapes; machine-local `TrustedToolsConfig` isolation blocking shell
  interpreters.
- **Hardened single instance**: double-click a file or run `marksi note.md` to
  forward it to the open window over a loopback socket protected by a 256-bit
  OS CSPRNG token and an 8 KiB bounded reader.
- **Offline-first rendering & export**: pure-Rust LaTeX math, Mermaid diagrams,
  syntax highlighting, standalone CSP HTML5, native paginated PDF 1.7, and
  high-DPI PNG export, plus optional external Pandoc for DOCX, EPUB, ODT,
  LaTeX, and RTF.

## Features

- **Writing & editing**: unified `Source` / `Live Preview` / `Reading` views
  preserving the scroll anchor; multi-tabs (middle-click close, dirty
  indicator) and Split View; WYSIWYG visual editable GFM tables (inline cell
  editing, row/column add & remove, alignment toggles, CJK display-width
  alignment, full Undo/Redo); `/` Slash Commands and Floating Selection Bubble
  Toolbar; native CJK IME (`EntityInputHandler`) and fixed Chinese smart quotes;
  smart paste (URL-on-selection wrapping, TSV-to-table, sanitized HTML-to-MD);
  focus, typewriter, and read-only modes.
- **Resizable 5-mode sidebar**:
  - **Files**: New Note, New Folder, Rename, Duplicate, and safe OS Recycle Bin
    / Trash deletion, with tree and flat views.
  - **Outline**: scroll-synced active heading highlight and per-section word
    counts.
  - **Search**: Unicode-safe workspace full-text search that never panics on
    case-folding length shifts.
  - **Knowledge**: Obsidian-style `[[WikiLinks]]`, Linked and Unlinked Backlinks
    with 1-click linking, and hierarchical `#tag/subtag` tree.
  - **Gallery**: workspace image inventory with pixel dimensions, file size, and
    reference counts; `All / In Note / Orphan` filters; Lightbox zoom (50%–250%);
    atomic link-rewriting asset rename; batch Orphan Move-to-Recycle-Bin cleanup.
- **Extended Markdown**: CommonMark/GFM, task lists, footnotes, YAML front
  matter, `[TOC]`, GitHub alerts, pure-Rust LaTeX math (`latex-rust` with
  embedded STIX Two Math), pure-Rust Mermaid diagrams (`mermaid-rs-renderer`),
  and `syntect` syntax highlighting.
- **Export & import**: standalone CSP HTML5 (Document / Print / Minimal / Custom
  profiles), native paginated PDF 1.7 (`pdf-writer`, paper sizes, running
  headers/footers, bookmarks), high-DPI PNG (`resvg`), and optional external
  Pandoc export/import.
- **Themes & localization**: Warm Paper Light, Blue-Graphite Dark, Sepia, High
  Contrast, System appearance following, and safe typed JSON custom themes;
  Simplified Chinese (`简体中文`), Traditional Chinese (`繁體中文`), and
  English; 80%–160% UI zoom; local history snapshots and per-window recovery
  drafts.

The full inventory, including implementation status, is in
[docs/features.md](docs/features.md).

## Install

Download the latest build from
[GitHub Releases](https://github.com/fuzhengqu/marksi/releases/latest). Every
`v*` tag builds and publishes Windows and Linux packages.

**Windows**

- Prefer `MarkSI_<version>_x64-setup.exe`: one file with Simplified Chinese,
  Traditional Chinese, and English installer UI chosen from the system language.
- `MarkSI_<version>_x64.msi` targets enterprise deployment and installs the same
  three-language application.
- Installs per-machine to `Program Files\MarkSI` and requires administrator
  rights; older per-user installs migrate automatically on upgrade.

**Linux**

- `.deb` (Debian/Ubuntu), `.rpm` (Fedora/RHEL), and `.AppImage`.
- Flatpak is built in CI from the metadata in [`flatpak/`](flatpak/).

The installers are unsigned, so Windows may warn through SmartScreen. Every
release ships `SHA256SUMS.txt` and third-party notices for verification.

Requires Windows 10/11 (Direct3D 11) or Linux (Wayland / X11 + Vulkan / wgpu).
WebView2 and WebKitGTK are no longer required.

## Build from source

Requires Rust stable (no `npm install` needed).

- **Windows**: Visual Studio Build Tools with the "Desktop development with
  C++" workload and the Windows SDK (including `fxc.exe` for Direct3D shaders).
- **Linux**: GPUI desktop development libraries (`build-essential`,
  `libssl-dev`, `pkg-config`, `libxcb1-dev`, `libxkbcommon-dev`,
  `libxkbcommon-x11-dev`, `libwayland-dev`, `libvulkan-dev`,
  `libfontconfig1-dev`).
- **Governance scripts (optional)**: zero-dependency Node.js 22.12+ scripts
  power `npm test`, `npm run audit:public`, `npm run notices:check`, and
  `npm run flatpak:check`.

```bash
cargo run -p marksi
```

Tests and release build:

```bash
cargo test --workspace
cargo build --release --locked
```

After installing, open a file or folder from the command line:

```bash
marksi path/to/note.md
marksi --version
```

## Security

Report vulnerabilities privately through
[GitHub Security Advisories](https://github.com/fuzhengqu/marksi/security/advisories/new).
See [SECURITY.md](SECURITY.md) for MarkSI's threat model and security controls.

## Contributing

Issues and pull requests are welcome. Open an issue first for larger changes,
and read [CONTRIBUTING.md](CONTRIBUTING.md) and [AGENTS.md](AGENTS.md) before
submitting.

## License

MIT. See [LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
