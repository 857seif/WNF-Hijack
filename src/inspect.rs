pub fn civil(days: i64) -> (i64, u32, u32) {
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

pub fn filetime(ft: u64) -> Option<String> {
    let secs = (ft / 10_000_000) as i64 - 11_644_473_600;
    let (y, m, d) = civil(secs.div_euclid(86400));
    if !(1990..=2100).contains(&y) {
        return None;
    }
    let t = secs.rem_euclid(86400);
    Some(format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02} UTC", y, m, d, t / 3600, t % 3600 / 60, t % 60))
}

pub fn guid(b: &[u8]) -> Option<String> {
    if b.len() != 16 {
        return None;
    }
    let d1 = u32::from_le_bytes(b[0..4].try_into().ok()?);
    let d2 = u16::from_le_bytes(b[4..6].try_into().ok()?);
    let d3 = u16::from_le_bytes(b[6..8].try_into().ok()?);
    Some(format!(
        "{{{:08X}-{:04X}-{:04X}-{:02X}{:02X}-{}}}",
        d1,
        d2,
        d3,
        b[8],
        b[9],
        b[10..16].iter().map(|x| format!("{:02X}", x)).collect::<String>()
    ))
}

fn printable(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| (c >= ' ' && c < '\u{250}' && c != '\u{7F}') || c == '\n')
}

pub fn interpret(b: &[u8]) -> Vec<(String, String)> {
    let mut r = Vec::new();
    if b.is_empty() {
        return r;
    }
    r.push(("Length".into(), format!("{} bytes", b.len())));
    r.push(("Hex".into(), b.iter().map(|x| format!("{:02X}", x)).collect::<Vec<_>>().join(" ")));
    if b.len() >= 2 {
        let v = u16::from_le_bytes([b[0], b[1]]);
        r.push(("u16 little-endian".into(), format!("{} (0x{:04X})", v, v)));
    }
    if b.len() >= 4 {
        let v = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
        r.push(("u32 little-endian".into(), format!("{} (0x{:08X})", v, v)));
        r.push(("i32 little-endian".into(), (v as i32).to_string()));
    }
    if b.len() >= 8 {
        let v = u64::from_le_bytes(b[0..8].try_into().unwrap());
        r.push(("u64 little-endian".into(), format!("{} (0x{:016X})", v, v)));
        r.push(("FILETIME".into(), filetime(v).unwrap_or_else(|| "not a plausible date".into())));
    }
    if let Some(g) = guid(b) {
        r.push(("GUID".into(), g));
    }
    let a = String::from_utf8_lossy(b).to_string();
    if printable(&a) && !a.contains('\u{FFFD}') {
        r.push(("UTF-8 text".into(), a));
    }
    if b.len() % 2 == 0 {
        let u: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        let s = String::from_utf16_lossy(&u);
        let s = s.trim_end_matches('\0').to_string();
        if printable(&s) && !s.contains('\u{FFFD}') {
            r.push(("UTF-16 text".into(), s));
        }
    }
    r
}

fn b64_val(c: u8) -> Option<u8> {
    match c {
        b'A'..=b'Z' => Some(c - b'A'),
        b'a'..=b'z' => Some(c - b'a' + 26),
        b'0'..=b'9' => Some(c - b'0' + 52),
        b'+' | b'-' => Some(62),
        b'/' | b'_' => Some(63),
        _ => None,
    }
}

pub fn base64_decode(s: &str) -> Option<Vec<u8>> {
    let t: Vec<u8> = s.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if t.is_empty() {
        return Some(Vec::new());
    }
    if t.len() % 4 != 0 {
        return None;
    }
    let n = t.len();
    let mut out = Vec::new();
    for (i, ch) in t.chunks(4).enumerate() {
        let last = (i + 1) * 4 == n;
        let mut vals = [0u8; 4];
        let mut pad = 0;
        for (j, &c) in ch.iter().enumerate() {
            if c == b'=' {
                if !last || j < 2 {
                    return None;
                }
                pad += 1;
            } else {
                if pad > 0 {
                    return None;
                }
                vals[j] = b64_val(c)?;
            }
        }
        let x = (vals[0] as u32) << 18 | (vals[1] as u32) << 12 | (vals[2] as u32) << 6 | vals[3] as u32;
        out.push((x >> 16) as u8);
        if pad < 2 {
            out.push((x >> 8) as u8);
        }
        if pad < 1 {
            out.push(x as u8);
        }
    }
    Some(out)
}

pub fn base64_encode(b: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for ch in b.chunks(3) {
        let x = (ch[0] as u32) << 16
            | (*ch.get(1).unwrap_or(&0) as u32) << 8
            | (*ch.get(2).unwrap_or(&0) as u32);
        out.push(T[(x >> 18) as usize & 63] as char);
        out.push(T[(x >> 12) as usize & 63] as char);
        out.push(if ch.len() > 1 { T[(x >> 6) as usize & 63] as char } else { '=' });
        out.push(if ch.len() > 2 { T[x as usize & 63] as char } else { '=' });
    }
    out
}

