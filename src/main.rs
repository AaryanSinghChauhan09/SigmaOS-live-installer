#![forbid(unsafe_code)]
#![deny(clippy::all)]
//! SigmaOS-installer — SigmaOS-style install CLI.
//!
//! Usage:
//!   sigmaos-installer status
//!   sigmaos-installer disks            (list detected disks)
//!   sigmaos-installer plan <disk> <gib> (show partition plan)
//!   sigmaos-installer run <disk> <gib> <user> [pkg...]  (dry-run wizard; no disk writes)
//!   sigmaos-installer preseed [--json] <file>           (validate Debian-style preseed plan)
//!   sigmaos-installer step             (advance one step)

use sigmaos_installer::{Disk, PreseedConfig, SigmaOSInstaller};
use std::process::exit;

fn usage() -> ! {
    eprintln!("usage: sigmaos-installer <status|disks|plan|run|preseed|step> [args]");
    exit(2);
}

fn help() -> ! {
    println!("usage: sigmaos-installer <status|disks|plan|run|preseed|step> [args]");
    exit(0);
}

/// Detect whole disks from sysfs: `/sys/block/<dev>/size` (512-byte
/// sectors) and `/sys/block/<dev>/device/model`. Virtual devices
/// (loop/ram/dm-/sr/zram) are excluded.
fn disks() -> Vec<Disk> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir("/sys/block") else {
        return out;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with("loop")
            || name.starts_with("ram")
            || name.starts_with("dm-")
            || name.starts_with("sr")
            || name.starts_with("zram")
        {
            continue;
        }
        let base = entry.path();
        let Ok(size_sectors) = std::fs::read_to_string(base.join("size")) else {
            continue;
        };
        let sectors: u64 = match size_sectors.trim().parse() {
            Ok(s) => s,
            Err(_) => continue,
        };
        if sectors == 0 {
            continue;
        }
        let model = std::fs::read_to_string(base.join("device/model"))
            .map(|m| m.trim().to_string())
            .unwrap_or_else(|_| "unknown".into());
        out.push(Disk {
            name: format!("/dev/{name}"),
            size_gib: (sectors.saturating_mul(512) / (1024 * 1024 * 1024)).min(u32::MAX as u64)
                as u32,
            model,
        });
    }
    out
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    if args[0] == "-h" || args[0] == "--help" {
        help();
    }
    let mut inst = SigmaOSInstaller::new();
    let cmd = args[0].as_str();
    let rest = &args[1..];

    let result: Result<(), String> = (|| -> Result<(), String> {
        match cmd {
            "status" => {
                println!("{}", inst.status_line());
                Ok(())
            }
            "disks" => {
                for d in disks() {
                    println!("{} {}GiB {}", d.name, d.size_gib, d.model);
                }
                Ok(())
            }
            "plan" => {
                let name = rest.first().map(|s| s.as_str()).unwrap_or_else(|| usage());
                let gib: u32 = rest
                    .get(1)
                    .and_then(|s| s.parse().ok())
                    .unwrap_or_else(|| usage());
                let disk = disks()
                    .into_iter()
                    .find(|d| d.name == name)
                    .unwrap_or_else(|| Disk {
                        name: name.into(),
                        size_gib: gib,
                        model: "?".into(),
                    });
                inst.select_disk(disk).map_err(|e| e.to_string())?;
                for p in inst.partition_plan().map_err(|e| e.to_string())? {
                    println!(
                        "{:<8} {:>5}GiB {:<6} {}",
                        p.mount,
                        p.size_gib,
                        p.fs.label(),
                        p.device
                    );
                }
                Ok(())
            }
            "step" => {
                // ensure a disk is selected for a meaningful demo
                if inst.disk.is_none() {
                    inst.select_disk(Disk {
                        name: "/dev/nvme0n1".into(),
                        size_gib: 512,
                        model: "?".into(),
                    })
                    .map_err(|e| e.to_string())?;
                }
                match inst.advance() {
                    Ok(s) => {
                        println!("advanced -> {}", s.label());
                        println!("{}", inst.status_line());
                        Ok(())
                    }
                    Err(e) => Err(e.to_string()),
                }
            }
            "run" => {
                let name = rest.first().map(|s| s.as_str()).unwrap_or_else(|| usage());
                let gib: u32 = rest
                    .get(1)
                    .and_then(|s| s.parse().ok())
                    .unwrap_or_else(|| usage());
                let user = rest.get(2).map(|s| s.as_str()).unwrap_or("user");
                let disk = disks()
                    .into_iter()
                    .find(|d| d.name == name)
                    .unwrap_or_else(|| Disk {
                        name: name.into(),
                        size_gib: gib,
                        model: "?".into(),
                    });
                inst.select_disk(disk).map_err(|e| e.to_string())?;
                inst.set_user(user);
                for pkg in &rest[3.min(rest.len())..] {
                    inst.add_package(pkg.clone());
                }
                inst.run_full().map_err(|e| e.to_string())?;
                println!("install plan complete (dry-run — no disk changes made)");
                println!("{}", inst.status_line());
                println!("user={} packages={}", user, inst.packages.len());
                eprintln!("note: this wizard only models the install; use sigmaos-install for a real installation");
                Ok(())
            }
            "preseed" => {
                let mut json = false;
                let mut path: Option<&str> = None;
                for arg in rest {
                    if arg == "--json" {
                        json = true;
                    } else if path.is_none() {
                        path = Some(arg.as_str());
                    } else {
                        return Err(format!("unexpected argument '{arg}'"));
                    }
                }
                let p = path.ok_or_else(|| "missing preseed file path".to_string())?;
                let raw =
                    std::fs::read_to_string(p).map_err(|e| format!("cannot read '{p}': {e}"))?;
                let cfg = PreseedConfig::parse(&raw).map_err(|e| e.to_string())?;
                let inst = cfg.into_installer().map_err(|e| e.to_string())?;
                if json {
                    println!(
                        "{{\"disk\":\"{}\",\"size_gib\":{},\"username\":\"{}\",\"hostname\":\"{}\",\"firmware\":\"{}\",\"encrypt_luks\":{},\"packages\":{},\"status\":\"{}\"}}",
                        cfg.disk,
                        cfg.size_gib,
                        cfg.username,
                        cfg.hostname,
                        cfg.firmware.label(),
                        cfg.encrypt_luks,
                        inst.packages.len(),
                        inst.current_step().label()
                    );
                } else {
                    println!(
                        "preseed valid: disk={} size={}GiB user={} firmware={} luks={} packages={}",
                        cfg.disk,
                        cfg.size_gib,
                        cfg.username,
                        cfg.firmware.label(),
                        cfg.encrypt_luks,
                        inst.packages.len()
                    );
                }
                Ok(())
            }
            _ => usage(),
        }
    })();

    if let Err(e) = result {
        eprintln!("sigmaos-installer: {e}");
        exit(1);
    }
}
