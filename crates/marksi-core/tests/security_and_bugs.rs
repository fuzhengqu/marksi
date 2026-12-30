use std::fs;
use std::io::Cursor;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::path::Path;

use marksi_core::custom_themes::import_safe_legacy_css_tokens;
use marksi_core::document::{
    read_document, read_document_with_encoding, write_document, DocumentBuffer, LineEnding,
    Selection,
};
use marksi_core::gallery::{rename_gallery_asset, scan_workspace_gallery};
use marksi_core::history::ActiveDocumentRegistry;
use marksi_core::knowledge::KnowledgeIndex;
use marksi_core::security::{
    generate_csprng_token, is_private_ip, is_unc_or_device_path, read_bounded_line,
    sniff_safe_image_mime, validate_local_asset_path, validate_remote_url, TrustedToolsConfig,
};
use marksi_core::smart_typing::{
    apply_format_command, apply_typed_char, detect_completion_trigger, CompletionTrigger,
    FormatCommand,
};
use marksi_core::table_model::{parse_tables, ColumnAlign};
use marksi_core::workspace::{create_workspace_file, create_workspace_folder, search_workspace};

#[test]
fn blocks_unc_smb_and_device_paths_including_encoded_variants() {
    let blocked = [
        r"\\10.0.0.1\share\leak.png",
        "//10.0.0.1/share/leak.png",
        r"\\?\UNC\attacker\share\a.png",
        r"\\.\PhysicalDrive0",
        "file://attacker/share/a.png",
        "file:////attacker/share/a.png",
        "%5c%5cattacker%5cshare%5ca.png",
        "%255c%255cattacker%255cshare%255ca.png",
        r"/\attacker\share\a.png",
    ];
    for sample in blocked {
        assert!(
            is_unc_or_device_path(sample),
            "expected UNC/device block for {sample}"
        );
    }
    assert!(!is_unc_or_device_path("./assets/photo.png"));
    assert!(!is_unc_or_device_path("assets/diagram.svg"));
    assert!(!is_unc_or_device_path("file:///C:/notes/image.png"));
}

#[test]
fn enforces_local_asset_containment_within_workspace_or_doc_root() {
    let ws = tempfile::tempdir().expect("ws");
    let outside = tempfile::tempdir().expect("outside");
    let inside_img = ws.path().join("assets").join("ok.png");
    fs::create_dir_all(inside_img.parent().unwrap()).expect("mkdir");
    fs::write(&inside_img, b"\x89PNG\r\n\x1a\n").expect("write inside");

    let secret_file = outside.path().join("secret.png");
    fs::write(&secret_file, b"\x89PNG\r\n\x1a\n").expect("write outside");

    // Allowed relative path inside workspace.
    let ok = validate_local_asset_path("assets/ok.png", Some(ws.path()), Some(ws.path()), None);
    assert!(ok.is_ok(), "expected inside image to be allowed: {ok:?}");

    // Blocked out-of-workspace absolute path.
    let blocked_abs = validate_local_asset_path(
        &secret_file.to_string_lossy(),
        Some(ws.path()),
        Some(ws.path()),
        None,
    );
    assert!(
        blocked_abs.is_err(),
        "outside absolute path must be blocked"
    );

    // Blocked traversal escaping workspace.
    let blocked_trav =
        validate_local_asset_path("../../secret.png", Some(ws.path()), Some(ws.path()), None);
    assert!(
        blocked_trav.is_err(),
        "traversal outside workspace must fail"
    );

    // Blocked UNC path even before filesystem lookup.
    let blocked_unc = validate_local_asset_path(
        r"\\192.168.1.9\share\x.png",
        Some(ws.path()),
        Some(ws.path()),
        None,
    );
    assert!(blocked_unc.is_err(), "UNC path must be rejected");

    // Blocked when no root is provided.
    let no_root = validate_local_asset_path(&inside_img.to_string_lossy(), None, None, None);
    assert!(
        no_root.is_err(),
        "reading local asset without root must fail"
    );
}

