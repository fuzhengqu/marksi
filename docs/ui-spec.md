# MarkSI UI specification

## Layout

```text
┌──────────────────────────────────────────────────────────────┐
│ ☰  MarkSI          document.md                  ◐   ─  □  ✕  │ 38px
├───────────────┬──────────────────────────────────────────────┤
│ Files Outline │                                              │
│ Search        │          # Heading                           │
│               │          paragraph text                      │
│  workspace    │          (max 860px, centered)               │
│  / file tree  │                                              │
│               │                                              │
│               │                                              │
├───────────────┴──────────────────────────────────────────────┤
│ Markdown · UTF-8 · LF          1,234 words · 5,678 chars     │ 30px
└──────────────────────────────────────────────────────────────┘
```

- Title bar: 38px, custom drag region, hamburger, wordmark, document title,
  theme toggle, window controls.
- Sidebar: 270px default, resizable (`180–520px`); tabs Files / Outline /
  Search. Below 760px the sidebar overlays the document area and the editor,
  reading view, and preview shift right by the sidebar width so content stays
  clear of it.
- Editor: centered column, max-width 860px; the writing surface is quiet.
- Status bar: 30px; document facts on the left, counts on the right.
- No permanent toolbar. Formatting and export live in the overlay menu,
  keyboard shortcuts, and the status bar.
- Overlays use a dimmed scrim and a centered GPUI modal surface with a strong
  title, keyboard dismissal, and no nested chrome. Preferences use grouped
  rows; quick open uses a single search field plus a keyboard-navigable result
  list; draft recovery uses a read-only preview and two explicit actions.

## Visual language

MarkSI uses a content-first, quiet information architecture rendered natively
with GPUI 0.3 (`Direct3D 11` on Windows, `Wayland`/`X11` + `wgpu` on Linux).
Its palette, iconography, spacing, and motion are designed for this project.

### Tokens

| Token | Light | Dark | Sepia | High contrast |
|---|---|---|---|---|
| `--bg` | `#fbfbfa` | `#1d2024` | `#f4ecd8` | `#000000` |
| `--bg-elevated` | `#ffffff` | `#252930` | `#fbf5e6` | `#0b0b0b` |
| `--sidebar-bg` | `#f3f2ef` | `#191c20` | `#ece2cc` | `#050505` |
| `--titlebar-bg` | `#f7f6f3` | `#1b1e22` | `#f0e7d3` | `#000000` |
| `--fg` | `#26282b` | `#e7e9ec` | `#3b3125` | `#ffffff` |
| `--fg-muted` | `#6f7378` | `#9aa0a8` | `#75654f` | `#d6d6d6` |
| `--border` | `#e4e2dd` | `#30353c` | `#d9cbb1` | `#6a6a6a` |
| `--accent` | `#2f6f62` | `#78c6b5` | `#8a5a2b` | `#66e0ff` |
| `--accent-soft` | `#e5f1ee` | `#1f3b36` | `#ead9bd` | `#003b47` |
| `--selection` | `#cfe7e2` | `#2e5a52` | `#e3cd9f` | `#005a6b` |
| `--danger` | `#b8473d` | `#f08a80` | `#a84236` | `#ff8a8a` |

Typography:

- UI: `Segoe UI Variable`, `Segoe UI`, Microsoft YaHei UI, Microsoft JhengHei
  UI, Noto Sans CJK SC/TC, PingFang SC/TC, system-ui, sans-serif.
- Editor: same family, 16px by default, line-height 1.7. The preference range
  is 14–22px.
- Interface language: Simplified Chinese (`zh-Hans`), Traditional Chinese
  (`zh-Hant`), and English are available. A fresh install follows the first
  supported system locale and falls back to Simplified Chinese; after that the
  saved preference wins. The preference applies immediately to menus, dialogs,
  sidebar, status bar, editor search, dates, and numbers. Legacy `zh-CN` and
  `zh-TW` values map to the script codes.
