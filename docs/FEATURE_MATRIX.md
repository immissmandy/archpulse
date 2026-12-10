# Acceptance and implementation matrix — 0.1.0

This is the actual release scope, not a claim that the original full-product brief is complete.

| Product area | Implemented | Not implemented / blocked |
|---|---|---|
| Dashboard | Real CPU/RAM/filesystem/process/system data; 60-sample graph | Complete GPU/disk/network/battery graph suite, health score, update count |
| Smart Scan | Six real categories, progress, warnings, cancellation | Full 21-category scan, parallel priorities, resumable task queue |
| Deep Clean | Exact old-thumbnail plans, selection, dry run, deletion; root paccache adapter | Per-file administrative paccache preview; AUR, browsers, dev/gaming caches, tmpfiles, journal vacuum, trash |
| RAM | meminfo, MemAvailable, PSI, swap, RSS, reviewed Memory Boost process closing and measured available-memory delta | PSS, trends, swap/ZRAM/sysctl writes |
| Processes | Real search/sort/list, exact start-tick identity, same-user pidfd SIGTERM, expert double-confirmed SIGKILL | Tree, priority changes, per-process history |
| Performance | CPU driver/governor data and supported profile inspection | Profile/sysctl/boost/frequency mutation and undo |
| Gaming | Installed-tool detection, GameMode status | Library discovery, game launching, per-game/nested sessions, TDP |
| Startup | XDG entries, user overrides, persistent backup, conflict-checked restore; boot timings | systemd startup toggles, package ownership resolution |
| Services | System/user units, failed units, boot journal inspection | Start/stop/enable/disable, dependency graph, detailed per-unit logs |
| Storage | Mount capacity, bounded directory scan, largest files, type treemap, SHA-256 duplicate groups | Sunburst, open-in-file-manager, deletion of large files/duplicates, SMART/TRIM writes |
| Applications | Pacman/foreign/orphan and Flatpak information | GUI dependency transaction planner, install/remove, AppImage inventory |
| Updates | Explicit checkupdates with isolated database | Full upgrades, AUR/Flatpak upgrade, snapshot preflight, interactive conflicts |
| Kernels | Native package inventory available | Reliable kernel/bootloader/DKMS model, installation/removal |
| Network | Local interface/address data and transfer totals | Rate history, gateway/DNS/ping diagnostics, DNS cache mutation |
| Hardware | CPU/per-core/frequency, exposed sensors and optional GPU values | Validated AMD/NVIDIA matrix, SMART interpretation, handheld adapters |
| Battery | Exposed Linux power_supply fields | Charge-threshold writes, automatic profiles, health/runtime derivation |
| Health | Failed-unit/package DB/journal inspections | Full deterministic diagnostic rules, overall score, repairs |
| Privacy | Thumbnail cache only | History/cookie/site-data cleaning; security/audit logs intentionally excluded |
| Automation | Explicit daily/weekly/monthly user diagnosis timer, optional AC condition | Automated cleanup/update/snapshots, rich triggers/conditions/retries |
| Optimize Now | Scan → review → dry-run/delete workflow | Cross-engine one-click workflow, snapshot/rollback orchestration |
| Recovery | Autostart originals and safe undo, Snapper inspection | Snapshot create/delete/rollback and general config backups |
| History | SQLite, local search/detail/JSON export, retention, clear | CSV/human report, rich effect metrics for every future operation |
| Notifications/tray | Native tray open/quit with window fallback | Desktop notifications, tray maintenance/profile controls |
| Settings | Themes/accent, locale, motion, interval, retention, strict import/export | Rich exclusion/rule/profile settings and all specified categories |
| Security | Root separation, sender-bound Polkit, restricted IPC/CSP, limited cleaner | Independent audit, complete race/mount/PID test matrix |
| Quality | Automated core/UI/integration/native checks and Arch recipe | Full target hardware/desktop matrix, root success test, reproducible benchmark certification |

Unavailable functionality is an implementation limitation where stated. It must not be presented as complete merely because the navigation item exists. This release is useful for actual monitoring, inspection and conservative user maintenance; it is not yet a replacement for a complete Linux administration suite.