#[test]
fn custom_css_importer_neutralizes_hex_escapes_and_import_url() {
    let malicious_css = r#"
        @\69mport url("https://evil.example/exfil.css");
        body { background: \75rl(https://evil.example/track.png); }
        --bg: #14161a;
        --accent: expression(alert(1));
        --fg: #e6e8ec;
    "#;
    let palette = import_safe_legacy_css_tokens(Path::new("evil.css"), malicious_css)
        .expect("extract safe hex tokens only");
    assert_eq!(palette.bg, "#14161a");
    assert_eq!(palette.fg, "#e6e8ec");
    assert!(palette.dark);
    // Unsafe expression value ignored and replaced by safe hex default.
    assert!(palette.accent.starts_with('#'));
}

#[test]
fn csprng_token_and_bounded_line_reader_defeat_dos() {
    let t1 = generate_csprng_token().expect("token 1");
    let t2 = generate_csprng_token().expect("token 2");
    assert_eq!(t1.len(), 64);
    assert_eq!(t2.len(), 64);
    assert_ne!(t1, t2);
    assert!(t1.chars().all(|c| c.is_ascii_hexdigit()));

    let mut short = Cursor::new(b"{\"ok\":true}\n".as_slice());
    assert_eq!(
        read_bounded_line(&mut short, 128).unwrap(),
        "{\"ok\":true}\n"
    );

    let oversized = vec![b'A'; 10_000];
    let mut attack = Cursor::new(oversized.as_slice());
    assert!(read_bounded_line(&mut attack, 8192).is_err());
}

#[test]
fn ssrf_ip_and_magic_byte_mime_checks_reject_attacks() {
    let priv_ips = [
        IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)),
        IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1)),
        IpAddr::V4(Ipv4Addr::new(172, 16, 0, 1)),
        IpAddr::V4(Ipv4Addr::new(192, 168, 1, 1)),
        IpAddr::V4(Ipv4Addr::new(169, 254, 169, 254)),
        IpAddr::V4(Ipv4Addr::new(100, 64, 0, 1)),
        IpAddr::V6(Ipv6Addr::LOCALHOST),
        IpAddr::V6("fc00::1".parse().unwrap()),
        IpAddr::V6("fe80::1".parse().unwrap()),
        IpAddr::V6("::ffff:127.0.0.1".parse().unwrap()),
        IpAddr::V6("::ffff:169.254.169.254".parse().unwrap()),
    ];
    for ip in priv_ips {
        assert!(is_private_ip(ip), "expected private IP block for {ip}");
    }
    assert!(!is_private_ip(IpAddr::V4(Ipv4Addr::new(93, 184, 216, 34))));

    assert!(validate_remote_url("http://localhost/a.png").is_err());
    assert!(validate_remote_url("http://169.254.169.254/latest").is_err());
    assert!(validate_remote_url("https://user:pass@example.com/a.png").is_err());
    assert!(validate_remote_url("file:///etc/passwd").is_err());
    assert!(validate_remote_url("https://example.com/img.png").is_ok());

    // Magic-byte MIME verification.
    assert_eq!(
        sniff_safe_image_mime(b"\x89PNG\r\n\x1a\n1234"),
        Some("image/png")
    );
    assert_eq!(
        sniff_safe_image_mime(b"\xFF\xD8\xFF\xE0"),
        Some("image/jpeg")
    );
    assert_eq!(
        sniff_safe_image_mime(
            b"<svg xmlns='http://www.w3.org/2000/svg'><rect width='10' height='10'/></svg>"
        ),
        Some("image/svg+xml")
    );
    assert_eq!(
        sniff_safe_image_mime(b"<html><script>alert(1)</script></html>"),
        None
    );
    assert_eq!(
        sniff_safe_image_mime(b"<svg><script>alert(1)</script></svg>"),
        None
    );
    assert_eq!(sniff_safe_image_mime(b"<svg onload='alert(1)'/>"), None);
    assert_eq!(sniff_safe_image_mime(b"<svg><foreignObject/></svg>"), None);
    assert_eq!(
        sniff_safe_image_mime(b"<svg><image href='https://evil.example/x.png'/></svg>"),
        None
    );
}

