# SigmaOS-live-installer

System installer planner and Debian-style declarative preseed engine for
SigmaOS. It models the full install as an explicit state machine and can
parse `key=value` preseed files into a validated, dry-run install plan.

- **Category:** Utilities
- **Kind:** installer
- **Language:** Rust
- **License:** GPL-3.0-or-later

## What it does

- **Install state machine** — ordered steps (disk selection → partition
  plan → filesystem → bootloader → user → packages → finish) that must
  run in sequence; `advance`/`run` enforce ordering
- **Partition planning** — generates the default SigmaOS partition plan
  for a selected disk (firmware-aware: UEFI or BIOS/GPT)
- **Preseed engine** — parses Debian-installer-style `key=value` preseed
  lines (`#` comments ignored) into a `Preseed` struct, validates it, and
  converts it into an installer plan via `into_installer()`
- **Dry-run by design** — `run` produces a plan only; it performs no
  partitioning, formatting, or file installation. Real installation is
  done by `sigmaos-install` (Arch track) or the d-i preseed path
  (Debian track, see `SigmaOS-ISO`)

## CLI

```sh
sigmaos-installer status                  # current wizard state
sigmaos-installer disks                   # list block devices (name, size, model)
sigmaos-installer plan <disk> <gib>       # show partition plan for a disk
sigmaos-installer run <disk> <gib> [user] [pkg...]  # full dry-run install plan
sigmaos-installer preseed [--json] <file> # validate a preseed file -> plan
sigmaos-installer step                    # advance the state machine one step
```

## Library

```rust
use sigmaos_installer::{SigmaOSInstaller, PreseedConfig};

let mut inst = SigmaOSInstaller::new();
inst.select_disk(disk)?;
inst.set_user("sigmaos");
inst.add_package("sigmaos-base");
inst.run_full()?;            // planning model only — no disk changes
```

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

Test evidence (per `COMPONENT.toml`): `cargo test --offline` — 7 lib +
2 CLI integration tests covering preseed parsing, partition planning,
and the state machine.

## Relationship to the shipped installers

- **Arch track:** `sigmaos-install` in `SigmaOS-ISO` performs the real
  installation (dry-run default, `--destructive` + `--confirm-disk`
  guards).
- **Debian track:** `SigmaOS-ISO/iso/debian-live/config/includes.installer/preseed.cfg`
  in `SigmaOS-ISO` drives the Debian installer; this component's preseed
  schema is the SigmaOS-side model for that format.

## What's next

- Declared next milestone: QEMU full-install-to-first-boot verification across UEFI and BIOS
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-live-installer](https://github.com/AaryanSinghChauhan09/SigmaOS-live-installer) — System installer and Debian-style declarative preseed planner
- [SigmaOS-installer-config](https://github.com/AaryanSinghChauhan09/SigmaOS-installer-config)
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — both install paths + e2e
- [SigmaOS-filesystem](https://github.com/AaryanSinghChauhan09/SigmaOS-filesystem) — Filesystem metadata journal — append-only WAL with CRC-32 records, commit/abort transactions, crash-recovery replay, and persistent store. Complements SigmaOS-vfs (mount tables/path resolution) with the durability layer.
- [SigmaOS-pkgs](https://github.com/AaryanSinghChauhan09/SigmaOS-pkgs) — Package build recipes (`pkgbuilds/`) and Debian `trixie-sigmaos` `.deb` overlay metadata (`debian/`) for SigmaOS (`GPL-3.0-or-later`)
- [SigmaOS-system](https://github.com/AaryanSinghChauhan09/SigmaOS-system) — Base system orchestration, process supervision, and resource management
