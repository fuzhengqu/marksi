# MarkSI engineering rules

These rules are mandatory for every change in this repository.

## Architecture boundaries

MarkSI 0.73 is a pure-Rust + GPUI 0.3 native desktop Markdown studio with zero
WebView, React, or Node.js runtime dependencies:

- `crates/marksi-core`: pure domain logic—Rope document buffer, encoding/EOL
  I/O, security boundaries (`is_unc_or_device_path`, `validate_local_asset_path`,
  `fetch_remote_image_hardened`, `TrustedToolsConfig`, CSPRNG single-instance
  handoff, typed JSON custom themes), workspace/search, knowledge graph, image
  gallery, visual GFM table model, recycle bin, local history, and smart typing.
  Must remain free of GPUI/UI dependencies.
- `crates/marksi-render`: pure-Rust rendering & export (`latex-rust`,
  `mermaid-rs-renderer`, `syntect`, `ammonia`, `pdf-writer`, `resvg`, and the
  optional external Pandoc/custom-export process wrapper).
- `crates/marksi-app`: GPUI 0.3 native UI (`Direct3D 11` on Windows,
  `Wayland`/`X11` + `wgpu` on Linux)—window shell, multi-tabs, split view,
  3-mode editor, visual table editor, overlays, 5-mode sidebar, dialogs,
  keybindings, and headless `#[gpui::test]` integration suite.
- `scripts/`: zero-dependency Node.js 22 governance scripts (`package.json`
  must retain zero `dependencies` and zero `devDependencies`).

## Modularity rule

Every `.rs` file under `crates/` MUST stay `<= 500` lines. Split new logic into
cohesive submodules rather than growing large monolithic files. Do not modify
`vendor/` unless explicitly fixing a vendored upstream defect.

## Verification gate

Do not mark a feature complete and do not begin the next feature until all of
the following pass with zero warnings:

```bash
# 1. Verify every .rs file under crates/ is <= 500 lines
# 2. Formatting, lint, and full Rust workspace test suite (including #[gpui::test])
cargo fmt -p marksi-core -p marksi-render -p marksi -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# 3. Zero-dependency Node 22 governance & packaging checks
npm test
npm run flatpak:check
npm run notices:check
npm run audit:public
```

For release builds, also verify:

```bash
cargo build --release --locked
./target/release/marksi --version
./target/release/marksi --help
```

## Security & publication invariants

- Never bypass `is_unc_or_device_path` or `validate_local_asset_path` before
  touching local assets.
- Never load remote URLs without explicit user opt-in and
  `fetch_remote_image_hardened` (DNS pinning, private-IP rejection, manual
  redirect checks, 10 MB stream cap, magic-byte MIME & safe SVG verification).
- Never spawn external tools through a shell (`cmd`, `powershell`, `sh`, etc.)
  and never read external tool paths from untrusted workspace files.
- Never introduce copyleft crates (`GPL`, `AGPL`, `LGPL`, `SSPL`, Commons
  Clause) into the workspace dependency graph.
- Never commit secrets, local machine paths, or forbidden comparative/copying
  terminology anywhere in tracked files or commit messages.

## Required practice

- Add unit or integration tests in `marksi-core` / `marksi-render` for every
  new domain, security, parser, or export behavior.
- Add headless `#[gpui::test]` coverage in `crates/marksi-app/src/ui_tests.rs`
  for user-visible UI flows touched by the change.
- Add `node:test` coverage in `scripts/__tests__/` for governance script edits.
- Reproduce each fixed bug with an automated regression test first when
  possible.
- Run the entire gate, not only a single focused test.
- Keep the canonical Markdown buffer as the single source of truth; never
  round-trip editing through rendered HTML.
- Record native-dialog, live-GPU, OS-IME, and installer limitations honestly in
  [docs/verification.md](docs/verification.md); never claim manual checks are
  automated.

No finite suite can prove mathematical zero-defect status. The delivery
standard is zero known reproducible failures in the automated gate, plus the
documented manual release checks before publishing a release.

See [docs/verification.md](docs/verification.md) for the full coverage matrix
and limitations.