- Windows packages: the NSIS `setup.exe` is the recommended single installer.
  It contains English, Simplified Chinese, and Traditional Chinese installer
  translations and selects the operating-system language automatically. The
  MSI is the enterprise deployment package; its WiX installer UI is `en-US`,
  which does not limit the application's three-language interface. The MSI
  filename is language-neutral (`MarkSI_<version>_x64.msi`), so it does not
  imply an English-only application. Both installers use the per-machine
  `Program Files\MarkSI` location, request administrator rights, and use branded
  header/sidebar/banner/dialog art with publisher/homepage/copyright metadata;
  the installer license page keeps the repository's MIT `LICENSE` unchanged.
- Installer art keeps wizard text clear: NSIS has no header or uninstaller
  header image slots, so license/install/uninstall titles use the full width.
  Its 164×314 sidebar contains the mark and a large wordmark without small
  print. The WiX 493×58 banner has no logo, only a bottom accent rule, and the
  493×312 welcome/finish dialog contains a single logo in the left blank area,
  with the right side free for wizard text. The `.msi` file itself keeps the
  Windows Installer shell icon; shortcuts and Apps & Features use the product
  icon.
- Writing column: 860px by default. The preference range is 680–1100px.
- Interface zoom: 100% by default. The preference range is 80%–160% in 10%
  steps and scales the whole application surface.
- Code: `Cascadia Code`, `JetBrains Mono`, Consolas, monospace, 13.5px.

Spacing: 4 / 8 / 12 / 16 / 24 / 32. Radii: 6 / 10 / 14. Motion: 150–220ms
ease-out; honor reduced-motion preferences.

## Interaction rules

- `Ctrl+N`: new document.
- `Ctrl+O`: open file.
- `Ctrl+Shift+O`: open folder.
- `Ctrl+S`: save.
- `Ctrl+Shift+S`: save as.
- Saving a new document suggests its first level-one heading as the filename,
  with invalid filesystem characters replaced and a `.md` extension added when
  needed. If the document has no level-one heading, the existing
  `未命名.md` / `Untitled.md` name is kept. Existing documents keep their
  current filename in Save As.
- `Ctrl+F`: find panel.
- `Ctrl+H`: find and replace.
- `Ctrl+P`: quick open across recent files and the workspace.
- `Ctrl+Shift+F`: focus workspace search.
- `Ctrl+,`: open preferences.
- `Ctrl+Shift+B`: toggle the sidebar.
- `Ctrl+/`: toggle source and editable live preview.
- View > Reading view opens the fully rendered, read-only surface. The status
  bar returns to source from reading mode.
- `Ctrl+B` / `Ctrl+I` / `Ctrl+K`: bold / italic / link.
- `Ctrl+Shift+I`: insert a local image.
- `Ctrl+Alt+F` / `Ctrl+Alt+T` / `Ctrl+Alt+R`: focus / typewriter /
  read-only mode.
- `Ctrl+Alt+C` / `Ctrl+Alt+H` / `Ctrl+Alt+P`: copy the document as Markdown /
  HTML / plain text.
- `Ctrl+=` / `Ctrl+-` / `Ctrl+0`: zoom the interface in, out, or reset to
  100%.
- Hamburger reveals a compact single-row overlay menu bar. File takes over the
  hamburger’s position, followed by Edit, Format, View, and Help; the hamburger
  is hidden while the bar is open. The category row is the only thing shown on
  first click; clicking a category opens its dropdown, and moving across
  categories switches the dropdown while it is open. Clicking blank space
  closes the bar and restores the hamburger. Escape also closes it. Export,
  Preferences, and Quit MarkSI are File items; Edit contains the copy actions.
  The menu has no per-dropdown footer. Help contains Check for updates and
  About MarkSI. About keeps only its top-right close button, shows the GitHub
  project and issue links, and performs no network request when opened.
- Native title bar is off by default. When enabled, the custom minimize,
  maximize, and close controls disappear, the custom drag region is removed, and
  the operating system window frame (GPUI native window decorations) supplies
  those controls and Snap Layouts where available. The native title follows the
  document name and unsaved marker.
- File > New window (`Ctrl+Shift+N`) opens an independent editor window with an
  empty document. Each window keeps its own recovery draft; the main window
  keeps session restore and window-frame memory. Closing a dirty secondary
  window asks before discarding unsaved changes.
