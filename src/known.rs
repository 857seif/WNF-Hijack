pub struct Known {
    pub name: &'static str,
    pub value: u64,
    pub source: &'static str,
}

pub const KNOWN: &[Known] = &[Known {
    name: "WNF_BOOT_DIRTY_SHUTDOWN",
    value: 0x1589012fa3bc0875,
    source: "Viala and Ionescu, Black Hat USA 2018, The Windows Notification Facility",
}];

pub fn lookup(v: u64) -> Option<&'static Known> {
    KNOWN.iter().find(|k| k.value == v)
}

pub fn parse_names_file(text: &str) -> Vec<(String, u64)> {
    text.lines()
        .filter_map(|l| {
            let l = l.trim();
            if l.is_empty() || l.starts_with('#') {
                return None;
            }
            let mut it = l.splitn(2, |c: char| c == ',' || c == '\t' || c == ' ');
            let a = it.next()?.trim();
            let b = it.next()?.trim();
            if let Some(v) = crate::wnf::parse_hex(a) {
                Some((b.to_string(), v))
            } else {
                crate::wnf::parse_hex(b).map(|v| (a.to_string(), v))
            }
        })
        .collect()
}
