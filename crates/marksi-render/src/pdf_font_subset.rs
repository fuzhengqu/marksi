use std::collections::BTreeMap;

pub(crate) fn face_tables(data: &[u8], face_index: u32) -> Option<Vec<([u8; 4], &[u8])>> {
    let base = if data.starts_with(b"ttcf") {
        let count = be_u32(data, 8)? as usize;
        if face_index as usize >= count {
            return None;
        }
        be_u32(data, 12 + face_index as usize * 4)? as usize
    } else {
        0
    };
    let num_tables = be_u16(data, base.checked_add(4)?)? as usize;
    if num_tables == 0 || num_tables > 256 {
        return None;
    }
    let mut out = Vec::with_capacity(num_tables);
    for i in 0..num_tables {
        let rec = base + 12 + i * 16;
        let tag = [
            *data.get(rec)?,
            *data.get(rec + 1)?,
            *data.get(rec + 2)?,
            *data.get(rec + 3)?,
        ];
        let offset = be_u32(data, rec + 8)? as usize;
        let length = be_u32(data, rec + 12)? as usize;
        let slice = data.get(offset..offset.checked_add(length)?)?;
        out.push((tag, slice));
    }
    Some(out)
}

fn find_table<'a>(tables: &[([u8; 4], &'a [u8])], tag: &[u8; 4]) -> Option<&'a [u8]> {
    tables.iter().find(|(t, _)| t == tag).map(|(_, data)| *data)
}

pub(crate) fn subset_ttf(tables: &[([u8; 4], &[u8])], used_gids: &[u16]) -> Option<Vec<u8>> {
    let head = find_table(tables, b"head")?;
    let maxp = find_table(tables, b"maxp")?;
    let loca = find_table(tables, b"loca")?;
    let glyf = find_table(tables, b"glyf")?;
    if head.len() < 54 || maxp.len() < 6 {
        return None;
    }
    let num_glyphs = be_u16(maxp, 4)?;
    let long_loca = i16::from_be_bytes([head[50], head[51]]) == 1;
    let loca_needed = (num_glyphs as usize + 1) * if long_loca { 4 } else { 2 };
    if loca.len() < loca_needed {
        return None;
    }
    let mut needed = vec![false; num_glyphs as usize];
    let mut stack: Vec<u16> = used_gids
        .iter()
        .copied()
        .filter(|&g| (g as usize) < num_glyphs as usize)
        .collect();
    while let Some(gid) = stack.pop() {
        if needed[gid as usize] {
            continue;
        }
        needed[gid as usize] = true;
        if let Some((start, end)) = glyph_range(glyf, loca, long_loca, gid) {
            for comp in composite_components(&glyf[start..end]) {
                if (comp as usize) < num_glyphs as usize && !needed[comp as usize] {
                    stack.push(comp);
                }
            }
        }
    }
    let mut new_glyf = Vec::new();
    let mut new_loca = Vec::with_capacity((num_glyphs as usize + 1) * 4);
    new_loca.extend_from_slice(&0u32.to_be_bytes());
    for gid in 0..num_glyphs {
        if needed[gid as usize] {
            if let Some((start, end)) = glyph_range(glyf, loca, long_loca, gid) {
                new_glyf.extend_from_slice(&glyf[start..end]);
            }
            while new_glyf.len() % 4 != 0 {
                new_glyf.push(0);
            }
        }
        new_loca.extend_from_slice(&(new_glyf.len() as u32).to_be_bytes());
    }
    let mut map: BTreeMap<[u8; 4], Vec<u8>> = BTreeMap::new();
    for tag in [
        b"hhea", b"maxp", b"hmtx", b"cmap", b"name", b"OS/2", b"post", b"cvt ", b"fpgm", b"prep",
        b"gasp",
    ] {
        if let Some(data) = find_table(tables, tag) {
            map.insert(*tag, data.to_vec());
        }
    }
    if !map.contains_key(b"hhea") || !map.contains_key(b"maxp") || !map.contains_key(b"hmtx") {
        return None;
    }
    let mut new_head = head.to_vec();
    new_head[8..12].fill(0);
    new_head[50..52].copy_from_slice(&1i16.to_be_bytes());
    map.insert(*b"head", new_head);
    map.insert(*b"glyf", new_glyf);
    map.insert(*b"loca", new_loca);
    Some(build_sfnt(&map))
}

