use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use ttf_parser::{Face, GlyphId};

use crate::pdf_font_subset::{extract_face, face_tables, subset_ttf};

/// A TrueType (glyf) font subset prepared for embedding as a PDF
/// Type0/CIDFontType2 font with Identity-H encoding.
pub(crate) struct EmbeddedFont {
    pub data: Vec<u8>,
    pub ascender: f32,
    pub descender: f32,
    pub cap_height: f32,
    pub bbox: [f32; 4],
    cid_by_char: BTreeMap<char, u16>,
    chars_by_cid: Vec<char>,
    cid_to_gid: Vec<u16>,
    widths: Vec<f32>,
}

impl EmbeddedFont {
    pub(crate) fn load(chars: &BTreeSet<char>) -> Option<Self> {
        let paths = candidate_paths();
        Self::load_from_paths(chars, &paths)
    }

    pub(crate) fn load_from_paths(chars: &BTreeSet<char>, paths: &[PathBuf]) -> Option<Self> {
        let mut wanted: BTreeSet<char> =
            chars.iter().copied().filter(|c| !c.is_control()).collect();
        wanted.insert(' ');
        wanted.insert('?');
        if !wanted.iter().any(|c| !c.is_ascii()) {
            return None;
        }
        let mut best: Option<(PathBuf, u32, usize)> = None;
        let target = wanted.len();
        'outer: for path in paths {
            let Ok(data) = fs::read(path) else {
                continue;
            };
            for index in 0..face_count(&data) {
                let Ok(face) = Face::parse(&data, index) else {
                    continue;
                };
                if face.tables().glyf.is_none() || face.units_per_em() == 0 {
                    continue;
                }
                let mut covered = 0usize;
                let mut non_ascii = 0usize;
                for ch in &wanted {
                    if face.glyph_index(*ch).is_some_and(|g| g.0 != 0) {
                        covered += 1;
                        if !ch.is_ascii() {
                            non_ascii += 1;
                        }
                    }
                }
                if non_ascii == 0 {
                    continue;
                }
                if covered == target {
                    best = Some((path.clone(), index, covered));
                    break 'outer;
                }
                if best.as_ref().is_none_or(|(_, _, b)| covered > *b) {
                    best = Some((path.clone(), index, covered));
                }
            }
        }
        let (path, index, _) = best?;
        let data = fs::read(&path).ok()?;
        build_embedded(data, index, &wanted)
    }

    /// Encodes text as big-endian 2-byte CIDs for Identity-H content streams.
    pub(crate) fn encode(&self, text: &str) -> Vec<u8> {
        let space = self.cid_by_char.get(&' ').copied().unwrap_or(0);
        let question = self.cid_by_char.get(&'?').copied().unwrap_or(0);
        let mut out = Vec::with_capacity(text.len() * 2);
        for ch in text.chars() {
            let ch = if ch == '\t' { ' ' } else { ch };
            if ch == '\n' || ch == '\r' {
                continue;
            }
            let cid = self.cid_by_char.get(&ch).copied().unwrap_or_else(|| {
                if ch.is_whitespace() {
                    space
                } else {
                    question
                }
            });
            out.extend_from_slice(&cid.to_be_bytes());
        }
        out
    }

    pub(crate) fn chars_by_cid(&self) -> &[char] {
        &self.chars_by_cid
    }

    pub(crate) fn cid_to_gid(&self) -> &[u16] {
        &self.cid_to_gid
    }

    pub(crate) fn widths(&self) -> &[f32] {
        &self.widths
    }
}

fn build_embedded(data: Vec<u8>, face_index: u32, wanted: &BTreeSet<char>) -> Option<EmbeddedFont> {
    let face = Face::parse(&data, face_index).ok()?;
    let upem = face.units_per_em() as f32;
    if upem <= 0.0 || wanted.len() > u16::MAX as usize - 1 {
        return None;
    }
    let scale = 1000.0 / upem;
    let space_gid = face.glyph_index(' ').map_or(0, |g| g.0);
    let question_gid = face.glyph_index('?').map_or(0, |g| g.0);
    let mut cid_by_char = BTreeMap::new();
    let mut chars_by_cid = Vec::new();
    let mut cid_to_gid = vec![0u16];
    let mut widths = Vec::new();
    let mut used_gids = Vec::new();
    for ch in wanted {
        let gid = face
            .glyph_index(*ch)
            .map(|g| g.0)
            .filter(|&g| g != 0)
            .unwrap_or_else(|| {
                if ch.is_whitespace() {
                    space_gid
                } else {
                    question_gid
                }
            });
        let advance = if gid != 0 {
            face.glyph_hor_advance(GlyphId(gid)).unwrap_or(upem as u16)
        } else {
            (upem as u16) / 2
        };
        let cid = u16::try_from(chars_by_cid.len() + 1).ok()?;
        cid_by_char.insert(*ch, cid);
        chars_by_cid.push(*ch);
        cid_to_gid.push(gid);
        widths.push(advance as f32 * scale);
        used_gids.push(gid);
    }
    let rect = face.global_bounding_box();
    let bbox = [
        rect.x_min as f32 * scale,
        rect.y_min as f32 * scale,
        rect.x_max as f32 * scale,
        rect.y_max as f32 * scale,
    ];
    let ascender = face.ascender() as f32 * scale;
    let descender = -(face.descender() as f32 * scale).abs();
    let cap_height = face
        .capital_height()
        .map(|h| h as f32 * scale)
        .filter(|h| *h > 0.0)
        .unwrap_or(ascender * 0.7);
    let num_glyphs = face.number_of_glyphs();
    let tables = face_tables(&data, face_index)?;
    let was_ttc = data.starts_with(b"ttcf");
    let subset = subset_ttf(&tables, &used_gids).filter(|bytes| validate_face(bytes, num_glyphs));
    let data = match subset {
        Some(bytes) => bytes,
        None => match extract_face(&tables).filter(|bytes| validate_face(bytes, num_glyphs)) {
            Some(bytes) => bytes,
            None => data,
        },
    };
    if was_ttc && data.starts_with(b"ttcf") {
        return None;
    }
    Some(EmbeddedFont {
        data,
        ascender,
        descender,
        cap_height,
        bbox,
        cid_by_char,
        chars_by_cid,
        cid_to_gid,
        widths,
    })
}