- Launching MarkSI again focuses the running main window instead of creating a
  second application instance. If the new launch carried a supported file path,
  the running window opens that file after the normal unsaved-change guard; the
  second process exits without showing a window.
- Sidebar tabs are keyboard reachable and preserve state. An empty workspace
  shows four actions above Recent files: Open file, Open folder, Quick open,
  and New document. There is no footer action row.
- Preferences > Files can switch the workspace tree to a flat list. The flat
  list recursively shows supported files with relative paths and no folder
  rows; it is off by default and does not alter tree expansion state.
- Supported workspace files expose a keyboard-focusable action button. Its menu
  offers Rename, Duplicate, Move to folder, and Delete. Rename and move use a
  small form dialog, duplicate confirms the copy, and delete requires an
  explicit destructive confirmation that also warns when the open document will
  close. Workspace deletions move files to the OS Recycle Bin / FreeDesktop
  Trash where supported. These overlays use the shared modal scrim and close
  with Escape.
- The Files tab shows a Pinned section above the workspace when entries exist.
  Each pinned row opens a file or folder and reveals an unpin button on hover.
  Row menus include Pin to sidebar for files and folders and Unpin when already
  pinned.
- Preferences > Keyboard shortcuts groups commands with a key badge and Change
  button. Recording shows the pending keys in the badge; Escape cancels,
  Backspace/Delete unbinds, conflicts show an inline error, and Reset shortcuts
  restores defaults.
- Preferences > Appearance offers System, Light, Dark, Sepia, and High contrast
  in a compact select. The title-bar toggle always switches to the opposite
  resolved light/dark family, leaving System mode when used. System follows the
  OS preference (`WindowAppearance`) without a restart.
- Preferences > Appearance selects Automatic, Left to right, or Right to left
  document direction. Automatic follows the first strong character after front
  matter; the editor and reading view stay in sync, while code, Mermaid, and
  math remain LTR. The interface itself stays LTR.
- Preferences > Files can remember the window size and position. Saved bounds
  are validated against the current monitors; offscreen windows return to the
  nearest work area, and disabled memory clears the stored frame.
- While an IME is composing (via GPUI `EntityInputHandler` preedit spans),
  application shortcuts are ignored and MarkSI does not auto-pair Markdown
  markers, convert quotes, or open emoji suggestions. Committed candidate text
  and Chinese punctuation appear exactly once.
- Keyboard focus navigation moves cleanly across the editor, sidebar tabs
  (arrow keys with manual activation), and modal dialogs (Tab wrapping and
  focus restoration on close), while reduced-motion preferences disable
  transitions.
- Preferences > Appearance can pick a local custom theme from the app data
  `themes` folder, reload the list, or open the folder. Custom themes are
  validated as typed JSON color palettes (`CustomThemePalette`, `#RRGGBB` /
  `#RRGGBBAA` hex tokens only); legacy `.css` files in the folder have only
  literal `--token: #RRGGBB` color variables extracted safely, ignoring all
  `@import`, `url()`, and selector rules (via `sanitize_custom_css` /
  `import_safe_legacy_css_tokens`). Applying a theme is immediate and a
  missing file falls back to the built-in palette.
- Preferences > Advanced expands a JSON editor seeded from the current settings,
  with Apply JSON, Copy JSON, and Reload current. Invalid JSON shows an inline
  error; ignored fields are listed as warnings and the accepted fields still
  apply.
- Preferences > Files can restore the last document and workspace at startup.
  Only paths and the view mode are stored; a recovered draft or command-line
  file takes precedence.
- Documents over 500,000 characters show a Large file mode badge in the status
  bar and use the Source label while live-preview decorations are off.
  Preferences > Editor can disable large-file optimizations. Opening reading
  view first shows a centered confirmation card with the character count,
  Render reading view, and Back to source; print and PNG export render the full
  view without the card.
- File > Reopen with encoding opens a radio list of supported encodings, with
  the current encoding marked and a warning when the document is dirty. The
  action decodes only; saving remains a separate user action.
- File > Local history opens a two-pane dialog: saved versions on the left,
  a read-only preview and restore/delete actions on the right. Clearing requires
  a second confirmation. The footer states that snapshots stay in the local app
  data folder and are never uploaded.
