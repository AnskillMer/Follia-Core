use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{ensure, Context, Result};
use redox_installer::{try_fast_install, with_whole_disk, DiskOption};
use redox_users::{All, AllGroups, AllUsers, Config};
use redoxfs::{FileSystem, Node, TreePtr};

use crate::flow::{self, Lang, LAYOUTS, MIB};

pub const PENDING: &str = "/etc/could-setup-pending";
pub const KEYMAP: &str = "/etc/could-keymap";

pub fn is_root() -> bool {
    libredox::call::geteuid() == Ok(0)
}

pub fn memory_mib() -> Option<u64> {
    let output = Command::new("/usr/bin/free").output().ok()?;
    if !output.status.success() {
        return None;
    }
    std::str::from_utf8(&output.stdout)
        .ok()?
        .lines()
        .find_map(|line| {
            let (name, rest) = line.split_once(':')?;
            if !name.eq_ignore_ascii_case("mem") {
                return None;
            }
            let value = rest.split_ascii_whitespace().next()?.parse::<u64>().ok()?;
            // free without options uses KiB on Redox.
            Some(value / 1024)
        })
}

fn live_info() -> Option<(usize, usize)> {
    let info = fs::read_to_string("/scheme/sys/env").ok()?;
    let get = |field| {
        info.lines().find_map(|line| {
            let (key, value) = line.split_once('=')?;
            if key != field {
                return None;
            }
            usize::from_str_radix(value, 16)
                .ok()
                .filter(|value| *value > 0)
        })
    };
    let (addr, size) = (get("DISK_LIVE_ADDR")?, get("DISK_LIVE_SIZE")?);
    addr.checked_add(size)?;
    Some((addr, size))
}

pub fn live_mib() -> Option<u64> {
    live_info().map(|(_, size)| (size as u64).div_ceil(MIB))
}

