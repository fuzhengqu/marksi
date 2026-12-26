![MarkSI：本地优先的 Markdown 写作台](assets/readme/hero.svg)

**简体中文** | [English](README.en.md)

MarkSI 是一个免费、开源的纯 Rust 原生桌面 Markdown 写作台，基于 GPUI 0.3 硬件加速界面构建（Windows 使用 Direct3D 11，Linux 使用 Wayland/X11 + wgpu），零 WebView、零 React、零 Node.js 运行时依赖。源码、实时预览与阅读视图共用同一份纯文本缓冲，所有文档始终保存在本机。

[下载最新版本](https://github.com/fuzhengqu/marksi/releases/latest) ·
[功能清单](docs/features.md) · [系统架构](docs/architecture.md) · [参与贡献](CONTRIBUTING.md)

## 一份文档，三种读法

![实时预览：标题、任务列表和代码块在正文里渲染](assets/readme/zh/live-preview.webp)

*实时预览：在单一纯文本缓冲中直接渲染标题、任务列表、可视化表格、数学公式与图表，切换视图保持滚动锚点。*

![阅读视图：深色主题下的表格、Mermaid 图表与引用块](assets/readme/zh/reading.webp)

*阅读视图：纯 Rust 渲染的排版视图，支持 LaTeX 数学公式、Mermaid 图表、代码高亮与引用提示块。*

![源码视图：Markdown 原文与语法着色](assets/readme/zh/source.webp)

*源码视图：始终保留规范 Markdown 原文，支持多光标编辑、行号显示与原生中文输入法组合输入。*

## 为什么不同

- **纯 Rust 原生性能**：三 crate 工作区架构（`marksi-core`、`marksi-render`、`marksi-app`），无内置浏览器进程与 WebView 内存开销，冷启动迅速。
- **文件完全属于你**：文档就是磁盘上的标准 `.md` 文件，无账户、无云端锁定、无遥测、无付费激活。
- **默认纵深安全**：彻底消除 WebView DOM/IPC XSS 攻击面；在任何文件系统调用前拦截 Windows UNC/SMB 零点击 Net-NTLMv2 凭据泄漏；远程图片默认关闭，开启后经 DNS IP 固定、手动重定向校验、10 MB 流上限与魔数 MIME/无脚本 SVG 校验；自定义主题采用类型化 JSON 调色板，免疫 CSS `@import`/`url()` 逃逸；外部工具配置隔离在本机配置目录并禁止 Shell 解释器。
- **单实例安全转发**：双击文件或运行 `marksi note.md` 时，通过 256 位操作系统 CSPRNG 令牌与 8 KiB 有界回环通道将文件转发至已运行的窗口。
- **全离线渲染与导出**：内置纯 Rust LaTeX 公式、Mermaid 图表、语法高亮、独立 CSP HTML5、原生分页 PDF 1.7 与高分 PNG 导出；按需调用本机 Pandoc 导出/导入 DOCX、EPUB 等格式。

## 核心功能

- **写作与编辑**：源码 / 实时预览 / 阅读三视图无缝切换并保留滚动锚点；多标签页（中键关闭、未保存指示点）与分屏视图；所见即所得可视化 GFM 表格编辑（单元格内联编辑、增删行列、左/中/右对齐、CJK 宽字符对齐与完整撤销/重做）；`/` 斜杠命令菜单与选中文本浮动气泡工具栏；原生 CJK 输入法（`EntityInputHandler`）与修复的中文智能引号；智能粘贴（选中文本粘 URL 自动转链接、TSV 转表格、安全 HTML 转 Markdown）；专注、打字机与只读模式。
- **五模式可调宽侧边栏**：
  - **文件**：新建笔记、新建文件夹、重命名、复制、移至系统回收站（而非不可逆直删），支持树状与扁平列表切换。
  - **大纲**：随滚动/光标实时高亮当前章节，并统计各章节字数。
  - **搜索**：Unicode 安全的全文检索，精准定位行列而不因特殊大小写折叠触发越界。
  - **知识网络**：Obsidian 风格 `[[WikiLinks]]` 双向链接、已链接/未链接反向引用一键转链、层级 `#tag/subtag` 标签树。
  - **图库**：全工作区图片资产盘点（分辨率、体积、引用计数）、`全部 / 当前文档 / 未引用` 筛选、灯箱缩放（50%–250%）、同步重写所有笔记链接的重命名、一键将孤立图片移至系统回收站。
- **排版与扩展 Markdown**：CommonMark / GFM、任务列表、脚注、YAML front matter、`[TOC]` 目录、GitHub 提示块、纯 Rust LaTeX 数学公式（`latex-rust` + 内置 STIX Two Math）、纯 Rust Mermaid 图表（`mermaid-rs-renderer`）与 `syntect` 语法高亮。
- **导出与导入**：带严格 CSP 的独立 HTML5（支持 Document / Print / Minimal / Custom 配置档）、原生分页 PDF 1.7（`pdf-writer`，支持纸张、页眉页脚与书签）、高分长图 PNG（`resvg`），以及可选外部 Pandoc（DOCX / ODT / EPUB / LaTeX / RTF 导出；DOCX / ODT / EPUB / RTF / HTML 导入）。
- **主题与多语言**：内置暖纸浅色（Warm Paper Light）、蓝灰深色（Blue-Graphite Dark）、柔和棕褐（Sepia）、高对比度（High Contrast）与跟随系统主题，支持本机安全 JSON 自定义主题；界面支持简体中文、繁體中文与 English，支持 80%–160% 界面缩放与本地历史快照。

完整功能与实现状态见 [docs/features.md](docs/features.md)。

## 安装

从 [GitHub Releases](https://github.com/fuzhengqu/marksi/releases/latest) 下载最新版本。
每个 `v*` 标签都会自动构建并发布 Windows 与 Linux 安装包。

**Windows**

- 推荐 `MarkSI_<版本>_x64-setup.exe`：单个文件，内置简体中文、繁體中文和英文安装界面，按系统语言自动选择。
- `MarkSI_<版本>_x64.msi` 面向企业部署，安装同一套三语言应用。
- 按机器安装到 `Program Files\MarkSI`，需要管理员权限；更早的 per-user 安装会在升级时自动迁移。

**Linux**

- `.deb`（Debian/Ubuntu）、`.rpm`（Fedora/RHEL）、`.AppImage`（通用）。
- Flatpak 由 CI 构建，元数据在 [`flatpak/`](flatpak/)。

安装包未签名，Windows 可能显示 SmartScreen 提示。每个 Release 附带
`SHA256SUMS.txt` 和第三方声明，可在安装前自行校验。

运行环境：Windows 10/11（Direct3D 11），或 Linux（Wayland / X11 + Vulkan / wgpu）。不再依赖 WebView2 或 WebKitGTK。

## 从源码运行

只需要 Rust stable（无需 `npm install`）。

- **Windows**：安装 Visual Studio Build Tools“使用 C++ 的桌面开发”工作负载与 Windows SDK（含 Direct3D 着色器编译器 `fxc.exe`）。
- **Linux**：安装 GPUI 桌面开发库（`build-essential`、`libssl-dev`、`pkg-config`、`libxcb1-dev`、`libxkbcommon-dev`、`libxkbcommon-x11-dev`、`libwayland-dev`、`libvulkan-dev`、`libfontconfig1-dev`）。
- **治理脚本（可选）**：仓库内置零第三方依赖的 Node.js 22.12+ 校验脚本（`npm test`、`npm run audit:public`、`npm run notices:check`、`npm run flatpak:check`）。

```bash
cargo run -p marksi
```

发布构建与全套测试：

```bash
cargo test --workspace
cargo build --release --locked
```

安装后也可以从命令行打开文件或文件夹：

```bash
marksi path\to\note.md
marksi --version
```

## 安全

请通过 [GitHub Security Advisories](https://github.com/fuzhengqu/marksi/security/advisories/new)
私下报告问题，不要在公开 issue 中披露敏感细节。详细安全边界见 [SECURITY.md](SECURITY.md)。

## 贡献

欢迎 issue 和 pull request。较大的改动请先开 issue 讨论；提交前请阅读
[CONTRIBUTING.md](CONTRIBUTING.md) 与 [AGENTS.md](AGENTS.md)。

## 许可证

MIT。见 [LICENSE](LICENSE) 与 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)。