fn glyph_range(glyf: &[u8], loca: &[u8], long_loca: bool, gid: u16) -> Option<(usize, usize)> {
    let idx = gid as usize;
    let (start, end) = if long_loca {
        (
            be_u32(loca, idx * 4)? as usize,
            be_u32(loca, (idx + 1) * 4)? as usize,
        )
    } else {
        (
            be_u16(loca, idx * 2)? as usize * 2,
            be_u16(loca, (idx + 1) * 2)? as usize * 2,
        )
    };
    if start > end || end > glyf.len() {
        return None;
    }
    Some((start, end))
}

fn composite_components(glyph: &[u8]) -> Vec<u16> {
    if glyph.len() < 10 || i16::from_be_bytes([glyph[0], glyph[1]]) >= 0 {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut pos = 10usize;
    loop {
        if pos + 4 > glyph.len() {
            break;
        }
        let flags = u16::from_be_bytes([glyph[pos], glyph[pos + 1]]);
        let gid = u16::from_be_bytes([glyph[pos + 2], glyph[pos + 3]]);
        pos += 4;
        out.push(gid);
        pos += if flags & 0x0001 != 0 { 4 } else { 2 };
        if flags & 0x0008 != 0 {
            pos += 2;
        } else if flags & 0x0040 != 0 {
            pos += 4;
        } else if flags & 0x0080 != 0 {
            pos += 8;
        }
        if flags & 0x0020 == 0 || pos > glyph.len() {
            break;
        }
    }
    out
}

pub(crate) fn extract_face(tables: &[([u8; 4], &[u8])]) -> Option<Vec<u8>> {
    let mut map = BTreeMap::new();
    for (tag, data) in tables {
        let mut owned = data.to_vec();
        if tag == b"head" {
            if owned.len() < 54 {
                return None;
            }
            owned[8..12].fill(0);
        }
        map.insert(*tag, owned);
    }
    if !map.contains_key(b"head") || !map.contains_key(b"glyf") || !map.contains_key(b"loca") {
        return None;
    }
    Some(build_sfnt(&map))
}

fn build_sfnt(map: &BTreeMap<[u8; 4], Vec<u8>>) -> Vec<u8> {
    let table_count = map.len();
    if table_count == 0 || table_count > u16::MAX as usize {
        return Vec::new();
    }
    let n = table_count as u16;
    let mut power = 1u16;
    let mut entry_selector = 0u16;
    while (power as u32) * 2 <= n as u32 {
        power *= 2;
        entry_selector += 1;
    }
    let search_range = power * 16;
    let range_shift = n * 16 - search_range;
    let mut records = Vec::with_capacity(table_count);
    let mut offset = 12 + 16 * table_count;
    let mut head_offset = None;
    for (tag, data) in map {
        if tag == b"head" {
            head_offset = Some(offset);
        }
        records.push((*tag, table_checksum(data), offset as u32, data.len() as u32));
        offset += (data.len() + 3) & !3;
    }
    let mut out = Vec::with_capacity(offset);
    out.extend_from_slice(&0x0001_0000u32.to_be_bytes());
    out.extend_from_slice(&n.to_be_bytes());
    out.extend_from_slice(&search_range.to_be_bytes());
    out.extend_from_slice(&entry_selector.to_be_bytes());
    out.extend_from_slice(&range_shift.to_be_bytes());
    for (tag, checksum, off, len) in &records {
        out.extend_from_slice(tag);
        out.extend_from_slice(&checksum.to_be_bytes());
        out.extend_from_slice(&off.to_be_bytes());
        out.extend_from_slice(&len.to_be_bytes());
    }
    for data in map.values() {
        out.extend_from_slice(data);
        let pad = (4 - data.len() % 4) % 4;
        out.extend(std::iter::repeat_n(0u8, pad));
    }
    if let Some(head_off) = head_offset {
        if head_off + 12 <= out.len() {
            let sum = table_checksum(&out);
            let adjustment = 0xB1B0_AFBAu32.wrapping_sub(sum);
            out[head_off + 8..head_off + 12].copy_from_slice(&adjustment.to_be_bytes());
        }
    }
    out
}

fn table_checksum(data: &[u8]) -> u32 {
    let mut sum = 0u32;
    for chunk in data.chunks(4) {
        let mut bytes = [0u8; 4];
        bytes[..chunk.len()].copy_from_slice(chunk);
        sum = sum.wrapping_add(u32::from_be_bytes(bytes));
    }
    sum
}

fn be_u16(data: &[u8], offset: usize) -> Option<u16> {
    let bytes = data.get(offset..offset.checked_add(2)?)?;
    Some(u16::from_be_bytes([bytes[0], bytes[1]]))
}

fn be_u32(data: &[u8], offset: usize) -> Option<u32> {
    let bytes = data.get(offset..offset.checked_add(4)?)?;
    Some(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}