- Recent rows keep their remove `×` hidden until the row is hovered or the
  button receives keyboard focus. The button removes only that row. File >
  Clear recent files removes the entire list and leaves the empty-state copy.
- MarkSI boots directly into the editable live-preview surface. There is no
  full-screen welcome page; an empty document shows the editor prompt and is
  ready for typing immediately.
- New document clears the editor, focuses the blank editor, and shows a
  confirmation toast so the transition is unambiguous.
- About displays the product version, starting at `0.01`. Each bug-fix or
  feature release increments it by exactly `0.01`; versions never skip.
- About includes a collapsed Third-party notices section. Expanding it shows the
  generated dependency inventory and license texts in a scrollable monospace
  panel; opening About performs no network request.
- Preferences > Updates can enable automatic update checks. When enabled, the
  app checks the fixed GitHub Releases API at most once every 24 hours after
  startup, shows a non-modal notice, and never sends document data. Help >
  Check for updates is always available and opens a compact dialog with the
  current/latest version, release notes, and a GitHub download action. Update
  checks are disabled by default.
- Unsaved changes are always visible via a dot next to the title.
- The initial empty untitled document uses the normal editor surface; typing,
  opening a file, or choosing New document replaces the empty state directly.
- Preferences apply immediately and are persisted locally. Reset restores the
  documented defaults.
- Recovery is always user-confirmed: MarkSI never silently overwrites an
  unsaved buffer at startup.
- A clean document reloads when its file changes externally; a dirty document
  keeps local edits and raises a conflict toast.
- Toast messages are transient, non-blocking, and never contain document text.

## View modes

- Opened documents and new blank documents start in live preview.
- Source mode always shows the canonical Markdown source.
- Live preview keeps the same Rope-backed canonical editing buffer (`DocumentBuffer`).
  Formatting punctuation (`#`, emphasis marks, link destinations, and
  inline-code ticks) is hidden on inactive lines; the active line reveals its
  source markers. Editing, selections, undo history, find/replace, and save
  operate on the original Markdown text while preserving the scroll anchor line
  across mode switches.
- Reading view renders the full native GPUI document surface with images,
  tables, code fences, Mermaid diagrams, and math. It is read-only; the status
  bar returns to source, and the View menu can open it from any mode.
- Reading-view fenced code blocks show a localized copy button in the language
  header. It copies the highlighted code without fences, briefly shows a copied
  state, and disables itself for empty blocks. The control is omitted from
  print, PNG capture, and exported HTML.
- Live preview is intentionally text-first while rendering structured elements
  inline on inactive lines:
  - Local images on inactive lines render inline; clicking one moves the caret
    to its Markdown source line.
  - ATX and Setext headings on inactive lines use the reading view's size and
    weight hierarchy, while the active heading line returns to literal source.
  - Block quotes on inactive lines hide their `>` markers and show an accent
    rule, subtle background, and nested indentation.
  - Horizontal rules render as a centered divider until the line is activated.
  - Fenced code blocks on inactive lines show a card surface and language badge
    while hiding their fences; clicking the badge reveals the source. A copy
    button beside the badge writes the fenced code to the clipboard and briefly
    shows a copied state without revealing the source.
  - Top-level tables on inactive lines render with header styling, alignment,
    striping, inline cell formatting, and optional inline cell editing (with
    CJK display-width alignment on write-back); activating a table's source
    line reveals its Markdown source. Tables inside code fences, quotes, or
    list items stay literal.
  - Leading YAML front matter on inactive lines renders as a compact card with
    a YAML badge and metadata rows; clicking it reveals the original YAML, and
    its delimiters never become headings or dividers.
  - Inline `$...$` and whole-line display `$$...$$` math on inactive lines
    render natively with `latex-rust` (embedded STIX Two Math font); clicking
    the formula or placing the caret on its line reveals the delimiters. Math
    inside code, front matter, URLs, and HTML stays literal.
  - Top-level `mermaid` fences on inactive lines render as static, zero-JS
    diagrams via `mermaid-rs-renderer` in a bordered card; clicking the diagram
    or placing the caret inside the fence reveals the original source. The card
    header shows a Mermaid label and a localized copy-source button that writes
    the fence content without revealing or rewriting it. In reading view, the
    collapsed source disclosure is localized and carries the same copy action;
    copying does not expand it. Other languages and nested fences keep their
    code cards.
  - Top-level GitHub alert quotes render with a per-kind accent, background,
    and title label; clicking the label or activating its line reveals the
    `[!NOTE]`-style marker.
  - Link text keeps its accent underline; Ctrl+Click opens `http:`, `https:`,
    and `mailto:` targets externally and jumps fragment links to their matching
    headings, while a plain click still edits.
  - Inactive footnote references render as superscript badges; Ctrl+Click jumps
    to the matching definition, and a plain click reveals the source marker.
  - Relative links to saved Markdown or text documents open in MarkSI from both
    previews; a `#heading` fragment jumps to the matching heading in the opened
    document. Absolute paths, unsupported extensions, and unsafe schemes show
    an explanatory message instead.
  - Inactive unordered list markers render as accent bullets, ordered lists
    renumber from their first source number with `.`/`)` delimiters preserved,
    and task checkboxes stay visible. GFM task markers on inactive lines render
    as checkboxes; clicking one or pressing Space/Enter rewrites `[ ]` or `[x]`
    in place.
  - Remote images stay inert placeholders until remote loading is enabled, and
    images, task markers, quote markers, rules, code fences, or heading-like
    text inside code fences remain literal text.