pub fn prepare_live() -> Result<()> {
    // The immutable source location comes from the kernel, not the user.
    let (addr, size) = live_info().context("Kernel did not publish the live image location")?;
    std::env::set_var("DISK_LIVE_ADDR", format!("{addr:x}"));
    std::env::set_var("DISK_LIVE_SIZE", format!("{size:x}"));
    Ok(())
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Disk {
    pub path: PathBuf,
    pub bytes: u64,
    pub sector_bytes: u64,
    device: u64,
    inode: u64,
    pub blank: bool,
}

impl Disk {
    pub fn short(&self) -> &str {
        self.path
            .strip_prefix("/scheme")
            .unwrap_or(&self.path)
            .to_str()
            .unwrap_or("")
    }
}

fn check_blank(file: &mut File, bytes: u64) -> Result<bool> {
    // Blank metadata is a conservative admission test, not a guarantee that
    // no recoverable data exists. The user still confirms a full erase.
    const SAMPLE: u64 = MIB;
    if bytes < 2 * SAMPLE || bytes % 512 != 0 {
        return Ok(false);
    }
    let mut buf = vec![0; SAMPLE as usize];
    file.read_exact(&mut buf)?;
    if buf.iter().any(|&byte| byte != 0) {
        return Ok(false);
    }
    file.seek(SeekFrom::Start(bytes - SAMPLE))?;
    file.read_exact(&mut buf)?;
    Ok(buf.iter().all(|&byte| byte == 0))
}

pub fn scan() -> Result<Vec<Disk>> {
    let mut targets = Vec::new();
    for scheme in fs::read_dir("/scheme")?.flatten() {
        let name = scheme.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        if !flow::fixed_disk(name, "0") {
            continue;
        }
        let Ok(entries) = fs::read_dir(scheme.path()) else {
            continue;
        };
        for entry in entries.flatten() {
            let Some(id) = entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            if !flow::fixed_disk(name, &id) {
                continue;
            }
            let path = entry.path();
            let Ok(mut file) = File::open(&path) else {
                continue;
            };
            let meta = file.metadata()?;
            if meta.len() == 0 {
                continue;
            }
            // The pinned Redox Installer writes GPT in 512-byte sectors.
            let selectable = meta.blksize() == 512 && meta.len() >= flow::MIN_DISK_MIB * MIB;
            targets.push(Disk {
                path,
                bytes: meta.len(),
                sector_bytes: meta.blksize(),
                device: meta.dev(),
                inode: meta.ino(),
                blank: selectable && check_blank(&mut file, meta.len()).unwrap_or(false),
            });
        }
    }
    targets.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(targets)
}

pub fn apply_layout(id: usize) -> Result<()> {
    let (id, _) = LAYOUTS.get(id).context("invalid keyboard layout")?;
    ensure!(
        Command::new("/usr/bin/inputd")
            .args(["-K", id])
            .status()?
            .success(),
        "the keyboard driver rejected the layout"
    );
    Ok(())
}

pub enum InstallEvent {
    Boot,
    Copy(u8),
    Finish,
    Done(Result<()>),
}

pub fn install(disk: &Disk, lang: Lang, layout: usize, emit: impl Fn(InstallEvent)) -> Result<()> {
    ensure!(
        is_root(),
        "installer requires the trusted Live startup session"
    );
    let source_mib = live_mib().context("The kernel did not report a live system")?;
    let efi = fs::read("/usr/lib/boot/bootloader.efi").context("Missing UEFI loader")?;
    ensure!(efi.starts_with(b"MZ"), "Invalid UEFI loader");
    let bios = fs::read("/usr/lib/boot/bootloader.bios").context("Missing BIOS loader")?;
    ensure!(!bios.is_empty(), "Invalid BIOS loader");
    let key = LAYOUTS.get(layout).context("invalid layout")?.0;

    // Re-read targets immediately before the first write. Unplugging a
    // drive, choosing a partition, or finding existing metadata fails closed.
    ensure!(
        disk.bytes / MIB >= flow::required_disk_mib(source_mib)
            && disk.blank
            && scan()?.iter().any(|found| found == disk),
        "Target changed, is not empty, or is too small; rescan the disks"
    );
    emit(InstallEvent::Boot);
    let options = DiskOption {
        bootloader_bios: &bios,
        bootloader_efi: &efi,
        efi_partition_size: Some(64),
        efi_partition_path: None,
        password_opt: None,
        skip_partitions: false,
    };
    with_whole_disk(&disk.path, &options, |mut target| {
        let mut last = None;
        let cloned = try_fast_install(&mut target, |copied, used| {
            let percent = (copied.saturating_mul(100) / used.max(1)).min(100) as u8;
            if last != Some(percent) {
                emit(InstallEvent::Copy(percent));
                last = Some(percent);
            }
        })?;
        ensure!(cloned, "The immutable live source is missing");
        emit(InstallEvent::Finish);
        stage_first_boot(&mut target, lang, key)
    })?;
    Ok(())
}

// Keep the first-boot marker and the removal of Live credentials in the
// same RedoxFS transaction. No temporary scheme mounts are necessary.
fn stage_first_boot<D: redoxfs::Disk>(
    target: &mut FileSystem<D>,
    lang: Lang,
    key: &str,
) -> Result<()> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?;
    let time = (now.as_secs(), now.subsec_nanos());
    let (etc, shadow, issue, entries) = target
        .tx(|tx| {
            let etc = tx.find_node(TreePtr::root(), "etc")?.ptr();
            let shadow = tx.find_node(etc, "shadow")?;
            let issue = tx.find_node(etc, "issue")?;
            let mut entries = vec![0; shadow.data().size().min(64 * 1024) as usize];
            let count = tx.read_node(shadow.ptr(), 0, &mut entries, 0, 0)?;
            entries.truncate(count);
            Ok((etc, shadow.ptr(), issue.ptr(), entries))
        })
        .context("Read target account database")?;
    let mut locked = String::new();
    let mut found = 0;
    for line in std::str::from_utf8(&entries)?.lines() {
        match line.split_once(';') {
            Some((name @ ("user" | "root"), _)) => {
                locked.push_str(name);
                locked.push_str(";!\n");
                found += 1;
            }
            _ => {
                locked.push_str(line);
                locked.push('\n');
            }
        }
    }
    ensure!(found == 2, "Expected Live account records were missing");
    let key = format!("{key}\n");
    let flag = format!("{}\n", lang.code());
    target
        .tx(|tx| {
            let layout = tx
                .create_node(etc, "could-keymap", Node::MODE_FILE | 0o644, time.0, time.1)?
                .ptr();
            let marker = tx
                .create_node(
                    etc,
                    "could-setup-pending",
                    Node::MODE_FILE | 0o644,
                    time.0,
                    time.1,
                )?
                .ptr();
            for (node, data) in [
                (shadow, locked.as_bytes()),
                (issue, b"Could OS\n"),
                (layout, key.as_bytes()),
                (marker, flag.as_bytes()),
            ] {
                tx.truncate_node(node, data.len() as u64, time.0, time.1)?;
                tx.write_node(node, 0, data, time.0, time.1)?;
            }
            Ok(())
        })
        .context("Lock Live accounts and set the target's first-boot marker")?;
    target.cleanup().context("Sync the installed RedoxFS")?;
    Ok(())
}