fn validate_face(data: &[u8], num_glyphs: u16) -> bool {
    Face::parse(data, 0).is_ok_and(|face| face.number_of_glyphs() == num_glyphs)
}

fn face_count(data: &[u8]) -> u32 {
    if data.starts_with(b"ttcf") {
        be_u32(data, 8).map_or(1, |n| n.clamp(1, 8))
    } else {
        1
    }
}

fn candidate_paths() -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    if let Some(path) = std::env::var_os("MARKSI_PDF_CJK_FONT") {
        push_candidate(&mut out, &mut seen, PathBuf::from(path));
    }
    if cfg!(target_os = "windows") {
        let windir = std::env::var_os("WINDIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
        let fonts = windir.join("Fonts");
        for name in [
            "msyh.ttc",
            "Deng.ttf",
            "simhei.ttf",
            "msyhbd.ttc",
            "simsun.ttc",
            "NotoSansSC-VF.ttf",
            "msjh.ttc",
            "NotoSerifSC-VF.ttf",
            "mingliub.ttc",
            "msgothic.ttc",
            "YuGothM.ttc",
            "malgun.ttf",
            "arial.ttf",
        ] {
            push_candidate(&mut out, &mut seen, fonts.join(name));
        }
        let mut scanned = Vec::new();
        scan_font_dir(&fonts, 1, &mut scanned);
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            let user_fonts = PathBuf::from(local).join(r"Microsoft\Windows\Fonts");
            for name in ["msyh.ttc", "Deng.ttf", "simhei.ttf"] {
                push_candidate(&mut out, &mut seen, user_fonts.join(name));
            }
            scan_font_dir(&user_fonts, 1, &mut scanned);
        }
        sort_scanned(&mut scanned);
        for path in scanned {
            push_candidate(&mut out, &mut seen, path);
        }
    } else {
        for path in [
            "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
            "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc",
            "/usr/share/fonts/wqy-microhei/wqy-microhei.ttc",
            "/usr/share/fonts/wqy-zenhei/wqy-zenhei.ttc",
            "/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf",
            "/usr/share/fonts/truetype/arphic/uming.ttc",
            "/usr/share/fonts/truetype/arphic/ukai.ttc",
            "/usr/share/fonts/truetype/noto/NotoSansSC-Regular.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        ] {
            push_candidate(&mut out, &mut seen, PathBuf::from(path));
        }
        let mut roots = vec![
            PathBuf::from("/usr/share/fonts"),
            PathBuf::from("/usr/local/share/fonts"),
        ];
        if let Some(home) = std::env::var_os("HOME") {
            let home = PathBuf::from(home);
            roots.push(home.join(".local/share/fonts"));
            roots.push(home.join(".fonts"));
        }
        let mut scanned = Vec::new();
        for root in roots {
            scan_font_dir(&root, 5, &mut scanned);
        }
        sort_scanned(&mut scanned);
        for path in scanned {
            push_candidate(&mut out, &mut seen, path);
        }
    }
    out
}

fn push_candidate(out: &mut Vec<PathBuf>, seen: &mut BTreeSet<PathBuf>, path: PathBuf) {
    if path.is_file() && seen.insert(path.clone()) {
        out.push(path);
    }
}

fn sort_scanned(scanned: &mut Vec<PathBuf>) {
    scanned.sort_by(|a, b| {
        candidate_rank(a)
            .cmp(&candidate_rank(b))
            .then_with(|| a.cmp(b))
    });
    scanned.truncate(80);
}

fn candidate_rank(path: &Path) -> u8 {
    let lower = path
        .file_name()
        .map(|n| n.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    if lower.contains("bold") || lower.contains("bd.") || lower.ends_with("bd.ttc") {
        3
    } else if lower.contains("light") || lower.contains("sl.") {
        2
    } else {
        1
    }
}

fn scan_font_dir(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth == 0 || out.len() >= 160 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut subdirs = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            subdirs.push(path);
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
        let ext_ok = name.ends_with(".ttf") || name.ends_with(".ttc");
        let keyword = [
            "noto",
            "sourcehan",
            "wqy",
            "wenquanyi",
            "droid",
            "simsun",
            "simhei",
            "msyh",
            "yahei",
            "deng",
            "ming",
            "jheng",
            "gothic",
            "malgun",
            "unifont",
            "arphic",
            "uming",
            "ukai",
            "cjk",
            "han",
            "heiti",
            "song",
        ]
        .iter()
        .any(|k| name.contains(k));
        if ext_ok && keyword && path.is_file() {
            out.push(path);
        }
    }
    for sub in subdirs {
        scan_font_dir(&sub, depth - 1, out);
    }
}

fn be_u32(data: &[u8], offset: usize) -> Option<u32> {
    let bytes = data.get(offset..offset.checked_add(4)?)?;
    Some(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}
