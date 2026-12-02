pub struct Hive {
    buf: Vec<u8>,
    root: usize,
}

pub struct Value {
    pub name: String,
    pub kind: u32,
    pub size: usize,
    pub data: Vec<u8>,
}

pub struct Found {
    pub path: String,
    pub lifetime: u8,
    pub values: Vec<Value>,
}

fn u16_at(b: &[u8], o: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(o..o + 2)?.try_into().ok()?))
}

fn u32_at(b: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(o..o + 4)?.try_into().ok()?))
}

fn decode_name(raw: &[u8], ascii: bool) -> String {
    if ascii {
        raw.iter().map(|b| *b as char).collect()
    } else {
        let u: Vec<u16> = raw.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        String::from_utf16_lossy(&u)
    }
}

impl Hive {
    pub fn open(buf: Vec<u8>) -> Result<Hive, String> {
        if buf.len() < 0x1020 || &buf[0..4] != b"regf" {
            return Err("Not a registry hive (missing regf signature)".into());
        }
        let root = u32_at(&buf, 0x24).ok_or("Bad header")? as usize;
        let h = Hive { buf, root };
        if h.cell(root).is_none() {
            return Err("Root cell is outside the file".into());
        }
        Ok(h)
    }

    pub fn info(&self) -> Vec<(String, String)> {
        let b = &self.buf;
        let mut r = Vec::new();
        if let (Some(a), Some(c)) = (u32_at(b, 0x14), u32_at(b, 0x18)) {
            r.push(("Format version".to_string(), format!("{}.{}", a, c)));
        }
        if let (Some(lo), Some(hi)) = (u32_at(b, 0x0C), u32_at(b, 0x10)) {
            let ft = (hi as u64) << 32 | lo as u64;
            r.push(("Last written".to_string(), crate::inspect::filetime(ft).unwrap_or_else(|| "unknown".into())));
        }
        if let Some(n) = b.get(0x30..0x70) {
            let u: Vec<u16> = n.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|c| *c != 0).collect();
            let s = String::from_utf16_lossy(&u);
            if !s.is_empty() {
                r.push(("Internal file name".to_string(), s));
            }
        }
        r.push(("File size".to_string(), format!("{} bytes", b.len())));
        r
    }

    fn cell(&self, off: usize) -> Option<&[u8]> {
        let abs = 0x1000usize.checked_add(off)?;
        let size = i32::from_le_bytes(self.buf.get(abs..abs + 4)?.try_into().ok()?);
        let len = size.unsigned_abs() as usize;
        if len < 8 {
            return None;
        }
        self.buf.get(abs + 4..abs.checked_add(len)?)
    }

    fn key_name(&self, nk: &[u8]) -> Option<String> {
        let flags = u16_at(nk, 2)?;
        let n = u16_at(nk, 0x48)? as usize;
        Some(decode_name(nk.get(0x4C..0x4C + n)?, flags & 0x20 != 0))
    }

    fn subkey_offsets(&self, list_off: usize, depth: u32, out: &mut Vec<usize>) {
        if depth > 4 {
            return;
        }
        let Some(c) = self.cell(list_off) else { return };
        let Some(n) = u16_at(c, 2) else { return };
        let n = n as usize;
        match c.get(0..2) {
            Some(b"lf") | Some(b"lh") => {
                for i in 0..n {
                    if let Some(o) = u32_at(c, 4 + i * 8) {
                        out.push(o as usize);
                    }
                }
            }
            Some(b"li") => {
                for i in 0..n {
                    if let Some(o) = u32_at(c, 4 + i * 4) {
                        out.push(o as usize);
                    }
                }
            }
            Some(b"ri") => {
                for i in 0..n {
                    if let Some(o) = u32_at(c, 4 + i * 4) {
                        self.subkey_offsets(o as usize, depth + 1, out);
                    }
                }
            }
            _ => {}
        }
    }

    fn subkeys(&self, nk_off: usize) -> Vec<(String, usize)> {
        let mut res = Vec::new();
        let Some(nk) = self.cell(nk_off) else { return res };
        if nk.get(0..2) != Some(b"nk") {
            return res;
        }
        let count = u32_at(nk, 0x14).unwrap_or(0);
        let list = u32_at(nk, 0x1C).unwrap_or(u32::MAX);
        if count == 0 || list == u32::MAX {
            return res;
        }
        let mut offs = Vec::new();
        self.subkey_offsets(list as usize, 0, &mut offs);
        for o in offs {
            if let Some(c) = self.cell(o) {
                if c.get(0..2) == Some(b"nk") {
                    if let Some(n) = self.key_name(c) {
                        res.push((n, o));
                    }
                }
            }
        }
        res
    }

    fn find(&self, start: usize, path: &str) -> Option<usize> {
        let mut cur = start;
        for part in path.split('\\').filter(|p| !p.is_empty()) {
            let (_, o) = self.subkeys(cur).into_iter().find(|(n, _)| n.eq_ignore_ascii_case(part))?;
            cur = o;
        }
        Some(cur)
    }

    fn big_data(&self, db: &[u8], size: usize) -> Vec<u8> {
        let mut out = Vec::new();
        let n = u16_at(db, 2).unwrap_or(0) as usize;
        let Some(list) = u32_at(db, 4).and_then(|o| self.cell(o as usize)) else { return out };
        for i in 0..n.min(4096) {
            let Some(so) = u32_at(list, i * 4) else { break };
            let Some(seg) = self.cell(so as usize) else { break };
            let take = seg.len().min(16344).min(size.saturating_sub(out.len()));
            out.extend_from_slice(&seg[..take]);
            if out.len() >= size {
                break;
            }
        }
        out
    }

    fn values(&self, nk_off: usize) -> Vec<Value> {
        let mut res = Vec::new();
        let Some(nk) = self.cell(nk_off) else { return res };
        let count = u32_at(nk, 0x24).unwrap_or(0) as usize;
        let list = u32_at(nk, 0x28).unwrap_or(u32::MAX);
        if count == 0 || list == u32::MAX {
            return res;
        }
        let Some(lc) = self.cell(list as usize) else { return res };
        for i in 0..count.min(100_000) {
            let Some(vo) = u32_at(lc, i * 4) else { break };
            let Some(vk) = self.cell(vo as usize) else { continue };
            if vk.get(0..2) != Some(b"vk") {
                continue;
            }
            let nlen = u16_at(vk, 2).unwrap_or(0) as usize;
            let size_raw = u32_at(vk, 4).unwrap_or(0);
            let doff = u32_at(vk, 8).unwrap_or(0);
            let kind = u32_at(vk, 0xC).unwrap_or(0);
            let flags = u16_at(vk, 0x10).unwrap_or(0);
            let name = vk.get(0x14..0x14 + nlen).map(|r| decode_name(r, flags & 1 != 0)).unwrap_or_default();
            let inline = size_raw & 0x8000_0000 != 0;
            let size = (size_raw & 0x7FFF_FFFF) as usize;
            let data = if inline {
                doff.to_le_bytes().get(..size.min(4)).map(|s| s.to_vec()).unwrap_or_default()
            } else if size == 0 {
                Vec::new()
            } else {
                match self.cell(doff as usize) {
                    Some(c) if c.get(0..2) == Some(b"db") => self.big_data(c, size),
                    Some(c) => c.get(..size.min(c.len())).map(|s| s.to_vec()).unwrap_or_default(),
                    None => Vec::new(),
                }
            };
            res.push(Value { name, kind, size, data });
        }
        res
    }

    pub fn browse(&self, path: &str) -> Option<(Vec<String>, Vec<Value>)> {
        let o = self.find(self.root, path)?;
        let mut subs: Vec<String> = self.subkeys(o).into_iter().map(|x| x.0).collect();
        subs.sort_by_key(|s| s.to_lowercase());
        Some((subs, self.values(o)))
    }

    pub fn root_name(&self) -> String {
        self.cell(self.root).and_then(|c| self.key_name(c)).unwrap_or_default()
    }

    pub fn count_keys(&self) -> usize {
        fn walk(h: &Hive, o: usize, depth: u32, n: &mut usize) {
            if depth > 64 || *n > 5_000_000 {
                return;
            }
            *n += 1;
            for (_, c) in h.subkeys(o) {
                walk(h, c, depth + 1, n);
            }
        }
        let mut n = 0;
        walk(self, self.root, 0, &mut n);
        n
    }

    pub fn all_paths(&self) -> Vec<String> {
        fn walk(h: &Hive, o: usize, prefix: &str, depth: u32, out: &mut Vec<String>) {
            if depth > 64 || out.len() > 5_000_000 {
                return;
            }
            for (name, c) in h.subkeys(o) {
                let p = if prefix.is_empty() { name } else { format!("{}\\{}", prefix, name) };
                out.push(p.clone());
                walk(h, c, &p, depth + 1, out);
            }
        }
        let mut out = Vec::new();
        walk(self, self.root, "", 0, &mut out);
        out
    }

    pub fn scan(&self) -> Vec<Found> {
        let mut out = Vec::new();
        let paths: [(&str, u8); 7] = [
            ("ControlSet001\\Control\\Notifications", 0),
            ("ControlSet002\\Control\\Notifications", 0),
            ("Control\\Notifications", 0),
            ("Microsoft\\Windows NT\\CurrentVersion\\Notifications", 1),
            ("Microsoft\\Windows NT\\CurrentVersion\\VolatileNotifications", 2),
            ("Notifications", 0),
            ("VolatileNotifications", 2),
        ];
        for (p, life) in paths {
            if let Some(o) = self.find(self.root, p) {
                out.push(Found { path: p.to_string(), lifetime: life, values: self.values(o) });
            }
        }
        out
    }
}