pub fn first_boot(lang: Lang, layout: usize, name: &str, host: &str, password: &str) -> Result<()> {
    ensure!(
        is_root() && live_mib().is_none() && Path::new(PENDING).is_file(),
        "First setup is available only on a new installed disk"
    );
    ensure!(
        flow::valid_user(name)
            && flow::valid_host(host)
            && flow::valid_password(password, password),
        "Invalid profile details"
    );
    let writable = Config::default().writeable(true);
    let mut users =
        AllUsers::authenticator(writable.clone()).context("Open account database for writing")?;
    let account = users
        .get_mut_by_id(1000)
        .context("Starter profile missing")?;
    ensure!(account.home == "/home/user", "Unexpected starter home");
    // Retain the existing UID/home and its ownership across retries.
    let previous_name = account.user.clone();
    account.user = name.to_owned();
    account.name = name.to_owned();
    account
        .set_passwd(password)
        .context("Set profile password")?;
    users
        .get_mut_by_name("root")
        .context("Administrator missing")?
        .set_passwd(password)
        .context("Set administrator password")?;

    for folder in [
        "Documents",
        "Downloads",
        "Desktop",
        "Pictures",
        "Music",
        "Videos",
    ] {
        let path = Path::new("/home/user").join(folder);
        fs::create_dir_all(&path)?;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o700))?;
        std::os::unix::fs::chown(&path, Some(1000), Some(1000))?;
    }
    // Keep existing memberships of the starter account, including sudo.
    let mut groups = AllGroups::new(writable).context("Open group database for writing")?;
    for group in groups.iter_mut() {
        if group.gid == 1000 {
            group.group = name.to_owned();
        }
        for member in &mut group.users {
            if member == &previous_name {
                *member = name.to_owned();
            }
        }
    }
    groups.save().context("Save group database")?;
    let keymap = LAYOUTS.get(layout).context("invalid layout")?.0;
    fs::write(KEYMAP, format!("{keymap}\n"))?;
    let schemes = fs::read_to_string("/etc/login_schemes.toml")?;
    let previous = schemes.lines().find_map(|line| {
        line.strip_prefix("[user_schemes.")
            .and_then(|part| part.strip_suffix(']'))
            .filter(|id| *id != "root")
    });
    if let Some(previous) = previous {
        let old = format!("[user_schemes.{previous}]");
        let new = format!("[user_schemes.{name}]");
        fs::write("/etc/login_schemes.toml", schemes.replacen(&old, &new, 1))?;
    }
    fs::write("/etc/hostname", format!("{host}\n"))?;
    fs::write("/etc/could-setup-language", format!("{}\n", lang.code()))?;
    users.save().context("Save account database")?;
    fs::remove_file(PENDING)?;
    Ok(())
}
