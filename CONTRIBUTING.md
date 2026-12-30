# Contributing to MarkSI

Thanks for helping improve MarkSI. This document is for developers; user-facing
documentation lives in [README.md](README.md) and [README.en.md](README.en.md).

## Setup

Prerequisites:

- Rust 1.101.0 with `rustfmt` and `clippy` (pinned by `rust-toolchain.toml`; run
  `rustup show` once to install it)
- Windows: Visual Studio Build Tools with the "Desktop development with C++"
  workload and the Windows SDK (including `fxc.exe` for GPUI Direct3D 11 shaders)
- Linux: GPUI desktop development libraries (`build-essential`, `libssl-dev`,
  `pkg-config`, `libxcb1-dev`, `libxkbcommon-dev`, `libxkbcommon-x11-dev`,
  `libwayland-dev`, `libvulkan-dev`, `libfontconfig1-dev`)
- Node.js 22.12+ (for zero-dependency repository governance scripts; no
  `npm install` is needed)

Run the native desktop studio directly from Cargo:

```bash
cargo run -p marksi
```

Build a release binary:

```bash
cargo build --release --locked
```

## Verification gate

Every change must pass the complete gate before it is considered complete:

1. **Modularity check**: every `.rs` file under `crates/` must stay `<= 500`
   lines (split cohesive submodules instead of growing monoliths; `vendor/` is
   exempt).
2. **Rust formatting, lint, and tests**:

```bash
cargo fmt -p marksi-core -p marksi-render -p marksi -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

3. **Governance, packaging, notices, and publication audit** (pure Node 22):

```bash
npm test
npm run flatpak:check
npm run notices:check
npm run audit:public
```

4. **Release binary smoke check** (for release candidates):

```bash
cargo build --release --locked
./target/release/marksi --version
./target/release/marksi --help
```

## Testing expectations

- Domain, Rope buffer, encoding, workspace, knowledge graph, gallery, table
  model, smart typing, and security boundary changes need unit or integration
  tests in `crates/marksi-core` (including `tests/security_and_bugs.rs`).
- LaTeX math, Mermaid, syntax highlighting, HTML/PDF/PNG export, and Pandoc
  wrapper changes need tests in `crates/marksi-render` (including
  `tests/render_suite.rs`).
- User-visible studio flows (views, tabs, split view, visual table editing,
  slash commands, CJK IME `EntityInputHandler`, backlinks, gallery, command
  palette, themes) need headless `#[gpui::test]` coverage in
  `crates/marksi-app/src/ui_tests.rs`.
- Every fixed bug should include a regression test that would have caught it.
- Native OS file pickers (`rfd`), live GPU rendering, OS IME candidate windows,
  and installer upgrade paths are documented manual release checks in
  [docs/verification.md](docs/verification.md).

## Publication audit

Run `npm run audit:public` before pushing. The pure-Node audit scans the
working tree, all local commits, commit messages, credentials, tokens,
private-key markers, local user/workspace paths, forbidden branding/copying
wording, sensitive file names, version synchronization across manifests, and
copyleft dependencies across `vendor/*/Cargo.toml` and
`THIRD_PARTY_NOTICES.md`. It also verifies the bilingual README files and MIT
license.

Enable the repository hook once per clone:

```bash
git config core.hooksPath .githooks
```

GitHub Actions also runs the audit on every push and pull request.

## Versioning

Product versions start at `0.01` and increase by exactly one step for each
user-visible feature or bugfix release. Cargo and package manifests require
three-part semver, so `0.73.0` displays as `0.73` with `versionCode: 73`. Run:

```bash
npm run version:bump
```

This updates `package.json`, `package-lock.json`, root `Cargo.toml`, root
`Cargo.lock` (`marksi`, `marksi-core`, `marksi-render`), and
`flatpak/com.marksi.app.metainfo.xml` in one step. Do not skip a version step.
Documentation-only changes do not require a version bump. After changing Rust
dependencies, regenerate `THIRD_PARTY_NOTICES.md` with
`npm run notices:generate`.

## Project layout

```text
crates/
  marksi-core/       Pure-Rust document Rope, encoding, security, workspace,
                     knowledge graph, gallery, visual table model, smart typing
  marksi-render/     Pure-Rust LaTeX math, Mermaid, syntect, CSP HTML5,
                     native PDF 1.7, high-DPI PNG, and optional Pandoc wrapper
  marksi-app/        GPUI 0.3 native desktop UI shell, editor surfaces,
                     5-mode sidebar, dialogs, actions, and #[gpui::test] suite
vendor/              Patched/vendored GPUI workspace crates
scripts/             Zero-dependency Node 22 governance, notices, packaging,
                     and unit test scripts (scripts/__tests__/)
flatpak/             Linux Flatpak manifest, desktop entry, and AppStream info
packaging/           Windows NSIS/WiX branding art and installer hooks
assets/              Application icons and README media
docs/                Architecture, feature inventory, UI spec, roadmap,
                     verification gate, and release notes
```

## Pull requests

- Keep changes focused and explain user-visible behavior.
- Keep every `.rs` file in `crates/` at or below 500 lines.
- Update tests and documentation alongside implementation changes.
- Keep the canonical Markdown buffer as the single source of truth; never
  round-trip editing through rendered HTML.
- Do not commit credentials, local paths, generated `target/` output, or
  unnecessary dependencies.
- Report security issues privately through GitHub Security Advisories.