pub fn diff_detail(a: &[Found], b: &[Found]) -> Vec<(String, String, &'static str, String)> {
    let flat = |f: &[Found]| -> std::collections::BTreeMap<(String, String), Vec<u8>> {
        let mut m = std::collections::BTreeMap::new();
        for k in f {
            for v in &k.values {
                m.insert((k.path.clone(), v.name.clone()), v.data.clone());
            }
        }
        m
    };
    let (ma, mb) = (flat(a), flat(b));
    let mut out = Vec::new();
    for (k, v) in &ma {
        match mb.get(k) {
            None => out.push((k.0.clone(), k.1.clone(), "removed", String::new())),
            Some(w) if w != v => out.push((k.0.clone(), k.1.clone(), "changed", format!("{} -> {} bytes", v.len(), w.len()))),
            _ => {}
        }
    }
    for k in mb.keys() {
        if !ma.contains_key(k) {
            out.push((k.0.clone(), k.1.clone(), "added", String::new()));
        }
    }
    out
}

pub fn utf16_text(b: &[u8]) -> String {
    let u: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|c| *c != 0).collect();
    String::from_utf16_lossy(&u)
}

pub fn multi_text(b: &[u8]) -> String {
    let u: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    String::from_utf16_lossy(&u)
        .split('\0')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" | ")
}

