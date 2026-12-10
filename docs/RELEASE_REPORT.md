# ArchPulse 0.1.0 — local release report

Date: 2026-12-10. This is a working early release, not completion of the full 47-section product specification. FEATURE_MATRIX.md lists the acceptance gaps.

## Implemented and connected

Tauri 2.13 / React 19.3 / TypeScript / Vite 8.4 / Rust / Tokio / SQLite / zbus 6.6. Real monitoring, six-category read-only scan, exact thumbnail plans and safe selected deletion, pidfd process closing/Memory Boost, bounded directory/duplicate analysis, reversible autostart overrides, settings/history, user diagnosis timer configuration and one narrowly authorized privileged paccache operation. No telemetry, account or runtime cloud dependency.

Workspace: apps/desktop (UI + Tauri IPC), crates/archpulse-core (system, tasks, cleaner, process, analyzer, startup, scheduler, storage), crates/archpulse-daemon (Polkit/D-Bus), packaging, docs, scripts and isolated fixtures.

## Validation

- cargo fmt, Clippy -D warnings, TypeScript, ESLint: passed.
- 25 Rust unit tests: passed.
- Process-isolated integration workflow: passed, including SQLite persistence and conflict-checked autostart restore. Its ignored child is explicitly executed by the parent.
- 10 frontend contract/UX and motion-lifecycle tests: passed.
- Native GUI: 9 initial XWayland checks and 10 release Wayland checks passed. The directory text-input workflow cannot be driven via this WebKit AT-SPI EditableText implementation; it is recorded as unsupported automation, while Rust directory/duplicate fixtures pass.
- Private D-Bus: version, invalid parameter, missing authority, correctly typed sender-bound Polkit denial: passed. No test ever grants root maintenance authority.
- Vite production and native release builds: passed.
- Full makepkg build, including check(): passed. A final rebuild is performed from the delivered source archive. Package installation on the host was intentionally not performed.
- Launcher/XML/CSP/capabilities/Polkit defaults and staged systemd unit syntax: passed.
- npm audit: 0 known vulnerabilities. RustSec: 0 known vulnerabilities, 1 unmaintained chrono lockfile warning (RUSTSEC-2026-0543, via serde_with; not present in the active Linux cargo tree). No warning was suppressed.
- Limited source credential-pattern scan: passed. This is not a comprehensive secret or security audit.

## Short local resource sample

Machine: CachyOS, COSMIC/Wayland, Intel i7-1185G7, about 15 GiB usable RAM, Btrfs, WebKitGTK 2.54.3. Release build, 2-second monitoring, visible dashboard, reduced-motion setting enabled. Other development activity was present.

Warm launch to accessible dashboard heading: 0.828 seconds. This measures a warm visible heading, not a certified cold full-data startup.

Over 20.00 seconds: parent CPU 2.00% of one core; whole process tree 5.15% of one core. Parent RSS 178.2 MiB; summed tree RSS 519.3 MiB across 3 processes. RSS sums double-count shared pages. These are local observations, not universal idle/performance guarantees; further memory/idle optimization remains appropriate.

The first sample exposed default thread enumeration and repeated GPU initialization. Explicit without_tasks() plus thread-local GPU handles reduced measured CPU work. Earlier values remain in TESTING.md rather than being hidden.

## Installation and start

Build recipe: packaging/arch/PKGBUILD; metadata: packaging/arch/.SRCINFO; package: packaging/arch/archpulse-0.1.0-2-x86_64.pkg.tar.zst. Source is a local tarball with an actual SHA-256 checksum. No installation hooks enable maintenance, change profiles, run updates or modify package sources.

Install deliberately with `sudo pacman -U /absolute/path/to/archpulse-0.1.0-2-x86_64.pkg.tar.zst`, then launch `archpulse`. Development start: build frontend and `cargo build --release --locked -p archpulse -p archpulse-daemon --features tauri/custom-protocol`, then `./target/release/archpulse` as a normal user.

## Remaining limitations and risks

Broad browser/AUR/developer/gaming cleaning, interactive package upgrades, kernel mutations, service mutations, performance profile writes, snapshot creation/rollback, automatic cleaning and desktop notifications are unimplemented. Many management views currently show native source output rather than complete graphical transaction management. No independent audit or full desktop/hardware matrix was available. Successful root Polkit authentication plus actual paccache deletion was intentionally not tested. See SECURITY_MODEL.md for advisory Pacman locking and same-UID trust assumptions. See THIRD_PARTY.md and THIRD_PARTY_NOTICES.txt for dependency declarations and collected notices, including packages without a separately named local license file.

## Design package refresh (0.1.0-2)

Includes Observatory visuals, documented in DESIGN.md. Native XWayland review at 800px and 1320px and ten isolated native UI checks passed. Original acceptance gaps above remain applicable. Host installation and source publication are tracked separately during delivery; neither implies completion of unimplemented product features.
