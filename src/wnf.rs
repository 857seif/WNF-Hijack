pub const STATE_KEY: u64 = 0x41C64E6DA3BC0074;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decoded {
    pub raw: u64,
    pub xored: u64,
    pub version: u8,
    pub lifetime: u8,
    pub scope: u8,
    pub permanent: bool,
    pub unique: u64,
}

pub fn decode(raw: u64) -> Decoded {
    let x = raw ^ STATE_KEY;
    Decoded {
        raw,
        xored: x,
        version: (x & 0xF) as u8,
        lifetime: ((x >> 4) & 0x3) as u8,
        scope: ((x >> 6) & 0xF) as u8,
        permanent: (x >> 10) & 1 == 1,
        unique: x >> 11,
    }
}

pub fn encode(version: u8, lifetime: u8, scope: u8, permanent: bool, unique: u64) -> u64 {
    let x = (version as u64 & 0xF)
        | ((lifetime as u64 & 0x3) << 4)
        | ((scope as u64 & 0xF) << 6)
        | ((permanent as u64) << 10)
        | ((unique & ((1u64 << 53) - 1)) << 11);
    x ^ STATE_KEY
}

pub fn lifetime_name(v: u8) -> &'static str {
    match v {
        0 => "Well-Known",
        1 => "Permanent",
        2 => "Persistent",
        _ => "Temporary",
    }
}

pub fn lifetime_help(v: u8) -> &'static str {
    match v {
        0 => "Predefined by Windows. Always registered. Listed under HKLM\\SYSTEM\\CurrentControlSet\\Control\\Notifications.",
        1 => "Survives reboots. Stored under HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Notifications. Creating one needs SeCreatePermanentPrivilege.",
        2 => "Lives in memory until reboot. Stored under HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\VolatileNotifications. Creating one needs SeCreatePermanentPrivilege.",
        _ => "Exists only while the creating process lives. Any unprivileged process can create one.",
    }
}

pub fn registry_paths(v: u8) -> Vec<&'static str> {
    match v {
        0 => vec![
            "HKLM\\SYSTEM\\ControlSet001\\Control\\Notifications",
            "HKLM\\SYSTEM\\ControlSet002\\Control\\Notifications",
            "HKLM\\SYSTEM\\CurrentControlSet\\Control\\Notifications",
        ],
        1 => vec!["HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Notifications"],
        2 => vec!["HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\VolatileNotifications"],
        _ => vec!["None (temporary, process memory only)"],
    }
}

pub fn registry_path(v: u8) -> &'static str {
    match v {
        0 => "HKLM\\SYSTEM\\CurrentControlSet\\Control\\Notifications",
        1 => "HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Notifications",
        2 => "HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\VolatileNotifications",
        _ => "None (temporary, process memory only)",
    }
}

pub fn scope_name(v: u8) -> &'static str {
    match v {
        0 => "System",
        1 => "Session",
        2 => "User",
        3 => "Process",
        4 => "Machine",
        5 => "Physical Machine",
        _ => "Unknown",
    }
}

pub fn scope_help(v: u8) -> &'static str {
    match v {
        0 => "Global. Visible to the whole system.",
        1 => "Separate data per logon session, identified by session ID.",
        2 => "Separate data per user, identified by user SID.",
        3 => "Separate data per process, identified by the process object address.",
        4 => "Global to the machine.",
        5 => "Global to the physical machine.",
        _ => "Value not defined in public research.",
    }
}

pub fn ascii_tag(d: &Decoded) -> Option<String> {
    let bytes = ((d.xored >> 32) as u32).to_le_bytes();
    if bytes.iter().all(|b| b.is_ascii_graphic()) {
        Some(bytes.iter().map(|b| *b as char).collect())
    } else {
        None
    }
}

pub fn parse_hex(s: &str) -> Option<u64> {
    let t = s.trim();
    let t = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")).unwrap_or(t);
    let t: String = t.chars().filter(|c| *c != '_' && *c != ' ' && *c != '`').collect();
    if t.is_empty() || t.len() > 16 {
        return None;
    }
    u64::from_str_radix(&t, 16).ok()
}

pub fn parse_flexible(s: &str) -> Option<(u64, bool)> {
    let toks: Vec<&str> = s.split_whitespace().collect();
    if toks.len() == 8 && toks.iter().all(|t| t.len() == 2 && u8::from_str_radix(t, 16).is_ok()) {
        let mut b = [0u8; 8];
        for (i, t) in toks.iter().enumerate() {
            b[i] = u8::from_str_radix(t, 16).ok()?;
        }
        return Some((u64::from_le_bytes(b), true));
    }
    let t = s.trim();
    if let Some(d) = t.strip_prefix("dec:").or_else(|| t.strip_prefix("0d")).or_else(|| t.strip_prefix("0D")) {
        let d: String = d.chars().filter(|c| *c != '_' && *c != ' ').collect();
        if d.is_empty() || d.len() > 20 || !d.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        return d.parse::<u64>().ok().map(|v| (v, false));
    }
    parse_hex(s).map(|v| (v, false))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boot_dirty_shutdown() {
        let d = decode(0x1589012fa3bc0875);
        assert_eq!(d.xored, 0x544f4f4200000801);
        assert_eq!(d.version, 1);
        assert_eq!(d.lifetime, 0);
        assert_eq!(d.scope, 0);
        assert!(!d.permanent);
        assert_eq!(ascii_tag(&d).as_deref(), Some("BOOT"));
    }

    #[test]
    fn roundtrip() {
        for &(v, l, s, p, u) in &[(1u8, 3u8, 3u8, false, 12345u64), (1, 1, 4, true, (1u64 << 53) - 1), (0, 2, 2, false, 0)] {
            let d = decode(encode(v, l, s, p, u));
            assert_eq!((d.version, d.lifetime, d.scope, d.permanent, d.unique), (v, l, s, p, u));
        }
    }

    #[test]
    fn flexible() {
        assert_eq!(parse_flexible("75 18 BC A3 2E 07 C6 41"), Some((0x41C6072EA3BC1875, true)));
        assert_eq!(parse_flexible("41C6072E`A3BC1875"), Some((0x41C6072EA3BC1875, false)));
        assert_eq!(parse_flexible("0x41c6072ea3bc1875"), Some((0x41C6072EA3BC1875, false)));
        assert_eq!(parse_flexible("41C6 072E A3BC 1875"), Some((0x41C6072EA3BC1875, false)));
        assert_eq!(parse_flexible("zz"), None);
    }

    #[test]
    fn decimal() {
        assert_eq!(parse_flexible("dec:1551772850727946357"), Some((0x1589012fa3bc0875, false)));
        assert_eq!(parse_flexible("0d1551772850727946357"), Some((0x1589012fa3bc0875, false)));
        assert_eq!(parse_flexible("dec:"), None);
        assert_eq!(parse_flexible("dec:12a"), None);
        assert_eq!(parse_flexible("dec:99999999999999999999999"), None);
    }

    #[test]
    fn parse() {
        assert_eq!(parse_hex("0x1589012FA3BC0875"), Some(0x1589012fa3bc0875));
        assert_eq!(parse_hex("zz"), None);
        assert_eq!(parse_hex(""), None);
    }
}

pub fn is_wnf_path(p: &str) -> bool {
    let l = p.to_lowercase();
    l.contains("notifications") || l.contains("wnf")
}
