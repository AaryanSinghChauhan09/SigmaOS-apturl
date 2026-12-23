# SigmaOS-apturl — Status, Connections & AI Agent Development Rules

> **Last Inspected:** 2026-12-08 | **Component ID:** `sigmaos-apturl` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** apt:// URL handler
- **Working State:** **Implemented & Tested**
- **Component Metadata:** Name `SigmaOS-apturl` · Version `0.1.0` · Kind `sources_manager` · Category `Package Management`
- **Declared Maturity:** `Implemented` | **Active Registry (`COMPONENTS-ACTIVE.toml`):** No
- **Test Evidence:** 8 unit tests passing with cargo test --offline
- **Next Milestone:** D-Bus daemon trigger and desktop handler registration
- **Primary Language & Build:** `Rust` (`Cargo.toml`, `Makefile`)
- **Codebase Footprint:** 7 source file(s), 778 non-empty LOC, 2 dedicated test file(s), Unit/Inline Tests: Yes
- **Rust Safety Guard:** Yes (`#![forbid(unsafe_code)]` present)
- **Cargo Crates:** `anyhow`, `env_logger`, `log`, `serde`, `thiserror`, `toml`
- **CI Workflows:** `ci.yml`
- **Git State:** Branch `main` · Remote `https://github.com/AaryanSinghChauhan09/SigmaOS-apturl.git` · Last Commit: `03ebae2 (2026-12-07) ci: replace vacuous python-scaffold workflow with Rust component CI` · Dirty Paths: 2

## 2. Connection Status (SigmaOS Fleet Interconnectivity)

- **Provides:** None declared
- **Consolidation / Suite Status:** Consolidated into suite `apt` (`SigmaOS-daemon-apt`)
- **Fleet Control Plane (`SigmaOS`):** `tools-sigmaos.sh` Present · `AGENTS.md` Present · `COMPONENTS.toml` Registered
- **GitHub Wiki Staging (`wiki/`):** Present & Clean
- **Reverse Dependents (0):** None
- **Declared Dependencies (2, 1 unresolved):**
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
- [ ] Deliver declared next milestone: D-Bus daemon trigger and desktop handler registration.

### 4.2 Architecture & Feature Roadmap (Package Management, Build Systems & ISO/Installer)

1. Implement atomic, lockfile-guarded transactions with pre/post-transaction hooks and rollback snapshots (pacman/Nix pattern).
2. Enforce cryptographic signature + SHA-256/BLAKE3 manifest verification across all build and install pipelines.
3. Wire reproducible chroot/container builds and QEMU boot/install smoke tests into CI.

### Debian-Track Readiness (Debian/Mint-style stability)

This component is part of the Debian `apt`/`dpkg` toolchain family that
the trixie edition runs natively:

1. **Parity target** — differential-test behavior against Debian trixie
   `apt`/`dpkg` on point releases; keep exit codes, stderr text, and
   deb822 handling faithful to the reference implementation.
2. **Signed publish** — package via `SigmaOS-pkgs-deb` (`trixie-sigmaos`
   suite) with maintainer signing (`SIGMAOS_DEB_SIGN_KEY` secret).
3. **Installed-system verification** — `apt install sigmaos-*` on a clean
   trixie system plus `piuparts`/`lintian` gates before claiming
   production readiness.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** D-Bus daemon trigger and desktop handler registration
- **Test evidence:** 8 unit tests passing with cargo test --offline
- Declared next milestone: D-Bus daemon trigger and desktop handler registration
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
