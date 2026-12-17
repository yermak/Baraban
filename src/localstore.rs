//! Best-effort reader for the old window's saved lists (Chromium localStorage,
//! a LevelDB folder). Any problem gives None, never an error.
//! ponytail: scans raw record bytes; misses values split across 32 KB log blocks
//! or inside compressed table files. A real LevelDB reader fixes that if needed.

use std::path::Path;

const ORIGIN: &[u8] = b"_http://127.0.0.1:47615";

/// (players, maps) as the newline-separated text the old form kept.
pub fn read(dir: &Path) -> (Option<String>, Option<String>) {
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "log" || x == "ldb"))
        .collect();
    // LevelDB numbers files in write order; later wins.
    files.sort_by_key(|p| p.file_stem().and_then(|s| s.to_str()).and_then(|s| s.parse::<u64>().ok()).unwrap_or(0));
    let data: Vec<u8> = files.iter().filter_map(|p| std::fs::read(p).ok()).flatten().collect();
    (latest(&data, "baraban_players"), latest(&data, "baraban_maps"))
}

fn latest(data: &[u8], key: &str) -> Option<String> {
    let mut needle = ORIGIN.to_vec();
    needle.extend_from_slice(b"\x00\x01");
    needle.extend_from_slice(key.as_bytes());
    let mut found = None;
    let mut i = 0;
    while let Some(off) = find(&data[i..], &needle) {
        let pos = i + off;
        i = pos + 1;
        // WriteBatch record: tag (1 = put), varint key length, key, varint value length, value.
        if pos < 2 || data[pos - 2] != 1 || data[pos - 1] as usize != needle.len() {
            continue;
        }
        let mut at = pos + needle.len();
        let Some(len) = varint(data, &mut at) else { continue };
        let Some(val) = data.get(at..at + len) else { continue };
        found = decode(val);
    }
    found
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

fn varint(data: &[u8], at: &mut usize) -> Option<usize> {
    let mut v = 0usize;
    for shift in (0..35).step_by(7) {
        let b = *data.get(*at)?;
        *at += 1;
        v |= ((b & 0x7f) as usize) << shift;
        if b < 0x80 {
            return Some(v);
        }
    }
    None
}

/// First byte: 1 = Latin-1, 0 = UTF-16LE.
fn decode(val: &[u8]) -> Option<String> {
    match val.split_first()? {
        (1, rest) => Some(rest.iter().map(|&b| b as char).collect()),
        (0, rest) if rest.len() % 2 == 0 => {
            String::from_utf16(&rest.chunks(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>()).ok()
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn picks_last_put() {
        let mut d = Vec::new();
        for v in ["\x01old", "\x01Storm\nHarrier"] {
            d.push(1);
            d.push((super::ORIGIN.len() + 2 + 15) as u8);
            d.extend_from_slice(super::ORIGIN);
            d.extend_from_slice(b"\x00\x01baraban_players");
            d.push(v.len() as u8);
            d.extend_from_slice(v.as_bytes());
        }
        assert_eq!(super::latest(&d, "baraban_players").as_deref(), Some("Storm\nHarrier"));
        assert_eq!(super::decode(&[0, b'A', 0, 0x16, 0x04]).as_deref(), Some("AЖ"));
    }
}