## Writing modes

- Focus mode dims every line outside the current blank-line-delimited block.
  The active block stays at full contrast, including when it is a heading,
  list, quote, or code fence.
- Typewriter mode keeps the active line near the vertical center of the editor
  after cursor movement and typing. It does not add artificial whitespace or
  alter the document.
- Focus and typewriter affect the editor only. They can be combined and are
  available from View, Preferences > Writing, and the keyboard.
- Read-only mode disables text input, formatting commands, and every image
  insertion path. Selection, find/replace, copy, export, and print remain
  available. The View items and Preferences show the current state, formatting
  items are disabled, and the status bar displays a Read only badge.
- Writing modes are persisted with the other preferences and restore on the
  next launch.

## Markdown strictness

- Strict mode is on by default and requires whitespace after ATX heading
  markers (`### Title`). It can be disabled in Preferences > Markdown.
- With strict mode off, compact headings such as `###Title` render as headings
  in reading view, export, copy, and the outline. Under-indented nested list
  markers and continuation text are padded to the parent content indent, and
  list markers inside blockquotes are normalized recursively.
- Lax normalization covers continuation paragraphs before and after blank
  lines, CRLF input, and single- or multi-level blockquotes. Tab-indented list
  lines are left as written.
- Fenced code, front matter, and indented code keep their literal markers in
  both modes. The canonical Markdown source is never rewritten.

## Raw HTML

- Raw HTML is off by default. In preview, export, print, and copy it stays
  escaped text and can never execute.
- Preferences > Markdown can enable raw HTML preview/export. Because MarkSI
  renders natively in GPUI without a browser DOM, raw HTML never executes in
  the app; in standalone HTML5 export, a strict `ammonia` allowlist sanitizer
  runs on user HTML and keeps only safe structural and inline tags such as
  headings, lists, tables, details, emphasis, code, and links.
- Scripts, styles, images, forms, embedded content, classes, ids, inline
  styles, and event handlers are removed. Links keep only safe protocols and
  open only when the user clicks them. App-generated code, image, table, math,
  and Mermaid markup is unaffected.

## Typing assistance

