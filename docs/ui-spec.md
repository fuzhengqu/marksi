# MarkSI UI specification (0.73 GPUI Native Studio)

## Layout

```text
┌─────────────────────────────────────────────────────────────────────────┐
│ [MarkSI] File Edit Paragraph Format View Themes Help                    │
│          ws › note.md  [Source|Live Preview|Reading]  Split ⌘P ◐ Exp ⚙ │ 40px
├─────────────────────────────────────────────────────────────────────────┤
│ [● README.md ×] [Design.md ×] [+]                                       │ 34px
├────────────────────┬────────────────────────────────────────────────────┤
│ Files Outl Srch    │              (Floating Selection Bubble)           │
│ Links Gallery      │                                                    │
│ ────────────────── │              # Heading                             │
│  workspace /       │              paragraph text                        │
│  outline /         │              [Visual Editable GFM Table]           │
│  search /          │              (max 860px centered; optional Split)  │
│  backlinks & tags /│                                                    │
│  image gallery     │              (/ Slash · [[ Wiki · # Tag · : Emoji) │
│  270px  [−] [+]    │                                                    │
├────────────────────┴────────────────────────────────────────────────────┤
│ ◧ UTF-8 LF Saved   [Toast]       1,234 words · 5,678 chars · ~4m Ln,Col │ 28px
└─────────────────────────────────────────────────────────────────────────┘
```

- **Title bar (40px)**: left brand pill (`MarkSI`, toggles sidebar) + 1-click
  7-category menu bar (`File`, `Edit`, `Paragraph`, `Format`, `View`, `Themes`,
  `Help`); center workspace breadcrumb + 3-mode segmented pill (`Source` /
  `Live Preview` / `Reading`); right quick actions (`Split`, `⌘P` Command
  Palette, theme cycle, `Export`, `⚙` Preferences).
- **Tab bar (34px)**: open document tabs with active highlight, secondary split
  indicator, pin dot, unsaved accent dot, middle-click close, `×` close button,
  and `+` new tab button.
- **Resizable 5-mode sidebar (default 270px, range 180–520px)**: top segmented
  icon rail switching `Files`, `Outline`, `Search`, `Links` (Knowledge Graph),
  and `Gallery`, plus a bottom width stepper (`−` / `+` in 24px increments).
