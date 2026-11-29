![MarkSI：本地优先的 Markdown 写作台](assets/readme/hero.svg)

**简体中文** | [English](README.en.md)

MarkSI 是一个免费、开源的 Markdown 编辑器，使用 Rust 与 Tauri 构建。源码、实时预览
和阅读视图共用同一份纯文本，文件始终保存在本机。

[下载最新版本](https://github.com/fuzhengqu/marksi/releases/latest) ·
[功能清单](docs/features.md) · [参与贡献](CONTRIBUTING.md)

## 一份文档，三种读法

![实时预览：标题、任务列表和代码块在正文里渲染](assets/readme/zh/live-preview.webp)

*实时预览：标题、任务列表和代码块在正文里直接渲染，仍然可以编辑。*

![阅读视图：深色主题下的表格、Mermaid 图表与引用块](assets/readme/zh/reading.webp)

*阅读视图：深色主题下的表格、Mermaid 图表与引用块，工具栏收起。*

![源码视图：Markdown 原文与语法着色](assets/readme/zh/source.webp)

*源码视图：看到的始终是 Markdown 原文，语法保留颜色。*

## 为什么不同

- **文件属于你**：文档就是磁盘上的 `.md` 文件，没有账户、云端项目或私有数据库。
- **没有遥测**：不登录也能使用全部功能，应用不收集使用数据。
- **HTML 默认惰性**：原始 HTML 默认按文本显示；开启严格清洗后，只保留安全的结构标签。
- **单实例转发**：双击文件或运行 `marksi note.md`，会交给已经打开的窗口，而不是再开一份副本。
- **导出是可选项**：独立 HTML、PNG、打印/PDF；需要时再用本机 Pandoc 导出 DOCX、EPUB 等格式。

## 功能

- **写作**：源码、实时预览、阅读视图；专注、打字机、只读模式；自动配对、智能标点、
  Emoji 补全、查找替换，支持中文输入法组合输入。
- **Markdown**：CommonMark/GFM、表格、任务列表、脚注、front matter、提示块、
  KaTeX 数学公式、Mermaid 图表与代码高亮。
- **工作区**：文件夹、大纲、快速打开、全文搜索；重命名、复制、移动、删除；
  保留编码与换行符，保留可恢复的历史快照。
- **图片**：插入、拖放、粘贴；文档相对路径；灯箱预览；宽度与高度调整，
  包含/覆盖适应模式。
- **导出**：独立 HTML（含配置档）、PNG、系统打印/PDF；可选 Pandoc；
  复制为 Markdown、HTML 或纯文本。
- **界面**：简体中文、繁體中文、英文；浅色、深色、柔和棕褐、高对比度；
  本地 CSS 主题、快捷键、多窗口、界面缩放与 GitHub 更新检查。

完整功能与实现状态见 [docs/features.md](docs/features.md)。

## 安装

从 [GitHub Releases](https://github.com/fuzhengqu/marksi/releases/latest) 下载最新版本。
每个 `v*` 标签都会自动构建并发布 Windows 与 Linux 安装包。

**Windows**

- 推荐 `MarkSI_<版本>_x64-setup.exe`：单个文件，内置简体中文、繁體中文和英文
  安装界面，按系统语言自动选择。
- `MarkSI_<版本>_x64.msi` 面向企业部署，安装同一套应用。
- 安装到 `Program Files\MarkSI`，需要管理员权限。0.70 起按机器安装；
  更早的 per-user 安装会在首次安装 0.70+ 时自动迁移。

**Linux**

- `.deb`（Debian/Ubuntu）、`.rpm`（Fedora/RHEL）、`.AppImage`（通用）。
- Flatpak 由 CI 构建，元数据在 [`flatpak/`](flatpak/)。

安装包未签名，Windows 可能显示 SmartScreen 提示。每个 Release 附带
`SHA256SUMS.txt` 和第三方声明，可在安装前自行校验。

运行环境：Windows 11（WebView2），或 Linux（WebKitGTK 4.1）。

## 从源码运行

需要 Node.js 22.12+、npm 和 Rust stable。Windows 还需要 Visual Studio 2022
Build Tools 的“使用 C++ 的桌面开发”工作负载与 Windows SDK；Linux 需要 Tauri
的常用依赖。

```bash
npm install
npm run tauri:dev
```

发布构建：

```bash
npm run tauri:build
```

安装后也可以从命令行打开文件：

```bash
marksi path\to\note.md
```

## 安全

请通过 [GitHub Security Advisories](https://github.com/fuzhengqu/marksi/security/advisories/new)
私下报告问题，不要在公开 issue 中披露敏感细节。见 [SECURITY.md](SECURITY.md)。

## 贡献

欢迎 issue 和 pull request。较大的改动请先开 issue 讨论；提交前请阅读
[CONTRIBUTING.md](CONTRIBUTING.md)。

## 许可证

MIT。见 [LICENSE](LICENSE) 与 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)。
