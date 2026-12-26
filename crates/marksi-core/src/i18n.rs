use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Language {
    #[serde(rename = "zh-Hans", alias = "zh-CN")]
    ZhHans,
    #[serde(rename = "zh-Hant", alias = "zh-TW")]
    ZhHant,
    #[serde(rename = "en")]
    En,
}

impl Language {
    pub fn code(self) -> &'static str {
        match self {
            Self::ZhHans => "zh-Hans",
            Self::ZhHant => "zh-Hant",
            Self::En => "en",
        }
    }

    pub fn display_label(self) -> &'static str {
        match self {
            Self::ZhHans => "简体中文",
            Self::ZhHant => "繁體中文",
            Self::En => "English",
        }
    }

    pub fn untitled_filename(self) -> &'static str {
        match self {
            Self::ZhHans | Self::ZhHant => "未命名.md",
            Self::En => "Untitled.md",
        }
    }

    pub fn from_system_locale() -> Self {
        let raw = std::env::var("LC_ALL")
            .or_else(|_| std::env::var("LANG"))
            .unwrap_or_else(|_| "zh-Hans".to_string())
            .to_lowercase();
        if raw.starts_with("en") {
            Self::En
        } else if raw.contains("tw") || raw.contains("hk") || raw.contains("hant") {
            Self::ZhHant
        } else {
            Self::ZhHans
        }
    }
}

/// Looks up a UI string in `zh-Hans`, `zh-Hant`, or `en` (falling back
/// `zh-Hant -> zh-Hans -> English source`).
pub fn tr(lang: Language, key: &str) -> String {
    match lang {
        Language::En => key.to_string(),
        Language::ZhHans => lookup_zh_hans(key).unwrap_or(key).to_string(),
        Language::ZhHant => lookup_zh_hant(key)
            .or_else(|| lookup_zh_hans(key))
            .unwrap_or(key)
            .to_string(),
    }
}

pub fn tr_fmt(lang: Language, key: &str, args: &[(&str, &str)]) -> String {
    let mut text = tr(lang, key);
    for (name, value) in args {
        text = text.replace(&format!("{{{name}}}"), value);
    }
    text
}