pub fn entropy(b: &[u8]) -> f64 {
    if b.is_empty() {
        return 0.0;
    }
    let mut freq = [0usize; 256];
    for x in b {
        freq[*x as usize] += 1;
    }
    let n = b.len() as f64;
    freq.iter()
        .filter(|c| **c > 0)
        .map(|c| {
            let p = *c as f64 / n;
            -p * p.log2()
        })
        .sum()
}

pub fn parse_bytes(s: &str) -> Option<Vec<u8>> {
    let t: String = s
        .replace("0x", "")
        .chars()
        .filter(|c| !c.is_whitespace() && *c != ',' && *c != '-' && *c != ':')
        .collect();
    if t.is_empty() || t.len() % 2 != 0 {
        return None;
    }
    (0..t.len()).step_by(2).map(|i| u8::from_str_radix(&t[i..i + 2], 16).ok()).collect()
}

pub fn distinct(b: &[u8]) -> usize {
    let mut seen = [false; 256];
    for x in b {
        seen[*x as usize] = true;
    }
    seen.iter().filter(|x| **x).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoch() {
        assert_eq!(civil(0), (1970, 1, 1));
        assert_eq!(filetime(132_000_000_000_000_000).as_deref(), Some("2019-04-17 18:40:00 UTC"));
    }

    #[test]
    fn guid_format() {
        let b = [0x33, 0x22, 0x11, 0x00, 0x55, 0x44, 0x77, 0x66, 0x88, 0x99, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF];
        assert_eq!(guid(&b).as_deref(), Some("{00112233-4455-6677-8899-AABBCCDDEEFF}"));
    }

    #[test]
    fn bytes() {
        assert_eq!(parse_bytes("01 02 0A").unwrap(), vec![1, 2, 10]);
        assert!(parse_bytes("1").is_none());
        assert!(parse_bytes("zz").is_none());
    }

    #[test]
    fn text() {
        let r = interpret(b"h\0i\0");
        assert!(r.iter().any(|(k, v)| k == "UTF-16 text" && v == "hi"));
    }

    #[test]
    fn base64_roundtrip() {
        assert_eq!(base64_decode("SGVsbG8A/xA="), Some(b"Hello\x00\xff\x10".to_vec()));
        assert_eq!(base64_encode(b"Hello\x00\xff\x10"), "SGVsbG8A/xA=");
        assert_eq!(base64_decode("QQ=="), Some(vec![0x41]));
        assert_eq!(base64_encode(&[0x41]), "QQ==");
        assert_eq!(base64_decode("SGVsbG8"), None);
        assert_eq!(base64_decode("S=VsbG8A"), None);
        for b in [&b""[..], &b"abc"[..], &b"hello world"[..]] {
            assert_eq!(base64_decode(&base64_encode(b)).as_deref(), Some(b));
        }
    }

    #[test]
    fn shift_bits_work() {
        assert_eq!(shift_bits(&[0x01, 0x00], 1, true), vec![0x02, 0x00]);
        assert_eq!(shift_bits(&[0x80, 0x01], 1, true), vec![0x00, 0x02]);
        assert_eq!(shift_bits(&[0x02, 0x00], 1, false), vec![0x01, 0x00]);
        assert_eq!(shift_bits(&[0x00, 0x80], 1, false), vec![0x00, 0x40]);
        assert_eq!(shift_bits(&[0xAA], 4, true), vec![0xA0]);
        assert_eq!(shift_bits(&[], 3, true), Vec::<u8>::new());
    }

    #[test]
    fn entropy_bounds() {
        assert_eq!(entropy(&[]), 0.0);
        assert_eq!(entropy(&[7, 7, 7, 7]), 0.0);
        let e = entropy(&[0, 1, 2, 3]);
        assert!((e - 2.0).abs() < 1e-9);
        assert_eq!(distinct(&[0, 0, 5, 5, 9]), 3);
    }
}

pub fn shift_bits(b: &[u8], n: u8, left: bool) -> Vec<u8> {
    let n = n % 8;
    if b.is_empty() || n == 0 {
        return b.to_vec();
    }
    let mut out = vec![0u8; b.len()];
    if left {
        for i in 0..b.len() {
            let lo = if i + 1 < b.len() { b[i + 1] >> (8 - n) } else { 0 };
            out[i] = (b[i] << n) | lo;
        }
    } else {
        for i in 0..b.len() {
            let hi = if i > 0 { b[i - 1] << (8 - n) } else { 0 };
            out[i] = (b[i] >> n) | hi;
        }
    }
    out
}