- Auto pair closes `()`, `[]`, `{}`, quotes, and the Markdown markers `*`, `_`,
  `~`, `=`, `$`, and `` ` ``. Typing the same marker again promotes an empty
  single pair to a double pair, which makes `**bold**` and `~~strike~~` quick.
  Typing immediately before an existing closing run moves over it instead of
  duplicating it.
- Auto pair leaves block-leading markers alone. A line that starts with `*`, `-`,
  `_`, `=`, `$`, or a backtick keeps the literal marker so lists, rules, setext
  headings, fences, and display math can be typed normally. Inside code, link
  destinations, and front matter, marker pairing is suppressed.
- Smart punctuation is an opt-in preference and is off by default so Markdown
  syntax remains literal unless the writer asks for typographic input. When
  enabled it produces curly quotes (including parity-tracked CJK quotes after
  Chinese characters), apostrophes, en/em dashes (`--`/`---`), and ellipses
  (`...`). It skips code, incomplete and complete link destinations and titles,
  YAML front matter, indented code, and line-leading dash syntax.
- Emoji autocomplete offers a curated set of common GitHub-style aliases after
  `:`. Accepting a suggestion replaces the alias with its Unicode emoji. The
  popup is suppressed in code, link destinations, and front matter; the
  preference can turn it off without affecting the rest of the editor.
- The three typing preferences apply immediately to the live GPUI editor
  buffer and persist locally.

## Interface zoom

- View > Zoom in, Zoom out, and Actual size mirror `Ctrl+=`, `Ctrl+-`, and
  `Ctrl+0`. The menu items disable at the 80% and 160% bounds, and Actual size
  disables at 100%.
- View > Toggle fullscreen uses the native window state and a fixed F11 shortcut;
  Always on top shows a check mark while the native flag is active.
- Preferences > Appearance exposes the same range as a slider. Zoom affects the
  whole window rather than only editor text; editor text size and writing-column
  width remain separate preferences.
- GPUI scales its UI layout and typography directly from the `zoomLevel`
  setting, and the selected level persists across launches.

## Copy actions

- Edit > Copy copies the whole document, not just the current selection.
- Copy as Markdown writes the canonical source with platform-native line
  endings. Copy as plain text keeps headings, paragraphs, lists, tables, task
  state, blockquotes, code, alerts, and math while omitting preview-only labels
  such as footnote backreferences.
- Copy as HTML writes sanitized HTML derived from the same `marksi-render`
  pipeline used by standalone HTML5 export, written through the native OS
  clipboard (`arboard`).
- Each action confirms success with a transient toast. Clipboard HTML follows
  the raw HTML preference and never fetches remote assets.

## Export

- File > Export... opens a compact dialog with Document, Print, Minimal, and
  Custom profiles. Choosing a preset fills the controls; editing any control
  switches the profile to Custom and persists the resulting options.
- Front matter controls whether YAML metadata supplies the HTML title, whether
  author/description/keywords meta tags are emitted, and whether a sanitized
  metadata panel appears above the exported body. Metadata values are escaped;
  front matter itself is never rendered as document content.
- Page setup controls paper size, orientation, margins, and optional header and
  footer templates. Templates accept `{title}`, `{page}`, and `{pages}`. The
  dialog shows the token help inline.
- Export HTML writes a standalone file with a strict `Content-Security-Policy`
  and hydrated syntax/math/Mermaid SVGs through the native save dialog (`rfd`).
  Export PDF generates a native paginated PDF 1.7 file (`pdf-writer`) honoring
  the same paper size, orientation, margins, and header/footer templates.
- Image (PNG)... in the File menu renders the document using the current theme
  via `resvg` + `image` PNG encoding. Output dimensions and total pixels are
  bounded (`32,768 px` max height, `67,108,864` max pixels); very long
  documents are rejected rather than silently producing an unreadable or blank
  image. The native save dialog uses a `.png` filter.
- Preferences can store a custom export executable and one argument per line in
  machine-local `trusted-tools.json`. When configured, the dialog shows a
  Custom export action. It saves the HTML first, expands `{input}`,
  `{document}`, and `{title}` per argument, then runs the executable directly
  in the export folder. Shell interpreters are blocked, there is no shell,
  output is discarded, and a non-zero exit code is shown as an error toast.
  Without a configured program the action is disabled and the dialog explains
  why.
- Empty documents show an inline note and disable export actions.

## Pandoc export

- File > Pandoc export... opens a dialog that probes the configured external
  Pandoc and shows its reported version. Export stays disabled until detection
  succeeds. Format choices are DOCX, ODT, EPUB, LaTeX, and RTF.
- Preferences stores an optional executable path in machine-local
  `trusted-tools.json`; an empty path means `pandoc` from PATH. A Detect button
  runs `pandoc --version` and reports success or a bounded error message.
- Pandoc is not bundled or downloaded. The dialog warns that Pandoc may fetch
  remote images referenced by the document and that relative local images need
  a saved document.
- Export writes a temporary Markdown source, runs Pandoc with fixed arguments
  and the document folder as the resource path, then writes the output through
  the same atomic file path as other exports. The native save dialog filters by
  the selected format.

## Pandoc import

- File > Pandoc import... first checks that Pandoc is available, then opens a
  native picker filtered to DOCX, ODT, EPUB, RTF, HTML, and HTM.
- The current document is replaced only after the discard confirmation. The
  converted Markdown opens as a dirty, unsaved document named after the source
  file and switches to live preview.
- Extracted images are embedded as data URLs so the imported document does not
  depend on temporary media paths. Only files inside Pandoc's temporary media
  folder that pass magic-byte MIME validation are embedded; path traversal and
  unknown media types remain literal.
- Import formats and the external-tool requirement are stated in the menu and
  documented; Pandoc is never bundled.

## Images

- The menu exposes Image... under Format. Insertion uses the same flow as
  `Ctrl+Shift+I`, drag/drop, and clipboard paste.
- Inserted images are placed on their own block, with blank lines added at the
  caret when needed. The alt text is derived from the asset filename.
- Preferences > Images configures a document-relative asset folder. The default
  is `assets`; absolute paths, UNC/device paths, and `..` traversal are
  rejected.
- An optional image root path can be absolute or relative to the workspace or
  document folder. Paths beginning with `/` try the root first; other relative
  paths try the document folder first and fall back to the root. All local
  image reads check `is_unc_or_device_path` before any filesystem syscall and
  enforce canonical root containment via `validate_local_asset_path`. The
  canonical Markdown is never rewritten.
- An optional http/https image root URL is used only when remote image loading
  is enabled. Local document/root candidates are tried first; a relative image
  falls back to the URL base only if the local reads fail, then uses the remote
  cache. No uploader or automatic upload exists.
- Local images render inline in preview. Remote images, unsafe sources, and
  missing files render as labelled placeholders by default.
- The editable live preview also renders local images inline on inactive
  lines. Width, height, and fit attributes are honored; the active line keeps
  its source visible. Clicking an inline image selects the start of its
  Markdown source so it can be edited. Images inside code fences are not
  rendered. Remote images show a compact placeholder until remote loading is
  enabled, and then use the same remote cache as the reading view.
- Preferences > Images has an off-by-default "Load remote images" toggle. When
  enabled, http/https placeholders are replaced with locally cached images
  fetched through the SSRF-hardened pure-Rust client (DNS IP pinning,
  private/reserved IP rejection, manual redirect checks up to 3 hops, 10 MB
  stream cap, and magic-byte MIME / script-free SVG verification). Turning it
  off immediately restores placeholders. A "Clear cache" action removes cached
  files.
- No image is uploaded by MarkSI. Network access happens only for explicitly
  enabled remote images, never during normal preview or image export.
- Clicking a rendered image opens a full-window lightbox over a dimmed scrim.
  The toolbar provides zoom out, zoom in, reset, and close. `+`, `-`, `0`, and
  `Esc` work from the keyboard. Zoom is bounded to 50%–400%.
- Right-click a loaded image for a compact action menu: View image, Fit:
  contain, Fit: cover, Original size, and local-file actions (Copy image path,
  Open image, Reveal in folder). Fit and reset actions are hidden in read-only
  mode. The menu stays inside the viewport, follows the shared menu-item visual
  language, and dismisses on Escape, outside click, scroll, or resize.
  Placeholders and remote images do not open it.
- Image dimensions are written in the canonical source as width, optional
  height, and optional fit attributes:
  `![alt](image.png){width=320 height=180 fit=contain}`. The attribute block
  must follow the image immediately; resizing normalizes a spaced block onto
  the image. Width-only images preserve their aspect ratio. Fit modes fill
  missing dimensions from the current rendered size and use contain or cover
  sizing; Original size removes width, height, and fit.
- Loaded images in reading view reveal a width handle at the right edge and a
  height handle at the bottom edge on hover or keyboard focus when read-only
  mode is off. Drag the width handle horizontally or use Left/Right; drag the
  height handle vertically or use Up/Down. Both dimensions are bounded to
  24–1600 px and the source is updated when the gesture ends as one undoable
  editor transaction. Explicit width and height are independent; resizing one
  does not silently remove the other.
- Handles are omitted in read-only mode and for footnote images; placeholders
  and remote images are not resizable. Resizing is the only source-editing
  affordance in reading view; text remains read-only.
- Width, height, and fit attributes are preserved through reading view, HTML
  export, rich clipboard HTML, and print. The lightbox remains a viewing surface
  and never edits the Markdown source or copies an asset.

## Mermaid diagrams

- A fenced block with the `mermaid` language renders natively as a diagram via
  `mermaid-rs-renderer` in preview (zero JavaScript execution). Top-level
  fences also render on inactive lines in the editable live preview; clicking
  the diagram reveals its Markdown source. The source disclosure below the
  reading-view diagram stays collapsed by default and opens automatically when
  rendering fails.
- Diagrams are rendered on demand with bounded caching (`128` entries) and
  re-render automatically when the resolved light/dark theme changes.
- Diagrams are centered in a bordered surface and may scroll horizontally when
  wide. The preview never executes diagram click directives or scripts.
- Syntax errors show a concise, wrapped message and keep the source visible.
  Invalid diagrams do not affect the rest of the preview.
- HTML export, rich HTML copy, and print include the rendered static SVG.
  Plain-text copy keeps the Mermaid source rather than an empty placeholder.

## Extended Markdown

- YAML front matter is recognized only at the top of a document and is hidden
  from preview. The source remains visible and editable in the editor. HTML
  export can read `title`, `author`, `date`, `description`, `keywords`, and
  `tags` for document metadata; the export dialog can disable all front matter
  use or enable a visible document-info panel.
- A paragraph containing only `[TOC]` is replaced by a linked contents block
  built from the document headings. The block updates as headings change, and
  the placeholder disappears when there are no headings.
- Footnotes use `[^label]` definitions or inline `^[note]` syntax. Footnote
  links and backlinks scroll within preview. In the editable live preview,
  inactive definitions render as compact labeled cards: lazy and indented
  continuation lines share the surface, clicking the badge reveals the
  `[^label]:` marker, and the definition text stays editable.
- GitHub alerts use `> [!NOTE]`, `> [!TIP]`, `> [!IMPORTANT]`,
  `> [!WARNING]`, or `> [!CAUTION]`. They render as labeled, theme-aware
  callouts in the reading view. In the editable live preview, top-level alerts
  reuse the quote surface with the matching accent and an inline title label;
  clicking the label reveals the source marker.
- Inline `$...$` and display `$$...$$` math render natively with `latex-rust`
  (embedded STIX Two Math font) in preview and in the editable live preview.
  Display formulas are centered and can scroll horizontally when wide; clicking
  one in live preview reveals its source. Math inside code, front matter, URLs,
  and HTML stays literal.
- Mermaid diagrams follow the same strict security boundary in the editable
  live preview as in reading view: static native SVG rendering with no scripts,
  no `foreignObject`, and no click directives. Large documents and documents
  with more than twenty diagrams keep the fenced source instead.
- `==highlight==`, `~subscript~`, and `^superscript^` use the normal text color
  with subtle themed treatment.
- Link reference definitions work throughout the document.
- Raw HTML stays escaped and inert. Unsafe link destinations are not activated,
  and math rendering stays purely static SVG/bitmap output.

## Distinctive choices

- A serif-friendly wordmark and a green-teal accent (`#2f6f62` / `#78c6b5`)
  rather than a blue accent.
- A quiet, warm paper light theme (`#fbfbfa`) and a blue-graphite dark theme
  (`#1d2024`).
- Outline, file tree, and workspace search share a compact, low-contrast rail
  (`270px` default).
- The status bar (`30px`) is an information line, not a control strip; actions
  live in the overlay menu and keyboard shortcuts.
- Clean line iconography plus a MarkSI monogram; no third-party icon font is
  bundled.
