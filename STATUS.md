# SigmaOS-live-installer — Status, Connections & AI Agent Development Rules

> **Last Inspected:** 2026-12-08 | **Component ID:** `sigmaos-live-installer` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** System installer and Debian-style declarative preseed planner
- **Working State:** **Implemented & Tested**
- **Component Metadata:** Name `SigmaOS-live-installer` · Version `0.1.0` · Kind `installer` · Category `Utilities`
- **Declared Maturity:** `Implemented` | **Active Registry (`COMPONENTS-ACTIVE.toml`):** No
- **Test Evidence:** cargo test --offline: 5 lib + 1 integration pass; SigmaOS-style installer (disk select, btrfs/fat32/swap partition plan, 10-step state machine, user+packages) + working CLI
- **Next Milestone:** block-device backend (real partition/format/mount)
- **Primary Language & Build:** `Rust` (`Cargo.toml`)
- **Codebase Footprint:** 4 source file(s), 567 non-empty LOC, 1 dedicated test file(s), Unit/Inline Tests: Yes
- **Rust Safety Guard:** Yes (`#![forbid(unsafe_code)]` present)
- **CI Workflows:** `ci.yml`, `component-ci.yml`, `test.yml`
- **Git State:** Branch `main` · Remote `https://github.com/AaryanSinghChauhan09/SigmaOS-live-installer.git` · Last Commit: `91544bc (2026-12-08) chore: forbid unsafe_code at crate roots` · Dirty Paths: 2

## 2. Connection Status (SigmaOS Fleet Interconnectivity)

- **Provides:** live-installer, preseed-planner
- **Consolidation / Suite Status:** Standalone (not part of a consolidated suite in `CONSOLIDATION.toml`)
- **Fleet Control Plane (`SigmaOS`):** `tools-sigmaos.sh` Present · `AGENTS.md` Present · `COMPONENTS.toml` Registered
- **GitHub Wiki Staging (`wiki/`):** Present & Clean
- **Reverse Dependents (0):** None
- **Declared Dependencies (3, 1 unresolved):**
- `SigmaOS-filesystem` -> Resolved to sibling `SigmaOS-filesystem` (Maturity: `Implemented`, LOC: 1116)
- `SigmaOS-packages` -> **UNRESOLVED** (no matching sibling repo `sigmaos-packages` found in `sigmaos-work/`)
- `SigmaOS-system` -> Resolved to sibling `SigmaOS-system` (Maturity: `Implemented`, LOC: 535)

## 3. AI Agent Rules for Future Development

### 3.1 Core SigmaOS Engineering Rules (Mandatory)

- **No Demo & No Stub:** Every scaffold or placeholder must be upgraded to real, tested, production-ready code. Never leave `todo!()`, `unimplemented!()`, or dummy outputs.
- **SigmaOS Identity Only:** Shipped code, comments, UI strings, and docs must carry SigmaOS identity only — never reference upstream/external project names in shipped code or UI.
- **Verification Gate:** Before marking any change done:
  - Enforce `#![forbid(unsafe_code)]` in crate root (`src/lib.rs` / `src/main.rs`).
  - Run `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo build`, and `cargo test`.
- **Testing Standard (AAA + FIRST):** Write Fast, Isolated, Repeatable, Self-Validating, Timely tests using Arrange-Act-Assert, including deterministic failure-path tests.
- **Security & Git Hygiene:** Single `main` branch (feature branches only for tested work, merged after tests pass). Never commit secrets/keys/tokens; use env vars or SigmaOS secret manager. Maintain `GPL-3.0-or-later` licensing and SOLID/DRY/KISS/YAGNI principles.
- **Registry Sync:** Keep `COMPONENT.toml` truthful and run `make verify` in `SigmaOS` when changing `[contract]` `provides` or `depends_on`.

### 3.2 Domain-Specific Rules (Package Management, Build Systems & ISO/Installer)

Architectural and reliability patterns inspired by mature open-source components in this domain:

- **Comparable Open-Source Inspirations:** pacman & libalpm (atomic package transactions & lockfiles); Nix & Cargo (reproducible, content-addressed build graphs); archiso & Calamares (live-ISO pipelines & defensive installers).

- Guard all destructive disk/package operations behind explicit `--dry-run` / confirmation checks and transaction lockfiles.
- Verify cryptographic signatures/checksums before extracting or installing artifacts; fail closed on mismatch.
- Keep builds reproducible and chroot-clean without relying on host-mutable global state.
- Validate shell pipelines with `bash -n`, `set -euo pipefail`, and QEMU/container smoke tests where applicable.

## 4. Future Development Plan (Open-Source Inspired Roadmap)

### 4.1 Immediate Actions (Stabilize & Verify)

- [ ] Resolve or implement the 1 unresolved `depends_on` sibling reference(s) and verify via `./tools-sigmaos.sh check`.
- [ ] Deliver declared next milestone: block-device backend (real partition/format/mount).

### 4.1a Debian-Edition Readiness (Debian/Mint-inspired gates)

The Debian-edition install path runs through `SigmaOS-ISO`'s live-build
profile + d-i preseed (`config/includes.installer/preseed.cfg`), validated by
`debian-installer-e2e` QEMU job. This component's role on that path:

- [ ] Mirror the preseed schema: every d-i question answered in
      `preseed.cfg` must have a corresponding field in the installer state
      machine (disk selection, partitioning, user, locale, packages).
- [ ] Support unattended install parity: `--preseed`-equivalent batch mode
      with `--dry-run` default, matching d-i `auto=true` behaviour.
- [ ] Automatic UEFI+BIOS boot detection and LUKS2 full-disk encryption
      option (Debian installer parity).
- [ ] Guided vs. manual partitioning modes; refuse destructive ops without
      explicit confirmation (Debian `debian-installer` safety model).
- [ ] First-boot handoff: after install, verify `sigmaos-debian-extras`
      overlay service and `sigmaos-live-credentials` activate correctly.

### 4.2 Architecture & Feature Roadmap (Package Management, Build Systems & ISO/Installer)

1. Implement atomic, lockfile-guarded transactions with pre/post-transaction hooks and rollback snapshots (pacman/Nix pattern).
2. Enforce cryptographic signature + SHA-256/BLAKE3 manifest verification across all build and install pipelines.
3. Wire reproducible chroot/container builds and QEMU boot/install smoke tests into CI.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** QEMU full-install-to-first-boot verification across UEFI and BIOS
- **Test evidence:** cargo test --offline: 7 lib + 2 CLI integration pass (preseed, partition plan, state machine)
- Declared next milestone: QEMU full-install-to-first-boot verification across UEFI and BIOS
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
