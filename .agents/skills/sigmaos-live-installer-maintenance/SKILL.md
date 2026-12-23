---
name: sigmaos-live-installer-maintenance
description: Maintenance rules, current status, competitor gap analysis, and verification gates for SigmaOS-live-installer.
---

# SigmaOS-live-installer — Component Maintenance Skill

Use this skill whenever modifying `SigmaOS-live-installer` code, tests, manifests, or documentation.

## 1. Component Identity

| Field | Value |
|-------|-------|
| **Name** | `SigmaOS-live-installer` |
| **Kebab** | `live-installer` |
| **Description** | System installer with disk selection, partition planning, and an install state machine |
| **Version** | 0.1.0 |
| **Kind** | component |
| **Category** | Platform |
| **Language** | rust |
| **License** | GPL-3.0-or-later |
| **Tier** | Tier 2 |
| **Provides** | "live-installer", "preseed-planner" |
| **Depends on** | "SigmaOS-filesystem", "SigmaOS-pkgs", "SigmaOS-system" |

## 2. Current Status

- **Working State:** Implemented & Tested
- **Maturity:** Implemented
- **Test Evidence:** cargo test --offline: 5 lib + 1 integration pass; SigmaOS-style installer (disk select, btrfs/fat32/swap partition plan, 10-step state machine, user+packages) + working CLI
- **Next Milestone:** block-device backend (real partition/format/mount)
- **CI Workflows:** ci.yml, component-ci.yml, test.yml
- **Git State:** `main` @ 446e834; clean, pushed

## 3. Rules & Guidelines

### 3.1 Non-Negotiable Directives (all SigmaOS repos)

- **SigmaOS Identity Only:** No upstream distro names, trademarks, or project references in shipped code, CLI output, comments, or UI strings. Internal skills and gap matrices may name competitors for benchmarking only.
- **No Demo, No Stub:** Every scaffold, `todo!()`, `unimplemented!()`, or dummy output must be real, tested, production-ready code before the work is considered done.
- **No Unsafe Code:** Rust crates enforce `#![forbid(unsafe_code)]` at the crate root. Exceptions only for kernel/driver/FFI crates with explicit, justified, reviewed `unsafe` blocks.
- **GPL-3.0-or-later:** All SigmaOS components carry `GPL-3.0-or-later`. Never introduce an incompatible license or strip license headers.
- **Zero Hardcoded Secrets:** No API keys, tokens, passwords, or private keys in source, configuration files, or logs. Use environment variables or `SigmaOS-secret-manager`.

### 3.2 Component-Specific Rules

### Debian-Specific Rules
- **deb822 Compliance:** Preserve field ordering and continuation-line folding (space/tab) in `.sources` and control files; synthesize MD5sum/SHA1/SHA256/Size checksums cleanly.
- **dpkg Parity:** Maintain differential test parity with dpkg 1.22 / apt 2.x; never use `SKIP` checksums in PKGBUILDs — replace with real `sha256sums`.
- **Reproducible Builds:** Record SOURCE_DATE_EPOCH, snapshot.debian.org timestamps, and dpkg-query/apt-cache policy manifests; eliminate timestamp nondeterminism in ar/tar/squashfs/xorriso outputs.
- **Rootfs Bootstrap:** Support cross-architecture rootfs bootstrapping via qemu-*-static user-mode staging when host != target architecture.
- **debconf Protocol:** Implement frontend/backend wire protocol, selections store, question database; support template expansion and gettext.
- **Clean-Room Packaging:** Build .deb packages in clean chroots (sbuild/pbuilder/mmdebstrap); mandatory lintian, piuparts, autopkgtest gates.
- **Signed Archives:** Use signed-by keyrings; never use deprecated apt-key; manage trixie-sigmaos via reprepro/aptly with GPG-signed InRelease.
- **Installer Parity:** Support declarative unattended preseed, automatic UEFI+BIOS detection, LUKS2 encryption, guided/manual partitioning; destructive ops default to --dry-run.

### 3.3 Build & Test Commands

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

## 4. Competitor Gap Analysis

Compare this component against open-source operating system equivalents. Never surface competitor names in shipped code or UI — use them only in internal skills, gap matrices, and wiki benchmarks.

| Competitor OS | Equivalent Feature | SigmaOS Status | Gap | Action |
|---------------|-------------------|----------------|-----|--------|
| Arch Linux (archiso, mkinitcpio) | Live ISO build & installer | SigmaOS-ISO exists | Verify BIOS + UEFI boot, QEMU verification | Add QEMU boot verification to CI |
| Debian (live-build, mmdebstrap) | Debian live image build | Partial | Cross-arch QEMU staging, reproducible builds | Complete ISO-build integration |
| NixOS (nixos-rebuild, flakes) | Atomic generation rollback | SigmaOS-generations partial | Complete bootloader hook | Add bootloader rollback integration |

## 5. Verification Gate (before any commit)

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

For `[contract]` (`provides` / `depends_on`) changes, also run:
```sh
make verify   # in sigmaos-work/SigmaOS/
```

## 6. Fleet Sync Requirements

- Keep `COMPONENT.toml` truthful: `description` must not be a placeholder, `provides` and `depends_on` must be accurate.
- Keep `AGENTS.md` current — must reference this skill and build/test commands.
- Keep `tools-sigmaos.sh` functional (`info`, `test`, `build`, `check`, `status` commands).
- Keep `wiki/` free of `$comp` placeholders; sync to GitHub Wiki (`SigmaOS.wiki.git`).
- Keep `STATUS.md` dated and accurate.
- Run `make verify` in `sigmaos-work/SigmaOS/` when `[contract]` fields change.

## 7. How to Apply This Skill

AI agents must load this skill before modifying `SigmaOS-live-installer`:

```
Load: ~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md
Load: ~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md
Load: .agents/skills/sigmaos-live-installer-maintenance/SKILL.md
Load: skills/sigmaos-live-installer-maintenance/SKILL.md   (alternate path)
```

For domain-specific rules (Debian packaging, kernel development, desktop GUI, network protocols, security/auth, storage/filesystem), also load the matching domain skill from `~/.agents/skills/`.
