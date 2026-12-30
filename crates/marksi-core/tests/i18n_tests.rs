use std::collections::HashSet;

use marksi_core::i18n::{
    all_keys, all_search_keys, detect_language, document_language, intl_locale, is_language,
    locale_entries, locale_search_entries, normalize_language, search_phrase, search_phrases, tr,
    tr_fmt, translate, untitled_name, Language, LANGUAGES,
};

fn extract_placeholders(s: &str) -> Vec<String> {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'{' {
            let start = i + 1;
            let mut end = start;
            while end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_') {
                end += 1;
            }
            if end > start && end < bytes.len() && bytes[end] == b'}' {
                out.push(s[start..end].to_string());
                i = end + 1;
                continue;
            }
        }
        i += 1;
    }
    out.sort();
    out
}

#[test]
fn i18n_three_locale_key_and_placeholder_parity() {
    let en = locale_entries(Language::En);
    let hans = locale_entries(Language::ZhHans);
    let hant = locale_entries(Language::ZhHant);

    assert_eq!(en.len(), 535);
    assert_eq!(hans.len(), en.len());
    assert_eq!(hant.len(), en.len());
    assert_eq!(all_keys().len(), 535);

    let mut seen = HashSet::new();
    for (((ek, _), (sk, sv)), (tk, tv)) in en.iter().zip(hans.iter()).zip(hant.iter()) {
        assert_eq!(ek, sk, "zh-Hans key mismatch");
        assert_eq!(ek, tk, "zh-Hant key mismatch");
        assert!(seen.insert(*ek), "duplicate i18n key: {ek}");
        assert!(!sv.is_empty(), "empty zh-Hans value for {ek}");
        assert!(!tv.is_empty(), "empty zh-Hant value for {ek}");

        let expected_ph = extract_placeholders(ek);
        assert_eq!(
            extract_placeholders(sv),
            expected_ph,
            "zh-Hans placeholder mismatch for {ek}"
        );
        assert_eq!(
            extract_placeholders(tv),
            expected_ph,
            "zh-Hant placeholder mismatch for {ek}"
        );
    }

    let en_s = locale_search_entries(Language::En);
    let hans_s = locale_search_entries(Language::ZhHans);
    let hant_s = locale_search_entries(Language::ZhHant);
    assert_eq!(en_s.len(), 17);
    assert_eq!(all_search_keys().len(), 17);
    assert_eq!(hans_s.len(), en_s.len());
    assert_eq!(hant_s.len(), en_s.len());
    for (((ek, _), (sk, sv)), (tk, tv)) in en_s.iter().zip(hans_s.iter()).zip(hant_s.iter()) {
        assert_eq!(ek, sk);
        assert_eq!(ek, tk);
        assert!(!sv.is_empty());
        assert!(!tv.is_empty());
    }
}

#[test]
fn i18n_translation_interpolation_and_search_phrases() {
    assert_eq!(tr(Language::ZhHans, "New document"), "新建文档");
    assert_eq!(tr(Language::ZhHans, "Open file"), "打开文件");
    assert_eq!(
        tr(Language::ZhHans, "Settings that do not exist"),
        "Settings that do not exist"
    );
    assert_eq!(tr(Language::ZhHant, "New document"), "新增文件");
    assert_eq!(tr(Language::ZhHant, "Open file"), "開啟檔案");
    assert_eq!(tr(Language::ZhHant, "Preferences"), "偏好設定");
    assert_eq!(tr(Language::ZhHant, "Line endings"), "換行字元");
    assert_eq!(tr(Language::ZhHant, "High contrast"), "高對比");
    assert_eq!(tr(Language::En, "New document"), "New document");
    assert_eq!(tr(Language::ZhHans, "Document information"), "文档信息");
    assert_eq!(tr(Language::ZhHant, "Document information"), "文件資訊");

    // Interpolation matches original placeholder names and does not double-interpolate.
    assert_eq!(
        tr_fmt(
            Language::ZhHans,
            "Ln {line}, Col {column}",
            &[("line", "12"), ("column", "4")]
        ),
        "第 12 行，第 4 列"
    );
    assert_eq!(
        translate(Language::En, "Saved {name}", &[("name", "notes.md")]),
        "Saved notes.md"
    );
    assert_eq!(translate(Language::En, "Saved {name}", &[]), "Saved {name}");
    assert_eq!(
        tr_fmt(
            Language::En,
            "Imported {name} with {count} embedded images.",
            &[("name", "{count}.md"), ("count", "3")]
        ),
        "Imported {count}.md with 3 embedded images."
    );

    // Search phrases parity.
    assert_eq!(search_phrases(Language::ZhHans).get("Find"), Some(&"查找"));
    assert_eq!(
        search_phrases(Language::ZhHans).get("replace all"),
        Some(&"全部替换")
    );
    assert_eq!(search_phrases(Language::ZhHant).get("Find"), Some(&"尋找"));
    assert_eq!(
        search_phrases(Language::ZhHant).get("by word"),
        Some(&"全字比對")
    );
    assert!(search_phrases(Language::En).is_empty());
    assert_eq!(search_phrase(Language::En, "Find"), "Find");
    assert_eq!(search_phrase(Language::ZhHant, "replace all"), "全部取代");
}

#[test]
fn language_metadata_normalization_and_detection() {
    assert_eq!(
        LANGUAGES,
        [Language::ZhHans, Language::ZhHant, Language::En]
    );
    assert_eq!(Language::ZhHans.display_label(), "简体中文");
    assert_eq!(Language::ZhHant.display_label(), "繁體中文");
    assert_eq!(Language::En.display_label(), "English");
    assert_eq!(intl_locale(Language::ZhHans), "zh-CN");
    assert_eq!(intl_locale(Language::ZhHant), "zh-TW");
    assert_eq!(intl_locale(Language::En), "en");
    assert_eq!(untitled_name(Language::ZhHans), "未命名.md");
    assert_eq!(untitled_name(Language::ZhHant), "未命名.md");
    assert_eq!(untitled_name(Language::En), "Untitled.md");
    assert_eq!(document_language(Language::ZhHans), "zh-Hans");
    assert!(is_language("zh-Hans"));
    assert!(is_language("zh-Hant"));
    assert!(is_language("en"));
    assert!(!is_language("zh-CN"));

    assert_eq!(normalize_language("zh-CN"), Some(Language::ZhHans));
    assert_eq!(normalize_language("zh_CN"), Some(Language::ZhHans));
    assert_eq!(normalize_language("zh-TW"), Some(Language::ZhHant));
    assert_eq!(normalize_language("zh-HK"), Some(Language::ZhHant));
    assert_eq!(normalize_language("zh-MO"), Some(Language::ZhHant));
    assert_eq!(normalize_language("zh-Hant-TW"), Some(Language::ZhHant));
    assert_eq!(normalize_language("en-US"), Some(Language::En));
    assert_eq!(normalize_language("fr"), None);
    assert_eq!(normalize_language(""), None);

    assert_eq!(detect_language(&["en-US"]), Language::En);
    assert_eq!(detect_language(&["zh-TW"]), Language::ZhHant);
    assert_eq!(detect_language(&["fr-FR", "en-GB"]), Language::En);
    assert_eq!(detect_language(&["fr-FR"]), Language::ZhHans);
    assert_eq!(detect_language::<&str>(&[]), Language::ZhHans);
}
