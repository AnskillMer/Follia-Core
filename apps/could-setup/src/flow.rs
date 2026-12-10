pub const MIB: u64 = 1024 * 1024;
pub const MIN_RAM_MIB: u64 = 1536;
pub const MIN_DISK_MIB: u64 = 2048;

pub const LAYOUTS: [(&str, &str); 6] = [
    ("us", "English (US)"),
    ("gb", "English (UK)"),
    ("azerty", "French (AZERTY)"),
    ("bepo", "French (BÉPO)"),
    ("it", "Italian"),
    ("dvorak", "English (Dvorak)"),
];

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Lang {
    #[default]
    En,
    Ru,
}

impl Lang {
    pub fn pick<'a>(self, en: &'a str, ru: &'a str) -> &'a str {
        if self == Self::Ru {
            ru
        } else {
            en
        }
    }
    pub fn code(self) -> &'static str {
        self.pick("en", "ru")
    }
}

pub fn required_disk_mib(source_mib: u64) -> u64 {
    MIN_DISK_MIB.max(source_mib.saturating_add(512))
}

pub fn fixed_disk(scheme: &str, entry: &str) -> bool {
    // Limit the first installer to fixed QEMU-style NVMe/AHCI disks. Disk
    // schemes such as "disk" (the live copy) and "disk.usb*" cannot match.
    let controller = scheme.strip_prefix("disk.").unwrap_or("");
    let fixed = matches!(controller, "nvme" | "ahci")
        || controller
            .strip_suffix("-nvme")
            .or_else(|| controller.strip_suffix("_ahci"))
            .is_some_and(|pci| {
                pci.starts_with("pci-")
                    && pci
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
            });
    fixed && !entry.is_empty() && entry.bytes().all(|ch| ch.is_ascii_digit())
}

pub fn valid_user(name: &str) -> bool {
    (2..=24).contains(&name.len())
        && name.as_bytes()[0].is_ascii_lowercase()
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !matches!(name, "root" | "admin" | "sudo" | "nobody" | "daemon")
}

pub fn valid_host(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 32
        && !name.starts_with('-')
        && !name.ends_with('-')
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

pub fn valid_password(password: &str, repeated: &str) -> bool {
    (8..=128).contains(&password.chars().count())
        && password == repeated
        && !password.chars().any(char::is_control)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_policy_excludes_live_usb_partitions_and_unexpected_schemes() {
        for (scheme, entry) in [
            ("disk", "live"),
            ("disk.usb0", "0"),
            ("disk.nvme", "0p1"),
            ("disk.nvme", "../0"),
            ("disk.nvmex", "0"),
            ("disk.ahci/", "1"),
        ] {
            assert!(!fixed_disk(scheme, entry));
        }
        assert!(fixed_disk("disk.nvme", "0"));
        assert!(fixed_disk("disk.pci-00-1f-02_ahci", "1"));
    }

    #[test]
    fn requirements_count_payload_plus_headroom_without_overflow() {
        assert_eq!(required_disk_mib(647), 2048);
        assert_eq!(required_disk_mib(2_000), 2_512);
        assert_eq!(required_disk_mib(u64::MAX), u64::MAX);
    }

    #[test]
    fn account_input_cannot_create_root_or_inject_database_lines() {
        assert!(valid_user("alex-2"));
        assert!(!valid_user("root"));
        assert!(!valid_user("user;0;0"));
        assert!(!valid_user("al\nex"));
        assert!(valid_host("could-pc"));
        assert!(!valid_host("-could-pc"));
        assert!(!valid_host("could.pc"));
        assert!(valid_password("demo-pass", "demo-pass"));
        assert!(!valid_password("demo-pass", "wrong-pass"));
        assert!(!valid_password("invalid\npassword", "invalid\npassword"));
    }
}