#[test]
fn trusted_tools_blocks_shells_and_round_trips() {
    assert!(TrustedToolsConfig::validate_command("cmd.exe", &[]).is_err());
    assert!(
        TrustedToolsConfig::validate_command("C:\\Windows\\System32\\powershell.exe", &[]).is_err()
    );
    assert!(TrustedToolsConfig::validate_command(
        "C:/Windows/System32/WindowsPowerShell/v1.0/powershell.exe",
        &[],
    )
    .is_err());
    assert!(TrustedToolsConfig::validate_command("C:\\Windows\\System32\\cmd.exe.", &[]).is_err());
    assert!(TrustedToolsConfig::validate_command("/bin/sh", &[]).is_err());
    assert!(TrustedToolsConfig::validate_command("/bin/bash/", &[]).is_err());
    assert!(TrustedToolsConfig::validate_command(r"\\attacker\share\tool.exe", &[]).is_err());
    assert!(TrustedToolsConfig::validate_command("pandoc", &["bad\narg".into()]).is_err());
    assert!(TrustedToolsConfig::validate_command("pandoc", &["--standalone".into()]).is_ok());

    let dir = tempfile::tempdir().expect("tempdir");
    let cfg_path = dir.path().join("trusted-tools.json");
    let cfg = TrustedToolsConfig {
        pandoc_path: "pandoc".to_string(),
        custom_export_program: "wkhtmltopdf".to_string(),
        custom_export_args: "{input}\noutput.pdf".to_string(),
    };
    cfg.save_to(&cfg_path).expect("save");
    assert_eq!(TrustedToolsConfig::load_from(&cfg_path), cfg);
}

#[test]
fn unicode_case_insensitive_search_never_panics_and_creates_folders() {
    let dir = tempfile::tempdir().expect("tempdir");
    create_workspace_folder(dir.path(), "", "notes").expect("create folder");
    let created = create_workspace_file(
        dir.path(),
        "notes",
        "unicode.md",
        "İİ中文 MarkSI\nẞ test marksi\nKelvin 中文 MARKSI\n",
    )
    .expect("create note");
    assert_eq!(created.name, "unicode.md");

    let hits = search_workspace(dir.path(), "marksi", false, None).expect("search");
    assert_eq!(hits.len(), 3);
    assert_eq!(hits[0].line, 1);
    assert_eq!(hits[0].column, 6);
    assert_eq!(hits[1].line, 2);
    assert_eq!(hits[2].line, 3);
}

#[test]
fn chinese_smart_quotes_multi_cursor_and_completion_triggers() {
    let mut buf = DocumentBuffer::from_str("他说");
    buf.set_selection(Selection::caret("他说".len()));
    apply_typed_char(&mut buf, '"', false, true, false);
    assert_eq!(buf.text(), "他说“");
    buf.insert_at_all_cursors("你好");
    apply_typed_char(&mut buf, '"', false, true, false);
    assert_eq!(buf.text(), "他说“你好”");

    let mut code_buf = DocumentBuffer::from_str("alpha\n```\ncode\n```\nbeta");
    let a_end = "alpha".len();
    let code_start = "alpha\n```\n".len();
    let beta_start = "alpha\n```\ncode\n```\n".len();
    code_buf.set_selections([
        Selection {
            anchor: 0,
            head: a_end,
        },
        Selection {
            anchor: code_start,
            head: code_start + 4,
        },
        Selection {
            anchor: beta_start,
            head: beta_start + 4,
        },
    ]);
    apply_format_command(&mut code_buf, FormatCommand::Bold);
    assert_eq!(code_buf.text(), "**alpha**\n```\ncode\n```\n**beta**");

    assert!(matches!(
        detect_completion_trigger("/tab", 4),
        Some(CompletionTrigger::Slash { query, .. }) if query == "tab"
    ));
    assert!(matches!(
        detect_completion_trigger("See [[Arch", 10),
        Some(CompletionTrigger::WikiLink { query, .. }) if query == "Arch"
    ));
    assert!(matches!(
        detect_completion_trigger("Note #rust/gpui", 15),
        Some(CompletionTrigger::Tag { query, .. }) if query == "rust/gpui"
    ));
    assert!(matches!(
        detect_completion_trigger("Hi :roc", 7),
        Some(CompletionTrigger::Emoji { query, .. }) if query == "roc"
    ));
}

