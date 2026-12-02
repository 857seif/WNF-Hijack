use crate::wnf;

pub fn single(raw: u64, name: Option<(String, String)>, note: Option<&str>) -> String {
    let d = wnf::decode(raw);
    let mut s = String::new();
    s.push_str(&format!("# WNF state name 0x{:016X}\n\n", raw));
    s.push_str("| Field | Value |\n|---|---|\n");
    s.push_str(&format!("| XOR result | 0x{:016X} |\n", d.xored));
    s.push_str(&format!("| Version | {} |\n", d.version));
    s.push_str(&format!("| Lifetime | {} ({}) |\n", d.lifetime, wnf::lifetime_name(d.lifetime)));
    s.push_str(&format!("| Data scope | {} ({}) |\n", d.scope, wnf::scope_name(d.scope)));
    s.push_str(&format!("| Permanent data | {} |\n", d.permanent as u8));
    s.push_str(&format!("| Unique | 0x{:X} |\n", d.unique));
    s.push_str(&format!("| Registry location | `{}` |\n", wnf::registry_path(d.lifetime)));
    if let Some((n, src)) = name {
        s.push_str(&format!("| Known name | {} |\n| Source | {} |\n", n, src));
    }
    if let Some(n) = note {
        if !n.is_empty() {
            s.push_str(&format!("\nNote: {}\n", n));
        }
    }
    s
}

pub fn table(rows: &[(u64, String)]) -> String {
    let mut s = String::from("| State name | Version | Lifetime | Scope | Permanent | Known name |\n|---|---|---|---|---|---|\n");
    for (v, n) in rows {
        let d = wnf::decode(*v);
        s.push_str(&format!(
            "| 0x{:016X} | {} | {} | {} | {} | {} |\n",
            v,
            d.version,
            wnf::lifetime_name(d.lifetime),
            wnf::scope_name(d.scope),
            d.permanent as u8,
            if n.is_empty() { "-" } else { n }
        ));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_report() {
        let r = single(0x1589012fa3bc0875, Some(("WNF_BOOT_DIRTY_SHUTDOWN".into(), "src".into())), Some("check"));
        assert!(r.contains("| Lifetime | 0 (Well-Known) |"));
        assert!(r.contains("WNF_BOOT_DIRTY_SHUTDOWN"));
        assert!(r.contains("Note: check"));
    }

    #[test]
    fn table_report() {
        let r = table(&[(0x1589012fa3bc0875, String::new())]);
        assert!(r.contains("| 0x1589012FA3BC0875 | 1 | Well-Known | System | 0 | - |"));
    }
}
