# Testing and measured evidence

Development machine: CachyOS rolling, kernel 7.3.6-1-cachyos, Intel Core i7-1185G7, approximately 15 GiB usable RAM, Btrfs, COSMIC in a Wayland session. The initial native test explicitly used GDK_BACKEND=x11 (XWayland), not a separate Xorg desktop. Rust CLI 1.100.1, Cargo 1.100.1, Clippy 0.1.99, Node 24.22.3, GTK 3.24.52 and WebKitGTK 2.54.3.

## Automated checks

- Rust core: 25 unit tests passed, including parser units, settings imports, task transitions, inode/symlink/mtime/hardlink protections, expired plans, sparse allocated sizes, scope limits, SHA-256 grouping, schema downgrade refusal, interprocess flock, system-locale mapping, process/thread separation and pidfd process identity/termination.
- Rust integration: one parent integration test passed; it invokes its fixture child in a separate process with private XDG directories. The child is marked ignored for ordinary discovery, then explicitly executed by the parent. It verifies autostart prepare/backup/apply/conflict rejection/restore and persistent SQLite history. No test is silently skipped to claim success.
- Frontend: 8 Vitest/Testing Library tests cover real IPC contracts with explicitly separate fixtures, navigation, bounded history, scan/plan/dry-run/confirmation, settings language/theme, unavailable dependencies, read-only scheduling, process confirmation and dictionary/number handling.
- Native accessibility: actual Tauri application was launched using private XDG config/data/cache directories. Nine initial XWayland end-to-end checks passed: real metrics, actual scan completion, dry run retains fixture, confirmation blocks early deletion, exact fixture deletion, history, settings, optional dependency inspection and return to dashboard.
- Private D-Bus: actual daemon on a private bus passed Version, invalid retention rejection, fail-closed behavior when Polkit authority is unavailable, and a typed CheckAuthorization denial against a dedicated fixture authority that validates the system-bus-name subject and action. No authorization bypass or test-mode service interface exists.
- Production TypeScript/Vite build, Rust debug build, Clippy -D warnings, frontend ESLint and package configuration validation passed during development. Final build/package results are recorded below after artifact validation.
- npm audit reported zero known vulnerabilities at the time checked. A source-only common-key-pattern scan passed; it is not a full secret audit.

## Native fixture workflow

Build the standalone native app with tauri/custom-protocol. Create a private directory under your home with config, data, state and cache/thumbnails/normal. Add one old PNG-named fixture (`32 hex characters + .png`, older than seven days). For directory analysis create analyzer/a.txt and b.txt with equal contents, one other file, and optionally a hardlink. Start ArchPulse with XDG_CONFIG_HOME, XDG_DATA_HOME, XDG_STATE_HOME and XDG_CACHE_HOME pointing only into that directory. Run `ARCHPULSE_TEST_PID=<isolated-app-pid> python scripts/native-e2e.py /absolute/path/to/archpulse-fixture` with the application running in English. Requires Python GObject introspection and Atspi 2.0. This script uses the actual native UI and backend; it is not a WebDriver mock.

`tests/workflow.rs` creates and removes its own private fixtures. Process tests only signal a freshly spawned sleep child. Cleaning tests never target host cache or package files. D-Bus tests use a private bus and never obtain real root authorization. No automatic maintenance was enabled on the host.

## Unverified matrix and limitations

No separate Arch/KDE/GNOME installation, Xorg login session, dedicated AMD/NVIDIA hardware, multi-GPU system, ROG Ally/Steam Deck, ext4 installation, SMART/NVMe failure fixture or encrypted-drive matrix was available. COSMIC/XWayland runtime evidence must not be generalized to all desktops. Native Wayland also passed ten checks, including backend-persisted settings. WebKit did not expose EditableText on the directory input, so that native input workflow is explicitly recorded as unsupported by this automation; directory analysis itself passes core fixture tests.

No destructive root maintenance was run. Successful administrative Polkit authentication + real paccache removal remains untested. There is no independent security audit, mount-boundary race harness, adverse kernel fault injection, power-loss test or certified performance benchmark. Tauri WebDriver/WebKitWebDriver were unavailable; AT-SPI supplied native end-to-end coverage instead. Timer generation is tested; enabling real host timers is intentionally excluded from development tests.

## Final artifact validation

The complete check script passed: cargo fmt, Clippy -D warnings, workspace tests, ESLint, TypeScript, 8 frontend tests, Vite production build, standalone native build, packaging configuration and the limited source credential scan. The latest core suite has 25 unit tests plus the process-isolated autostart/SQLite integration workflow.

A full makepkg build (including its check() function) produced a locally unsigned x86_64 Arch package. The build used an isolated makepkg configuration with generic x86-64 C flags; host configuration was not changed and dependencies were not installed automatically (--nodeps). The package is rebuilt from the final source archive before delivery. No actual pacman installation/removal or root cache cleanup was tested on the host.

RustSec after migrating to zbus 6.6: **0 known vulnerabilities, 1 unmaintained warning** for chrono 0.4.45, RUSTSEC-2026-0543, referenced by serde_with in the resolved lockfile. It was not shown in the active Linux cargo tree. The warning remains documented rather than suppressed. npm audit: **0 known vulnerabilities** at the time checked. These checks are a database snapshot, not an assurance that every dependency is defect-free.

Systemd unit syntax was verified using a private copy whose ExecStart points at the built helper (the installed /usr/bin path intentionally does not exist on the development host). Desktop entry, XML, Polkit defaults, CSP and Tauri capability configuration passed checks. The final package inventory is checked separately.

## Resource measurements

An initial release sample showed 9.75% of one CPU core in the parent and 16.95% across the process tree over 20 seconds. Explicitly disabling sysinfo's default thread enumeration reduced that sample to 4.85% parent / 9.60% tree. Inspection then identified repeated GPU-driver initialization; thread-local GPU adapters retain the library state without unsafe Send. Final values are recorded in RELEASE_REPORT.md. Samples were taken on the development machine with other activity present; they are not cold-start or certified idle benchmarks. RSS totals double-count shared pages and must not be presented as private memory.