#[test]
fn round_trips_encodings_rope_utf16_tables_knowledge_and_gallery() {
    let dir = tempfile::tempdir().expect("tempdir");

    // 1. GB18030 + UTF-16LE BOM + CRLF round-trip.
    let gb_path = dir.path().join("gb.md");
    write_document(
        &gb_path,
        "# 中文\n内容\n",
        "GB18030",
        LineEnding::Crlf,
        false,
    )
    .expect("write gb18030");
    let loaded = read_document_with_encoding(&gb_path, "gb18030").expect("read gb18030");
    assert_eq!(loaded.content, "# 中文\n内容\n");
    assert_eq!(loaded.line_ending, LineEnding::Crlf);

    let u16_path = dir.path().join("u16.md");
    write_document(&u16_path, "hello", "UTF-16LE", LineEnding::Lf, true).expect("write u16");
    let loaded_u16 = read_document(&u16_path).expect("read u16");
    assert_eq!(loaded_u16.encoding, "UTF-16LE");
    assert!(loaded_u16.has_bom);

    // 2. Rope UTF-16 IME offsets & multi-cursor undo/redo.
    let mut buf = DocumentBuffer::from_str("你好 world\n你好 rust");
    assert_eq!(buf.byte_to_utf16("你好 ".len()), 3);
    assert_eq!(buf.utf16_to_byte(3), "你好 ".len());
    buf.set_selections([Selection::caret(0), Selection::caret("你好 world\n".len())]);
    buf.insert_at_all_cursors("- ");
    assert_eq!(buf.text(), "- 你好 world\n- 你好 rust");
    assert!(buf.undo());
    assert_eq!(buf.text(), "你好 world\n你好 rust");
    assert!(buf.redo());
    assert_eq!(buf.text(), "- 你好 world\n- 你好 rust");

    // 3. Editable GFM table with CJK width alignment.
    let md_table = "| 名称 | 数值 |\n| --- | ---: |\n| 苹果 | 10 |\n";
    let mut tables = parse_tables(md_table);
    assert_eq!(tables.len(), 1);
    tables[0].set_cell(1, 0, "香蕉".into());
    tables[0].set_alignment(0, ColumnAlign::Center);
    let serialized = tables[0].to_markdown();
    assert!(serialized.contains("香蕉"));
    assert!(serialized.contains(":--:") || serialized.contains(":---:"));

    // 4. Knowledge graph + Gallery rename updating links.
    let assets = dir.path().join("assets");
    fs::create_dir_all(&assets).expect("mkdir assets");
    let png = [
        0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, b'I', b'H', b'D',
        b'R', 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F,
        0x15, 0xC4, 0x89, 0x00, 0x00, 0x00, 0x0A, b'I', b'D', b'A', b'T', 0x78, 0x9C, 0x63, 0x00,
        0x01, 0x00, 0x00, 0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, b'I',
        b'E', b'N', b'D', 0xAE, 0x42, 0x60, 0x82,
    ];
    let used_img = assets.join("hero.png");
    let orphan_img = assets.join("orphan.png");
    fs::write(&used_img, png).expect("write hero");
    fs::write(&orphan_img, png).expect("write orphan");

    let note_a = dir.path().join("Alpha.md");
    let note_b = dir.path().join("Beta.md");
    fs::write(
        &note_a,
        "# Alpha\n\nSee [[Beta]] and ![hero](assets/hero.png) #proj/rust\n",
    )
    .expect("write alpha");
    fs::write(&note_b, "# Beta\n\nMentions Alpha without link #proj/ui\n").expect("write beta");

    let idx = KnowledgeIndex::build(dir.path()).expect("build knowledge index");
    assert!(idx.resolve_wikilink("Beta").is_some());
    assert!(idx.tag_tree.contains_key("proj"));

    let items = scan_workspace_gallery(dir.path()).expect("scan gallery");
    assert_eq!(items.iter().filter(|i| i.is_orphan()).count(), 1);
    let (_, updated) = rename_gallery_asset(dir.path(), &used_img, "banner.png").expect("rename");
    assert_eq!(updated, 1);
    assert!(fs::read_to_string(&note_a).unwrap().contains("banner.png"));
}

#[test]
fn global_active_document_registry_blocks_duplicate_acquires() {
    let path = format!("/tmp/marksi-global-registry-{}.md", std::process::id());
    let registry = ActiveDocumentRegistry::global();
    assert!(registry.try_acquire(&path));
    assert!(
        !ActiveDocumentRegistry::global().try_acquire(&path),
        "a second window must not acquire the same canonical path"
    );
    assert!(ActiveDocumentRegistry::global().is_open(&path));
    ActiveDocumentRegistry::global().release(&path);
    assert!(!ActiveDocumentRegistry::global().is_open(&path));
}