- **Editor canvas**: centered reading/writing column (default `860px`, range
  `680–1100px`), optional side-by-side Split View (`Ctrl+\`), inline WYSIWYG
  editable GFM table cards, floating selection bubble toolbar, and anchored
  completion popups.
- **Status bar (28px)**: left sidebar toggle, clickable encoding switcher
  (`UTF-8` / `GB18030` / `UTF-16LE`), clickable EOL toggle (`LF` / `CRLF`),
  Saved/Unsaved indicator, transient status toast; right writing-mode badges
  (`Focus`, `Typewriter`, `Read-Only`), selection/document word & character
  counts with estimated reading minutes, `Ln X, Col Y`, and clickable zoom %
  reset.
- **Modals**: centered elevated cards over a dimmed scrim with Escape
  dismissal (`Command Palette / Quick Open`, `Export`, `Preferences`, `Local
  History`, `Image Lightbox`, `About`).

## Visual language and theme tokens

MarkSI 0.73 ships five built-in theme modes (`System`, `Warm Paper Light`,
`Blue-Graphite Dark`, `Sepia Paper`, `High Contrast`) defined in
`crates/marksi-app/src/theme.rs`, plus typed JSON custom theme palettes.

| Token | Warm Paper Light | Blue-Graphite Dark | Sepia Paper | High Contrast |
|---|---|---|---|---|
| `bg` | `#FAF8F5` | `#14161A` | `#F5EEDC` | `#0A0A0A` |
| `bg_elevated` | `#FFFFFF` | `#1C2027` | `#FBF6E8` | `#141414` |
| `sidebar_bg` | `#F3EFEA` | `#101216` | `#EDE3CC` | `#000000` |
| `titlebar_bg` | `#F6F3EE` | `#111318` | `#F0E7D2` | `#050505` |
| `fg` | `#1C1B18` | `#E6E8EC` | `#2F261D` | `#FFFFFF` |
| `fg_muted` | `#6E6A63` | `#949CA8` | `#705D49` | `#C8C8C8` |
| `border` | `#E2DCD2` | `#262C37` | `#D8C9AA` | `#6A6A6A` |
| `accent` | `#C25E00` | `#E08A3C` | `#9A5B13` | `#FFD452` |
| `accent_soft` | `#F7E8D8` | `#2C241B` | `#EBD9BA` | `#332B10` |
| `selection` | `#F2D9BF` | `#3B2E1E` | `#E4CCA4` | `#4D4016` |
| `danger` | `#B83B32` | `#F0746A` | `#A8382F` | `#FF7A70` |
| `code_bg` | `#F1ECE4` | `#1A1E26` | `#EBE1C9` | `#161616` |

- **System mode**: follows GPUI `WindowAppearance` (`Dark` / `VibrantDark` →
  Blue-Graphite Dark; otherwise Warm Paper Light).
- **Custom themes**: typed JSON palettes (`CustomThemePalette`) loaded from the
  user app-data `themes/` folder (up to 48 files, 256 KB max, strict hex
  validation); legacy `.css` files only import literal `--token: #RRGGBB`
  declarations.
- **Typography**: native system UI & CJK sans-serif (`Segoe UI`, Microsoft
  YaHei / JhengHei, Noto Sans CJK, PingFang, DejaVu Sans), default `16px`
  editor text (range `14–22px`), monospace code (`Cascadia Code`, `JetBrains
  Mono`, Consolas), embedded STIX Two Math OpenType font for LaTeX formulas.
- **Interface localization**: `简体中文` (`zh-Hans`), `繁體中文` (`zh-Hant`),
  and `English` (`en`). First run follows the system locale and switches
  immediately without restarting.
- **Interface zoom**: `80%–160%` in `10%` steps (`Ctrl+=`, `Ctrl+-`, `Ctrl+0`,
  or click the status bar zoom % to reset to `100%`).

## Keyboard shortcuts

Shortcuts are defined in `crates/marksi-app/src/actions.rs` (`Ctrl` on
Windows/Linux, `Cmd` on macOS):

| Scope | Shortcut | Action |
|---|---|---|
| Studio | `Ctrl+N` / `Ctrl+W` | New tab / Close tab |
| Studio | `Ctrl+Tab` / `Ctrl+Shift+Tab` | Next tab / Previous tab |
| Studio | `Ctrl+O` / `Ctrl+Shift+O` | Open file / Open folder |
| Studio | `Ctrl+S` / `Ctrl+Shift+S` | Save / Save As |
| Studio | `Ctrl+/` / `Ctrl+Shift+M` | Cycle view mode / Reading mode |
| Studio | `Ctrl+\` | Toggle Split View |
| Studio | `Ctrl+Shift+B` | Toggle sidebar |
| Studio | `F8` / `F9` / `Ctrl+Alt+R` | Focus / Typewriter / Read-only mode |
| Studio | `Ctrl+Shift+P` / `Ctrl+P` | Command Palette / Quick Open |
| Studio | `Ctrl+F` / `Ctrl+H` / `Ctrl+Shift+F` | Find / Replace / Workspace Search |
| Studio | `Ctrl+Shift+G` / `Ctrl+Shift+K` | Open Gallery / Open Knowledge panel |
| Studio | `Ctrl+,` / `Ctrl+Shift+E` | Preferences / Export dialog |
| Studio | `Ctrl+=` / `Ctrl+-` / `Ctrl+0` | Zoom in / Zoom out / Reset 100% |
| Studio | `Escape` | Dismiss active menu, modal, prompt, or cell edit |
| Editor | `Ctrl+B` / `Ctrl+I` / `Ctrl+E` / `Ctrl+K` | Bold / Italic / Inline Code / Link |
| Editor | `Ctrl+1` / `Ctrl+2` / `Ctrl+3` | Heading 1 / Heading 2 / Heading 3 |
| Editor | `Ctrl+Z` / `Ctrl+Y` (`Ctrl+Shift+Z`) | Undo / Redo |
| Editor | `Ctrl+C` / `Ctrl+X` / `Ctrl+V` / `Ctrl+A` | Copy / Cut / Smart Paste / Select All |

## Interaction rules

### Unified 3-mode views

- New and opened documents start in `Live Preview`.
- Switching among `Source`, `Live Preview`, and `Reading` via the title-bar
  pill or `Ctrl+/` preserves `scroll_anchor_line` and never rewrites the
  canonical Rope buffer.
- `Live Preview` renders headings, quotes, callouts, lists, task checkboxes,
  code cards, math, Mermaid diagrams, and WYSIWYG editable tables inline while
  keeping the active line directly editable.
- `Reading` presents a clean, read-only typographic surface with pure-Rust
  rendered math, Mermaid diagrams, syntax-highlighted code, and callouts.

### WYSIWYG visual editable GFM tables

- Top-level GFM tables render as interactive bordered grids with a compact
  header bar displaying table dimensions (`rows×cols`) and `+Row`, `−Row`,
  `+Col`, `−Col` controls.
- Clicking any header or body cell activates inline editing (`accent_soft`
  highlight); Escape cancels cell editing.
- Each column header includes an alignment toggle cycling `≡` (none) → `⇤`
  (left) → `⇔` (center) → `⇥` (right).
- Every edit writes CJK display-width-aligned GFM pipe Markdown back into the
  canonical buffer as a single undoable transaction (`Ctrl+Z` / `Ctrl+Y`).

### Overlays: Slash commands, completions, and selection bubble

- **Floating Selection Bubble Toolbar**: selecting text in an editable view
  shows a compact floating bar with 1-click `B`, `I`, `S`, `</>`, `==`, `$$`,
  `🔗`, and `[[]]` buttons (suppressed in read-only mode and inside literal
  code contexts).
- **Completion popup**: typing `/` at line start opens the 17-item bilingual
  Slash Command menu; typing `[[` autocompletes workspace notes; typing `#`
  autocompletes workspace tags; typing `:` followed by 2+ characters offers
  emoji shortcodes. All popups stay suppressed inside code fences, inline code,
  YAML front matter, and active IME composition.

### 5-mode sidebar

- **Files**: workspace header with `+📄` New Note, `+📁` New Folder, `⊢`/`≡`
  Tree/Flat toggle, and `📂` Open Folder; inline prompt bar for creating and
  renaming; per-file `✎` Rename, `⧉` Duplicate, and `🗑` Move to OS Recycle Bin
  actions.
- **Outline**: indented heading tree highlighting the heading matching the
  current `scroll_anchor_line`, with right-aligned section word counts (`Nw`)
  and 1-click line jump.
- **Search**: live Unicode-safe workspace full-text search with file path,
  line/column, and highlighted line preview; clicking a match opens the file
  and jumps to the line.
- **Knowledge (`Links`)**: three stacked sections—**Linked Mentions** (clickable
  backlinks jumping directly to source line), **Unlinked Mentions** (with
  1-click `Link` button converting plain text into `[[Note]]`), and
  **Hierarchical `#tag/subtag` Tree** with per-tag note counts.
- **Gallery**: shows total asset count, refresh (`↻`), batch Orphan cleanup
  (`🗑 N` moving unreferenced images to OS Recycle Bin), `All` / `In Note` /
  `Orphans (N)` filter pills, and image cards displaying thumbnail, filename,
  reference count or `Orphan` badge, pixel dimensions (`W×H`), size in KB,
  1-click `Insert` Markdown, and `✎` link-rewriting Rename. Clicking a
  thumbnail opens the **Image Lightbox** (`50%–250%` zoom, `1:1` reset,
  `Copy Markdown`, `Reveal` in OS file manager).

### Dialogs

- **Command Palette / Quick Open**: single fuzzy filter input executing studio
  commands (views, split, sidebar tabs, themes, exports) or jumping directly to
  workspace notes.
- **Export dialog**: format picker (`Standalone HTML5 (CSP + SVG)`, `Paginated
  Native PDF 1.7`, `High-DPI Long PNG Image`, `Word (.docx via Pandoc)`,
  `EPUB E-Book (via Pandoc)`, `LaTeX (.tex via Pandoc)`), profile presets
  (`Document`, `Print (A4 + Page #)`, `Minimal`), and native save dialog.
- **Preferences dialog**: four tabs—`Appearance` (5 theme modes + custom JSON
  themes + font size stepper), `Editor` (auto-pair, CJK smart punctuation,
  Source line numbers, strict CommonMark/GFM mode), `Security & Tools` (opt-in
  SSRF-hardened remote HTTPS images toggle + machine-local `TrustedToolsConfig`
  display), and `Language` (`简体中文`, `繁體中文`, `English`).
- **Local History dialog**: browse SHA-256 path-keyed snapshots, preview
  content, restore into the editor buffer as an unsaved change, delete, or
  clear.
- **About dialog**: displays `MarkSI v<version>`, pure-Rust + GPUI + MIT
  summary, and on-demand `Check for Updates` (zero network traffic on open).

## Windows installer presentation

- `MarkSI_<version>_x64-setup.exe` (NSIS) is the recommended Windows installer:
  single executable embedding Simplified Chinese, Traditional Chinese, and
  English installer UI chosen from the OS language, per-machine install under
  `Program Files\MarkSI`, logo + wordmark 164×314 sidebar, and full-width page
  headers without `headerImage` slots.
- `MarkSI_<version>_x64.msi` (WiX) is the enterprise package (`en-US` installer
  UI installing the same three-language app) with a text-free 493×58 banner,
  left-side mark on the 493×312 welcome/finish dialog, and automatic NSIS
  uninstall-entry cleanup (`NsisCleanup`).