pub fn kind_name(k: u32) -> &'static str {
    match k {
        0 => "REG_NONE",
        1 => "REG_SZ",
        2 => "REG_EXPAND_SZ",
        3 => "REG_BINARY",
        4 => "REG_DWORD",
        7 => "REG_MULTI_SZ",
        11 => "REG_QWORD",
        _ => "OTHER",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cell(data: Vec<u8>) -> Vec<u8> {
        let mut len = data.len() + 4;
        len = (len + 7) & !7;
        let mut c = (-(len as i32)).to_le_bytes().to_vec();
        c.extend(data);
        c.resize(len, 0);
        c
    }

    fn nk(name: &str, subs: u32, sub_list: u32, vals: u32, val_list: u32) -> Vec<u8> {
        let mut d = vec![0u8; 0x4C];
        d[0..2].copy_from_slice(b"nk");
        d[2..4].copy_from_slice(&0x20u16.to_le_bytes());
        d[0x14..0x18].copy_from_slice(&subs.to_le_bytes());
        d[0x1C..0x20].copy_from_slice(&sub_list.to_le_bytes());
        d[0x24..0x28].copy_from_slice(&vals.to_le_bytes());
        d[0x28..0x2C].copy_from_slice(&val_list.to_le_bytes());
        d[0x48..0x4A].copy_from_slice(&(name.len() as u16).to_le_bytes());
        d.extend(name.as_bytes());
        cell(d)
    }

    fn vk(name: &str, data_off: u32, size: u32) -> Vec<u8> {
        let mut d = vec![0u8; 0x14];
        d[0..2].copy_from_slice(b"vk");
        d[2..4].copy_from_slice(&(name.len() as u16).to_le_bytes());
        d[4..8].copy_from_slice(&size.to_le_bytes());
        d[8..12].copy_from_slice(&data_off.to_le_bytes());
        d[0xC..0x10].copy_from_slice(&3u32.to_le_bytes());
        d[0x10..0x12].copy_from_slice(&1u16.to_le_bytes());
        d.extend(name.as_bytes());
        cell(d)
    }

    fn lf(offs: &[u32]) -> Vec<u8> {
        let mut d = b"lf".to_vec();
        d.extend((offs.len() as u16).to_le_bytes());
        for o in offs {
            d.extend(o.to_le_bytes());
            d.extend([0u8; 4]);
        }
        cell(d)
    }

    fn build() -> Vec<u8> {
        let mut body: Vec<u8> = Vec::new();
        let at = |c: Vec<u8>, body: &mut Vec<u8>| {
            let o = body.len() as u32 + 0x20;
            body.extend(c);
            o
        };
        let payload = at(cell(vec![1, 2, 3, 4, 5, 6, 7, 8]), &mut body);
        let v1 = at(vk("1589012FA3BC0875", payload, 8), &mut body);
        let v2 = at(vk("ZZ", 0xAABBCCDD, 0x8000_0004), &mut body);
        let vlist = at(cell([v1.to_le_bytes(), v2.to_le_bytes()].concat()), &mut body);
        let notif = at(nk("Notifications", 0, u32::MAX, 2, vlist), &mut body);
        let control = at(nk("Control", 1, 0, 0, u32::MAX), &mut body);
        let cs = at(nk("ControlSet001", 1, 0, 0, u32::MAX), &mut body);
        let root = at(nk("ROOT", 1, 0, 0, u32::MAX), &mut body);
        let l_n = at(lf(&[notif]), &mut body);
        let l_c = at(lf(&[control]), &mut body);
        let l_cs = at(lf(&[cs]), &mut body);
        let patch = |body: &mut Vec<u8>, key: u32, list: u32| {
            let p = key as usize - 0x20 + 4 + 0x1C;
            body[p..p + 4].copy_from_slice(&list.to_le_bytes());
        };
        patch(&mut body, control, l_n);
        patch(&mut body, cs, l_c);
        patch(&mut body, root, l_cs);
        let mut file = vec![0u8; 0x1000];
        file[0..4].copy_from_slice(b"regf");
        file[0x24..0x28].copy_from_slice(&root.to_le_bytes());
        let mut hbin = vec![0u8; 0x20];
        hbin[0..4].copy_from_slice(b"hbin");
        file.extend(hbin);
        file.extend(body);
        file
    }

    #[test]
    #[ignore]
    fn write_demo() {
        if let Ok(p) = std::env::var("WNFLENS_DEMO") {
            std::fs::write(p, build()).unwrap();
        }
    }

    #[test]
    fn synthetic_hive() {
        let h = Hive::open(build()).unwrap();
        let found = h.scan();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].path, "ControlSet001\\Control\\Notifications");
        assert_eq!(found[0].values.len(), 2);
        assert_eq!(found[0].values[0].name, "1589012FA3BC0875");
        assert_eq!(found[0].values[0].data, vec![1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(found[0].values[1].data, vec![0xDD, 0xCC, 0xBB, 0xAA]);
    }

    #[test]
    #[ignore]
    fn real_hive() {
        let p = std::env::var("WNFLENS_REAL").unwrap();
        let h = Hive::open(std::fs::read(p).unwrap()).unwrap();
        let (subs, _) = h.browse("").unwrap();
        println!("root {} subs {:?} total keys {}", h.root_name(), subs, h.count_keys());
        assert!(!subs.is_empty());
        assert!(h.count_keys() > 5);
        let (_, big) = h.browse("big-data-test").unwrap();
        for v in &big {
            assert_eq!(v.data.len(), v.size, "{}", v.name);
        }
        let (_, dt) = h.browse("data-test").unwrap();
        let sz = dt.iter().find(|v| v.name == "reg-sz").unwrap();
        assert_eq!(sz.kind, 1);
        assert_eq!(sz.data.len(), 16);
        for s in &subs {
            let (ss, vv) = h.browse(s).unwrap();
            println!("{} -> {} subkeys, {} values", s, ss.len(), vv.len());
            for v in vv.iter().filter(|v| v.size > 16000 || v.name.starts_with("reg-sz")).take(3) {
                println!("   {} type {} size {} data {}", v.name, v.kind, v.size, v.data.len());
            }
        }
    }

    #[test]
    fn diff_hives() {
        let val = |n: &str, d: &[u8]| Value { name: n.into(), kind: 3, size: d.len(), data: d.to_vec() };
        let a = vec![Found { path: "K".into(), lifetime: 0, values: vec![val("A", &[1]), val("B", &[2]), val("C", &[3])] }];
        let b = vec![Found { path: "K".into(), lifetime: 0, values: vec![val("A", &[1]), val("B", &[9]), val("D", &[4])] }];
        let d = diff_detail(&a, &b);
        assert!(d.contains(&("K".into(), "B".into(), "changed", "1 -> 1 bytes".to_string())));
        assert!(d.iter().any(|x| x.1 == "C" && x.2 == "removed"));
        assert!(d.iter().any(|x| x.1 == "D" && x.2 == "added"));
        assert_eq!(d.len(), 3);
    }

    #[test]
    fn mutated_hives_never_panic() {
        let base = build();
        let mut seed: u64 = 0x1234_5678_9ABC_DEF1;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        for _ in 0..4000 {
            let mut b = base.clone();
            for _ in 0..(1 + next() % 8) {
                let i = 0x1000 + (next() as usize % (b.len() - 0x1000));
                b[i] = next() as u8;
            }
            if next() % 4 == 0 {
                b[0x24..0x28].copy_from_slice(&(next() as u32).to_le_bytes());
            }
            if let Ok(h) = Hive::open(b) {
                let _ = h.scan();
                let _ = h.info();
                let _ = h.count_keys();
                let _ = h.browse("");
                let _ = h.browse("ControlSet001\\Control");
            }
        }
    }

    #[test]
    fn rejects_garbage() {
        assert!(Hive::open(vec![0u8; 8192]).is_err());
        assert!(Hive::open(b"regf".to_vec()).is_err());
    }
}
