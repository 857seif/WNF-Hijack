pub struct Known {
    pub name: &'static str,
    pub value: u64,
    pub source: &'static str,
    pub desc: &'static str,
}

pub const KNOWN: &[Known] = &[
    Known {
    name: "WNF_BOOT_DIRTY_SHUTDOWN",
    value: 0x1589012fa3bc0875,
    source: "Viala and Ionescu, Black Hat USA 2018, The Windows Notification Facility",
    desc: "",
},
    Known {
        name: "WNF_CI_APPLOCKERFLTR_START_REQUESTED",
        value: 0x41c6072ea3bc2875,
        source: "Yarden Shafir, Trail of Bits, Introducing WNF Code Integrity, 2023",
        desc: "",
    },
    Known {
        name: "WNF_CI_BLOCKED_DRIVER",
        value: 0x41c6072ea3bc1875,
        source: "Yarden Shafir, Trail of Bits, Introducing WNF Code Integrity, 2023",
        desc: "",
    },
    Known {
        name: "WNF_CI_CODEINTEGRITY_MODE_CHANGE",
        value: 0x41c6072ea3bc2075,
        source: "Yarden Shafir, Trail of Bits, Introducing WNF Code Integrity, 2023",
        desc: "",
    },
    Known {
        name: "WNF_CI_HVCI_IMAGE_INCOMPATIBLE",
        value: 0x41c6072ea3bc1075,
        source: "Yarden Shafir, Trail of Bits, Introducing WNF Code Integrity, 2023",
        desc: "",
    },
    Known {
        name: "WNF_CI_LSAPPL_DLL_LOAD_FAILURE_AUDIT_MODE",
        value: 0x41c6072ea3bc3875,
        source: "Yarden Shafir, Trail of Bits, Introducing WNF Code Integrity, 2023",
        desc: "",
    },
    Known {
        name: "WNF_CI_LSAPPL_DLL_LOAD_FAILURE",
        value: 0x41c6072ea3bc3075,
        source: "Yarden Shafir, Trail of Bits, Introducing WNF Code Integrity, 2023",
        desc: "",
    },
    Known {
        name: "WNF_CI_SMODE_CHANGE",
        value: 0x41c6072ea3bc0875,
        source: "Yarden Shafir, Trail of Bits, Introducing WNF Code Integrity, 2023",
        desc: "",
    },
    Known {
        name: "WNF_A2A_APPURIHANDLER_INSTALLED",
        value: 0x41877c2ca3bc0875,
        source: "Quarkslab, Playing with the Windows Notification Facility (WNF)",
        desc: "An app implementing windows.AppUriHandler contract has been installed",
    },
    Known {
        name: "WNF_AAD_DEVICE_REGISTRATION_STATUS_CHANGE",
        value: 0x41820f2ca3bc0875,
        source: "Quarkslab, Playing with the Windows Notification Facility (WNF)",
        desc: "This event is signalled when device changes status of registration in Azure Active Directory.",
    },
    Known {
        name: "WNF_AA_CURATED_TILE_COLLECTION_STATUS",
        value: 0x41c60f2ca3bc1075,
        source: "Quarkslab, Playing with the Windows Notification Facility (WNF)",
        desc: "Curate tile collection for all allowed apps for current AssignedAccess account has been created",
    },
    Known {
        name: "WNF_AA_LOCKDOWN_CHANGED",
        value: 0x41c60f2ca3bc0875,
        source: "Quarkslab, Playing with the Windows Notification Facility (WNF)",
        desc: "Mobile lockdown configuration has been changed",
    },
];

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
            let is_val = |t: &str| t.starts_with("0x") || t.starts_with("0X") || (t.len() == 16 && crate::wnf::parse_hex(t).is_some());
            if is_val(a) && !is_val(b) {
                crate::wnf::parse_hex(a).map(|v| (b.to_string(), v))
            } else if is_val(b) {
                crate::wnf::parse_hex(b).map(|v| (a.to_string(), v))
            } else {
                None
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_known_are_well_known_v1() {
        for k in KNOWN {
            let d = crate::wnf::decode(k.value);
            assert_eq!(d.version, 1, "{}", k.name);
            assert_eq!(d.lifetime, 0, "{}", k.name);
            assert!(k.name.starts_with("WNF_"), "{}", k.name);
        }
    }

    #[test]
    fn names_file_parse() {
        let v = parse_names_file("# c\nA,0x10\n0x20 B\n\nbad\n");
        assert_eq!(v, vec![("A".to_string(), 0x10), ("B".to_string(), 0x20)]);
    }
}
