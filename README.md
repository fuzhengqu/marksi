![MarkSI：本地优先的 Markdown 写作台](assets/readme/hero.svg)

**简体中文** | [English](README.en.md)

MarkSI 是一个免费、开源的原生桌面 Markdown 编辑器，基于纯 Rust 与 GPUI 0.3 构建（Windows 使用 Direct3D 11，Linux 使用 Wayland/X11 + wgpu），零 WebView、零 React、零 Node.js 运行时依赖。源码、实时预览和阅读视图共用同一份纯文本，文件始终保存在本机。

[下载最新版本](https://github.com/fuzhengqu/marksi/releases/latest) ·
[功能清单](docs/features.md) · [系统架构](docs/architecture.md) · [参与贡献](CONTRIBUTING.md)

## 一份文档，三种读法

![实时预览：标题、任务列表和代码块在正文里渲染](assets/readme/zh/live-preview.webp)

*实时预览：标题、任务列表和代码块在正文里直接渲染，仍然可以编辑。*

![阅读视图：深色主题下的表格、Mermaid 图表与引用块](assets/readme/zh/reading.webp)

*阅读视图：深色主题下的表格、Mermaid 图表与引用块，工具栏收起。*

![源码视图：Markdown 原文与语法着色](assets/readme/zh/source.webp)

*源码视图：看到的始终是 Markdown 原文，语法保留颜色。*

## 为什么不同

- **纯 Rust 原生引擎**：三 crate 工作区（`marksi-core`、`marksi-render`、`marksi-app`）通过 GPUI 0.3 硬件加速渲染，无 WebView 浏览器进程开销，同时完整保留 MarkSI 安静、内容优先的界面与交互。
- **文件属于你**：文档就是磁盘上的 `.md` 文件，没有账户、云端项目或私有数据库。
- **没有遥测**：不登录也能使用全部功能，应用不收集使用数据。
- **默认纵深安全**：脱离 WebView DOM/IPC 攻击面；在文件系统调用前拦截 Windows UNC/SMB 凭据泄漏；原始 HTML 默认按文本显示，导出开启严格清洗后仅保留安全结构标签并附带严格 CSP；远程图片默认关闭，开启后经 DNS IP 固定、手动重定向校验、10 MB 上限与魔数 MIME/无脚本 SVG 校验；自定义主题采用类型化 JSON 调色板，屏蔽 CSS `@import`/`url()` 逃逸；外部工具隔离在本机配置并禁止 Shell 解释器。
- **单实例转发**：双击文件、文件夹或运行 `marksi note.md`，通过 256 位 OS CSPRNG 令牌与 8 KiB 有界回环通道交给已经打开的窗口（文件夹作为工作区打开），而不是再开一份副本。
- **导出是可选项**：独立 HTML、PNG、原生分页 PDF 1.7；需要时再用本机 Pandoc 导出/导入 DOCX、EPUB 等格式。

## 功能

- **写作**：源码、实时预览、阅读视图；专注、打字机、只读模式；自动配对、智能标点（含中文语境智能引号）、Emoji 补全、查找替换、多光标编辑，以及基于原生 `EntityInputHandler` 的中文输入法组合输入。
- **Markdown**：CommonMark/GFM、表格（含对齐与行内编辑）、任务列表、脚注、front matter、`[TOC]` 目录、提示块、纯 Rust LaTeX 数学公式（`latex-rust`）、纯 Rust Mermaid 图表（`mermaid-rs-renderer`）与代码高亮（`syntect`）。
- **工作区**：文件树/扁平列表、大纲、快速打开、Unicode 安全全文搜索；置顶文件与文件夹；重命名、复制、移动、移至系统回收站删除；保留编码与换行符，保留可恢复的本地历史快照与按窗口隔离的恢复草稿。
- **图片**：插入、拖放、粘贴；文档相对路径；灯箱预览；宽度与高度调整，包含/覆盖适应模式；默认惰性占位、按需启用加固远程图片缓存。
- **导出**：独立 HTML（含配置档、严格 CSP 与内嵌 SVG）、PNG（`resvg`）、原生分页 PDF 1.7（`pdf-writer`，非 ASCII 文档自动嵌入子集化 TrueType/CJK 字体）；可选本机 Pandoc 导出/导入；复制为 Markdown、HTML 或纯文本。
- **界面**：保持原版 38px 标题栏、汉堡展开单行菜单（文件/编辑/格式/视图/帮助）、三标签侧边栏（文件/大纲/搜索）与 30px 状态栏；简体中文、繁體中文、英文；浅色、深色、柔和棕褐、高对比度与跟随系统；安全 JSON 自定义主题（兼容导入旧 `.css` 颜色变量）、快捷键自定义、多窗口、80%–160% 界面缩放与 GitHub 更新检查。

完整功能与实现状态见 [docs/features.md](docs/features.md)。

## 安装

从 [GitHub Releases](https://github.com/fuzhengqu/marksi/releases/latest) 下载最新版本。
每个 `v*` 标签都会自动构建并发布 Windows 与 Linux 安装包。

**Windows**

- 推荐 `MarkSI_<版本>_x64-setup.exe`：单个文件，内置简体中文、繁體中文和英文
  安装界面，按系统语言自动选择。
- `MarkSI_<版本>_x64.msi` 面向企业部署，安装同一套三语言应用。
- 安装到 `Program Files\MarkSI`，需要管理员权限。0.70 起按机器安装；
  更早的 per-user 安装会在升级时自动迁移。

**Linux**

- `.deb`（Debian/Ubuntu）、`.rpm`（Fedora/RHEL）、`.AppImage`（通用）。
- Flatpak 由 CI 构建，元数据在 [`flatpak/`](flatpak/)。

安装包未签名，Windows 可能显示 SmartScreen 提示。每个 Release 附带
`SHA256SUMS.txt` 和第三方声明，可在安装前自行校验。

运行环境：Windows 10/11（Direct3D 11），或 Linux（Wayland / X11 + Vulkan / wgpu）。不再依赖 WebView2 或 WebKitGTK。

## 从源码运行

需要 Rust 1.101.0（由仓库 `rust-toolchain.toml` 固定；无需 `npm install`）。Windows 还需要 Visual Studio Build
Tools 的“使用 C++ 的桌面开发”工作负载与 Windows SDK（含 Direct3D 着色器编译器
`fxc.exe`）；Linux 需要 GPUI 常用桌面开发库（`build-essential`、`libssl-dev`、
`pkg-config`、`libxcb1-dev`、`libxkbcommon-dev`、`libxkbcommon-x11-dev`、
`libwayland-dev`、`libvulkan-dev`、`libfontconfig1-dev`）。仓库治理脚本使用零
依赖的 Node.js 22.12+。

```bash
cargo run -p marksi
```

发布构建与全套测试：

```bash
cargo test --workspace
cargo build --release --locked
```

安装后也可以从命令行打开文件或文件夹到已运行的窗口：

```bash
marksi path\to\note.md
marksi path\to\workspace
marksi --version
```

## 安全

请通过 [GitHub Security Advisories](https://github.com/fuzhengqu/marksi/security/advisories/new)
私下报告问题，不要在公开 issue 中披露敏感细节。见 [SECURITY.md](SECURITY.md)。

## 贡献

欢迎 issue 和 pull request。较大的改动请先开 issue 讨论；提交前请阅读
[CONTRIBUTING.md](CONTRIBUTING.md)。

## 许可证

MIT。见 [LICENSE](LICENSE) 与 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)。