fn lookup_zh_hans(key: &str) -> Option<&'static str> {
    Some(match key {
        "File" => "文件",
        "Edit" => "编辑",
        "Format" => "格式",
        "View" => "视图",
        "Help" => "帮助",
        "Files" => "文件",
        "Outline" => "大纲",
        "Search" => "搜索",
        "Knowledge" => "知识库",
        "Gallery" => "图库",
        "Source" => "源码",
        "Live preview" => "实时预览",
        "Reading" => "阅读",
        "Split view" => "分屏对照",
        "Command palette" => "命令面板",
        "New document" => "新建文档",
        "New note" => "新建笔记",
        "New folder" => "新建文件夹",
        "New window" => "新建窗口",
        "Open file…" => "打开文件…",
        "Open folder…" => "打开文件夹…",
        "Quick open…" => "快速打开…",
        "Save" => "保存",
        "Save as…" => "另存为…",
        "Export…" => "导出…",
        "Export HTML" => "导出 HTML",
        "Export PDF" => "导出原生 PDF",
        "Export PNG" => "导出长图 PNG",
        "Pandoc export…" => "Pandoc 导出…",
        "Pandoc import…" => "Pandoc 导入…",
        "Local history…" => "本地历史…",
        "Reopen with encoding…" => "按编码重新打开…",
        "Preferences…" => "偏好设置…",
        "About MarkSI" => "关于 MarkSI",
        "Check for updates" => "检查更新",
        "Quit MarkSI" => "退出 MarkSI",
        "Bold" => "粗体",
        "Italic" => "斜体",
        "Strikethrough" => "删除线",
        "Highlight" => "高亮",
        "Inline code" => "行内代码",
        "Inline math" => "行内公式",
        "Link" => "链接",
        "WikiLink" => "双向链接",
        "Image…" => "插入图片…",
        "Focus mode" => "专注模式",
        "Typewriter mode" => "打字机模式",
        "Read-only mode" => "只读模式",
        "Read only" => "只读",
        "Toggle sidebar" => "切换侧边栏",
        "Backlinks" => "反向链接",
        "Linked mentions" => "已链接提及",
        "Unlinked mentions" => "未链接提及",
        "Tag tree" => "标签树",
        "All images" => "全部图片",
        "In document" => "当前文档",
        "Orphan images" => "未引用孤立图",
        "Clean up orphans" => "清理孤立图片到回收站",
        "Insert image" => "插入到光标处",
        "Move to Recycle Bin" => "移入回收站",
        "Rename" => "重命名",
        "Duplicate" => "创建副本",
        "Move to folder…" => "移动到文件夹…",
        "Pin to sidebar" => "固定到侧边栏",
        "Unpin from sidebar" => "取消固定",
        "Pinned" => "已固定",
        "Recent files" => "最近文件",
        "Workspace" => "工作区",
        "Copy code" => "复制代码",
        "Copy source" => "复制源码",
        "Copied" => "已复制",
        "Add row" => "新增行",
        "Delete row" => "删除行",
        "Add column" => "新增列",
        "Delete column" => "删除列",
        "Align left" => "左对齐",
        "Align center" => "居中对齐",
        "Align right" => "右对齐",
        "Edit source" => "编辑源码",
        "Start writing. Markdown is all you need." => "开始写作。Markdown 足矣。",
        "This file contains characters that could not be decoded cleanly." => {
            "该文件包含无法无损解码的字符。"
        }
        "Saved {name}" => "已保存 {name}",
        "Exported {name}" => "已导出 {name}",
        "Moved {name} to Recycle Bin." => "已将 {name} 移入回收站。",
        "Selected {chars} chars · {words} words" => "已选 {chars} 字符 · {words} 字",
        "{words} words · {chars} chars · ~{min} min" => {
            "{words} 字 · {chars} 字符 · 约 {min} 分钟"
        }
        "Ln {line}, Col {col}" => "第 {line} 行，第 {col} 列",
        "Light" => "浅色",
        "Dark" => "深色",
        "Sepia" => "柔和棕褐",
        "High contrast" => "高对比度",
        "System" => "跟随系统",
        "Unsaved changes" => "有未保存的更改",
        "No backlinks yet." => "暂无反向链接。",
        "No tags found in workspace." => "工作区中暂无标签。",
        "No images found." => "未找到图片资源。",
        "Headings appear here as you write." => "开始写作后，标题会显示在这里。",
        _ => return None,
    })
}

fn lookup_zh_hant(key: &str) -> Option<&'static str> {
    Some(match key {
        "File" => "檔案",
        "Edit" => "編輯",
        "Format" => "格式",
        "View" => "檢視",
        "Help" => "說明",
        "Files" => "檔案",
        "Outline" => "大綱",
        "Search" => "搜尋",
        "Knowledge" => "知識庫",
        "Gallery" => "圖庫",
        "Source" => "原始碼",
        "Live preview" => "即時預覽",
        "Reading" => "閱讀",
        "Split view" => "分割檢視",
        "Command palette" => "指令面板",
        "New document" => "新增文件",
        "New note" => "新增筆記",
        "New folder" => "新增資料夾",
        "New window" => "新增視窗",
        "Open file…" => "開啟檔案…",
        "Open folder…" => "開啟資料夾…",
        "Quick open…" => "快速開啟…",
        "Save" => "儲存",
        "Save as…" => "另存新檔…",
        "Export…" => "匯出…",
        "Export HTML" => "匯出 HTML",
        "Export PDF" => "匯出原生 PDF",
        "Export PNG" => "匯出長圖 PNG",
        "Local history…" => "本機歷史…",
        "Reopen with encoding…" => "以編碼重新開啟…",
        "Preferences…" => "偏好設定…",
        "About MarkSI" => "關於 MarkSI",
        "Check for updates" => "檢查更新",
        "Quit MarkSI" => "結束 MarkSI",
        "Move to Recycle Bin" => "移至資源回收筒",
        "Backlinks" => "反向連結",
        "Tag tree" => "標籤樹",
        "Orphan images" => "未引用孤立圖",
        "Start writing. Markdown is all you need." => "開始寫作。Markdown 就足夠了。",
        "This file contains characters that could not be decoded cleanly." => {
            "此檔案包含無法完整解碼的字元。"
        }
        "Saved {name}" => "已儲存 {name}",
        "Exported {name}" => "已匯出 {name}",
        _ => return None,
    })
}
