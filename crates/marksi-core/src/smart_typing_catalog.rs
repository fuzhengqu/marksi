#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlashCommand {
    pub id: &'static str,
    pub label_en: &'static str,
    pub label_zh: &'static str,
    pub keywords: &'static str,
    pub insert: &'static str,
    pub caret_back_bytes: usize,
}

pub const SLASH_COMMANDS: &[SlashCommand] = &[
    SlashCommand {
        id: "h1",
        label_en: "Heading 1",
        label_zh: "一级标题",
        keywords: "h1 heading title 标题",
        insert: "# ",
        caret_back_bytes: 0,
    },
    SlashCommand {
        id: "h2",
        label_en: "Heading 2",
        label_zh: "二级标题",
        keywords: "h2 heading 标题",
        insert: "## ",
        caret_back_bytes: 0,
    },
    SlashCommand {
        id: "h3",
        label_en: "Heading 3",
        label_zh: "三级标题",
        keywords: "h3 heading 标题",
        insert: "### ",
        caret_back_bytes: 0,
    },
    SlashCommand {
        id: "h4",
        label_en: "Heading 4",
        label_zh: "四级标题",
        keywords: "h4 heading 标题",
        insert: "#### ",
        caret_back_bytes: 0,
    },
    SlashCommand {
        id: "table",
        label_en: "Table (3×3)",
        label_zh: "表格 (3×3)",
        keywords: "table grid 表格",
        insert: "| Col 1 | Col 2 | Col 3 |\n| --- | --- | --- |\n|  |  |  |\n|  |  |  |\n",
        caret_back_bytes: 0,
    },
    SlashCommand {
        id: "task",
        label_en: "Task List",
        label_zh: "任务列表",
        keywords: "todo task checkbox 任务",
        insert: "- [ ] ",
        caret_back_bytes: 0,
    },
    SlashCommand {
        id: "code",
        label_en: "Code Block",
        label_zh: "代码块",
        keywords: "code fence 代码",
        insert: "```rust\n\n```",
        caret_back_bytes: 4,
    },
    SlashCommand {
        id: "math",
        label_en: "Math Block",
        label_zh: "数学公式块",
        keywords: "math latex formula katex 公式",
        insert: "$$\n\n$$",
        caret_back_bytes: 3,
    },
    SlashCommand {
        id: "mermaid",
        label_en: "Mermaid Flowchart",
        label_zh: "Mermaid 流程图",
        keywords: "mermaid diagram flowchart 图表 流程",
        insert: "```mermaid\nflowchart LR\n    A[Start] --> B[End]\n```",
        caret_back_bytes: 4,
    },
    SlashCommand {
        id: "sequence",
        label_en: "Mermaid Sequence",
        label_zh: "Mermaid 时序图",
        keywords: "mermaid sequence 时序图",
        insert: "```mermaid\nsequenceDiagram\n    Alice->>Bob: Hello\n```",
        caret_back_bytes: 4,
    },
    SlashCommand {
        id: "note",
        label_en: "Callout · Note",
        label_zh: "提示块 · 笔记",
        keywords: "callout alert note 提示",
        insert: "> [!NOTE]\n> ",
        caret_back_bytes: 0,
    },
    SlashCommand {
        id: "tip",
        label_en: "Callout · Tip",
        label_zh: "提示块 · 技巧",
        keywords: "callout alert tip 技巧",
        insert: "> [!TIP]\n> ",
        caret_back_bytes: 0,
    },
    SlashCommand {
        id: "warning",
        label_en: "Callout · Warning",
        label_zh: "提示块 · 警告",
        keywords: "callout alert warning 警告",
        insert: "> [!WARNING]\n> ",
        caret_back_bytes: 0,
    },
    SlashCommand {
        id: "image",
        label_en: "Image",
        label_zh: "图片",
        keywords: "image img photo 图片",
        insert: "![]()",
        caret_back_bytes: 1,
    },
    SlashCommand {
        id: "quote",
        label_en: "Blockquote",
        label_zh: "引用块",
        keywords: "quote blockquote 引用",
        insert: "> ",
        caret_back_bytes: 0,
    },
    SlashCommand {
        id: "divider",
        label_en: "Horizontal Rule",
        label_zh: "分割线",
        keywords: "hr divider line 分割线",
        insert: "\n---\n",
        caret_back_bytes: 0,
    },
    SlashCommand {
        id: "toc",
        label_en: "Table of Contents",
        label_zh: "目录 [TOC]",
        keywords: "toc contents 目录",
        insert: "[TOC]\n",
        caret_back_bytes: 0,
    },
];

pub const EMOJI_SHORTCODES: &[(&str, &str)] = &[
    ("smile", "😄"),
    ("grin", "😁"),
    ("joy", "😂"),
    ("wink", "😉"),
    ("thinking", "🤔"),
    ("sunglasses", "😎"),
    ("thumbsup", "👍"),
    ("+1", "👍"),
    ("clap", "👏"),
    ("fire", "🔥"),
    ("rocket", "🚀"),
    ("sparkles", "✨"),
    ("star", "⭐"),
    ("heart", "❤️"),
    ("check", "✅"),
    ("white_check_mark", "✅"),
    ("x", "❌"),
    ("warning", "⚠️"),
    ("bulb", "💡"),
    ("memo", "📝"),
    ("book", "📖"),
    ("link", "🔗"),
    ("lock", "🔒"),
    ("bug", "🐛"),
    ("wrench", "🔧"),
    ("tada", "🎉"),
    ("eyes", "👀"),
    ("coffee", "☕"),
    ("zap", "⚡"),
    ("art", "🎨"),
];

pub fn filter_slash_commands(query: &str) -> Vec<&'static SlashCommand> {
    let q = query.trim().to_lowercase();
    SLASH_COMMANDS
        .iter()
        .filter(|cmd| {
            q.is_empty()
                || cmd.id.contains(&q)
                || cmd.label_en.to_lowercase().contains(&q)
                || cmd.label_zh.contains(&q)
                || cmd.keywords.to_lowercase().contains(&q)
        })
        .collect()
}

pub fn filter_emojis(query: &str) -> Vec<(&'static str, &'static str)> {
    let q = query.trim().to_lowercase();
    EMOJI_SHORTCODES
        .iter()
        .copied()
        .filter(|(alias, _)| q.is_empty() || alias.contains(&q))
        .take(10)
        .collect()
}
