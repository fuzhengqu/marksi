![MarkSI: a local-first Markdown desk](assets/readme/hero.en.svg)

[简体中文](README.md) | **English**

MarkSI is a free, open-source Markdown editor built with Rust and Tauri. Source,
live preview, and reading view share one plain-text file, and every document
stays on your machine.

[Download the latest release](https://github.com/fuzhengqu/marksi/releases/latest) ·
[Feature inventory](docs/features.md) · [Contributing](CONTRIBUTING.md)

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

- **The file is yours**: a document is a `.md` file on disk, not a row in a cloud
  project.
- **No telemetry**: every feature works without an account, and usage data is
  not collected.
- **Raw HTML is inert by default**: HTML shows as text; strict sanitizing keeps
  only safe structural tags when you enable it.
- **One instance**: double-click a file or run `marksi note.md`; the open window
  takes it instead of opening a copy.
- **Export is optional**: standalone HTML, PNG, print/PDF, or DOCX and EPUB
  through a local Pandoc.

## Features

- **Writing**: source, live preview, and reading views; focus, typewriter, and
  read-only modes; auto-pairing, smart punctuation, emoji completion, find and
  replace; IME composition.
- **Markdown**: CommonMark/GFM, tables, task lists, footnotes, front matter,
  alerts, KaTeX math, Mermaid diagrams, and syntax highlighting.
- **Workspace**: folders, outline, quick open, full-text search; rename,
  duplicate, move, delete; encoding and line endings preserved; recoverable
  history snapshots.
- **Images**: insert, drag, paste; document-relative paths; lightbox; width and
  height controls with contain/cover fit.
- **Export**: standalone HTML profiles, PNG, system print/PDF, optional Pandoc;
  copy as Markdown, HTML, or plain text.
- **Interface**: Simplified Chinese, Traditional Chinese, and English; light,
  dark, sepia, and high-contrast themes; local CSS themes, shortcuts, multiple
  windows, UI zoom, and GitHub update checks.

The full inventory, including implementation status, is in
[docs/features.md](docs/features.md).

## Install

Download the latest build from
[GitHub Releases](https://github.com/fuzhengqu/marksi/releases/latest). Every
`v*` tag builds and publishes Windows and Linux packages.

**Windows**

- Prefer `MarkSI_<version>_x64-setup.exe`: one file with Simplified Chinese,
  Traditional Chinese, and English installer UI, chosen from the system language.
- `MarkSI_<version>_x64.msi` targets enterprise deployment and installs the same
  application.
- Installs to `Program Files\MarkSI` and requires administrator rights. Installs
  are per-machine since 0.70; older per-user installs migrate on the first
  0.70+ install.

**Linux**

- `.deb` (Debian/Ubuntu), `.rpm` (Fedora/RHEL), and `.AppImage`.
- Flatpak is built in CI from the metadata in [`flatpak/`](flatpak/).

The installers are unsigned, so Windows may warn through SmartScreen. Every
release ships `SHA256SUMS.txt` and third-party notices for verification.

Requires Windows 11 (WebView2) or Linux (WebKitGTK 4.1).

## Build from source

Node.js 22.12+, npm, and Rust stable. On Windows, install the "Desktop
development with C++" workload in Visual Studio 2022 Build Tools and the Windows
SDK; on Linux, install Tauri's usual dependencies.

```bash
npm install
npm run tauri:dev
```

Release build:

```bash
npm run tauri:build
```

After installing, open a file from the command line:

```bash
marksi path/to/note.md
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
