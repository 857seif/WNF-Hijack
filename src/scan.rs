use crate::wnf;
use std::collections::HashMap;

pub struct Hit {
    pub offset: usize,
    pub value: u64,
    pub name: Option<String>,
}

pub fn candidate(v: u64) -> bool {
    let d = wnf::decode(v);
    if d.version != 1 || d.lifetime != 0 || d.scope > 5 || d.permanent {
        return false;
    }
    if (d.xored >> 11) & 0x1F_FFFF > 0x3FFF {
        return false;
    }
    let bytes = ((d.xored >> 32) as u32).to_le_bytes();
    let n = bytes.iter().take_while(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || **b == b'_').count();
    n >= 2
        && bytes[n..].iter().all(|b| *b == 0)
        && bytes[..n].iter().filter(|b| b.is_ascii_uppercase()).count() >= 2
}

pub fn scan(data: &[u8], names: &[(String, u64)], limit: usize) -> (Vec<Hit>, bool) {
    let map: HashMap<u64, &str> = names.iter().map(|(n, v)| (*v, n.as_str())).collect();
    let mut hits = Vec::new();
    if data.len() < 8 {
        return (hits, false);
    }
    for i in 0..=data.len() - 8 {
        let v = u64::from_le_bytes(data[i..i + 8].try_into().unwrap());
        if v == 0 {
            continue;
        }
        if let Some(n) = map.get(&v) {
            hits.push(Hit { offset: i, value: v, name: Some(n.to_string()) });
        } else if candidate(v) {
            hits.push(Hit { offset: i, value: v, name: None });
        }
        if hits.len() >= limit {
            return (hits, true);
        }
    }
    (hits, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_known_unaligned_and_candidates() {
        let mut data = vec![0u8; 5];
        data.extend(0x1589012fa3bc0875u64.to_le_bytes());
        data.extend([0u8; 3]);
        let cand = wnf::encode(1, 0, 0, false, ((u32::from_le_bytes(*b"ABCD") as u64) << 21) | 5);
        data.extend(cand.to_le_bytes());
        data.extend([0xAA; 64]);
        let names = vec![("WNF_BOOT_DIRTY_SHUTDOWN".to_string(), 0x1589012fa3bc0875u64)];
        let (hits, cut) = scan(&data, &names, 100);
        assert!(!cut);
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].offset, 5);
        assert_eq!(hits[0].name.as_deref(), Some("WNF_BOOT_DIRTY_SHUTDOWN"));
        assert_eq!(hits[1].offset, 16);
        assert!(hits[1].name.is_none());
    }

    #[test]
    #[ignore]
    fn real_file() {
        let p = std::env::var("WNFLENS_BIN").unwrap();
        let data = std::fs::read(p).unwrap();
        let t = std::time::Instant::now();
        let (hits, cut) = scan(&data, &[], 1000);
        println!("{} bytes, {} candidate hits, cut {}, {:?}", data.len(), hits.len(), cut, t.elapsed());
        for h in hits.iter().take(5) {
            println!("  0x{:X} 0x{:016X}", h.offset, h.value);
        }
    }

    #[test]
    fn zero_padded_tag() {
        assert!(candidate(0x41c6072ea3bc1875));
        assert!(candidate(0x41877c2ca3bc0875));
        assert!(!candidate(0x0F90083883483075));
    }

    #[test]
    fn plain_data_has_no_candidates() {
        let data: Vec<u8> = (0..4096u32).map(|i| (i * 31 % 251) as u8).collect();
        let (hits, _) = scan(&data, &[], 100);
        assert!(hits.is_empty());
    }
}
