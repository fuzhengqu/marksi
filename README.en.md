![MarkSI: a local-first Markdown desk](assets/readme/hero.en.svg)

[简体中文](README.md) | **English**

MarkSI is a free, open-source native desktop Markdown editor built with pure
Rust and GPUI 0.3 (`Direct3D 11` on Windows, `Wayland`/`X11` + `wgpu` on Linux),
with zero WebView, React, or Node.js runtime dependencies. Source, live preview,
and reading view share one canonical plain-text file, and every document stays
on your machine.

[Download the latest release](https://github.com/fuzhengqu/marksi/releases/latest) ·
[Feature inventory](docs/features.md) · [Architecture](docs/architecture.md) ·
[Contributing](CONTRIBUTING.md)

## One document, three ways to read it

![Live preview rendering headings, a task list, and a code block](assets/readme/en/live-preview.webp)

*Live preview: headings, task lists, and code blocks render in place while you
keep editing.*

![Reading view in the dark theme showing a table, a Mermaid diagram, and a quote](assets/readme/en/reading.webp)

*Reading view in the dark theme: tables, Mermaid diagrams, and quotes, with the
toolbar out of the way.*

![Source view showing Markdown and syntax colors](assets/readme/en/source.webp)

*Source view: the Markdown you wrote, with syntax kept in color.*

## Why it is different

- **Pure-Rust native engine**: a 3-crate workspace (`marksi-core`,
  `marksi-render`, `marksi-app`) rendered with GPUI 0.3 and zero browser-process
  overhead, while preserving MarkSI's quiet, content-first UI and workflow 1:1.
- **The file is yours**: a document is a `.md` file on disk, not a row in a
  cloud project.
- **No telemetry**: every feature works without an account, and usage data is
  not collected.
- **Defense-in-depth by default**: zero WebView DOM/IPC XSS surface; Windows
  UNC/SMB credential leaks blocked before filesystem syscalls; raw HTML stays
  inert by default and uses strict `ammonia` sanitization + CSP when opted in
  for export; remote images stay off by default and use DNS IP pinning, manual
  redirect checks, a 10 MB stream cap, and magic-byte MIME / script-free SVG
  validation when enabled; custom themes use typed JSON palettes neutralizing
  CSS `@import`/`url()` escapes; external tools live in machine-local
  configuration with shell interpreters blocked.
- **One instance**: double-click a file or folder, or run `marksi note.md`; the
  open window receives it over a loopback channel protected by a 256-bit OS
  CSPRNG token and an 8 KiB bounded reader instead of opening a duplicate
  instance (folders open as workspaces).
- **Export is optional**: standalone HTML, PNG, native paginated PDF 1.7, or
  DOCX, EPUB, ODT, LaTeX, and RTF through a local Pandoc.

## Features

- **Writing**: source, live preview, and reading views; focus, typewriter, and
  read-only modes; auto-pairing, smart punctuation (with CJK-aware smart
  quotes), emoji completion, find and replace, multi-cursor editing, and native
  CJK IME composition via GPUI `EntityInputHandler`.
- **Markdown**: CommonMark/GFM, tables, task lists, footnotes, front matter,
  `[TOC]`, alerts, pure-Rust LaTeX math (`latex-rust`), pure-Rust Mermaid
  diagrams (`mermaid-rs-renderer`), and syntax highlighting (`syntect`).
- **Workspace**: file tree and flat list, outline, quick open, Unicode-safe
  full-text search; pinned files and folders; rename, duplicate, move, and OS
  Recycle Bin / Trash delete; encoding and line endings preserved; recoverable
  local history snapshots and per-window recovery drafts.
- **Images**: insert, drag, paste; document-relative paths; lightbox; width and
  height controls with contain/cover fit; inert remote placeholders with opt-in
  hardened remote cache.
- **Export**: standalone HTML profiles (strict CSP + hydrated SVGs), PNG
  (`resvg`), native paginated PDF 1.7 (`pdf-writer`, embedding a subsetted
  TrueType/CJK font for non-ASCII documents), optional Pandoc export/import;
  copy as Markdown, HTML, or plain text.
- **Interface**: preserves the original 38px title bar, hamburger overlay menu
  (File / Edit / Format / View / Help), 3-tab sidebar (Files / Outline /
  Search), and 30px status bar; Simplified Chinese, Traditional Chinese, and
  English; light, dark, sepia, high-contrast, and system themes; typed JSON
  custom themes (with safe legacy `.css` hex-token import), keyboard shortcut
  customization, multiple windows, 80%–160% UI zoom, and GitHub update checks.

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
- Installs to `Program Files\MarkSI` and requires administrator rights. Installs
  are per-machine since 0.70; older per-user installs migrate on upgrade.

**Linux**

- `.deb` (Debian/Ubuntu), `.rpm` (Fedora/RHEL), and `.AppImage`.
- Flatpak is built in CI from the metadata in [`flatpak/`](flatpak/).

The installers are unsigned, so Windows may warn through SmartScreen. Every
release ships `SHA256SUMS.txt` and third-party notices for verification.

Requires Windows 10/11 (Direct3D 11) or Linux (Wayland / X11 + Vulkan / wgpu).
WebView2 and WebKitGTK are no longer required.

## Build from source

Requires Rust 1.101.0 (pinned by the repository's `rust-toolchain.toml`; no
`npm install` needed). On Windows, install the "Desktop
development with C++" workload in Visual Studio Build Tools and the Windows SDK
(including `fxc.exe` for Direct3D shaders); on Linux, install GPUI desktop
development libraries (`build-essential`, `libssl-dev`, `pkg-config`,
`libxcb1-dev`, `libxkbcommon-dev`, `libxkbcommon-x11-dev`, `libwayland-dev`,
`libvulkan-dev`, `libfontconfig1-dev`). Repository governance scripts use
zero-dependency Node.js 22.12+.

```bash
cargo run -p marksi
```

Tests and release build:

```bash
cargo test --workspace
cargo build --release --locked
```

After installing, open a file or folder in the running window from the command
line:

```bash
marksi path/to/note.md
marksi path/to/workspace
marksi --version
```

## Security

Report vulnerabilities privately through
[GitHub Security Advisories](https://github.com/fuzhengqu/marksi/security/advisories/new).
See [SECURITY.md](SECURITY.md).

## Contributing

Issues and pull requests are welcome. Open an issue first for larger changes,
and read [CONTRIBUTING.md](CONTRIBUTING.md) before submitting.

## License

MIT. See [LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
