# Architecture

`apps/desktop/src` contains React views, i18next dictionaries, bounded Zustand state, a typed Tauri bridge and lazy Recharts views. Tauri capabilities permit only local event listening. No JavaScript shell/filesystem plugin is installed. `src-tauri` validates command selection, holds exact cleaning plans, serializes conflicting maintenance and stores history.

`crates/archpulse-core` deliberately groups small modules in one crate instead of publishing empty crates per product label:

| Module | Responsibility |
|---|---|
| model | Serial data types, errors, strict settings validation |
| system | /proc, /sys, sysinfo measurements and capability inventory |
| commands | Fixed read-only executable/argument adapters; bounded output and timeout |
| tasks | Serial scan steps, state transitions, cancellation and progress |
| cleaner | Thumbnail rule, descriptor anchoring, plans, quarantine and deletion |
| analyzer | Bounded directory size/type/duplicate analysis |
| startup | XDG entries and reversible user overrides |
| scheduler | Validated read-only systemd diagnosis units |
| storage | SQLite migration, integrity check, settings, history and recovery records |

`crates/archpulse-daemon` is a separate system-bus process. It accepts no frontend path, executable, UID, arbitrary profile or arbitrary unit. It delegates fixed paccache retention after Polkit authorization. Its systemd unit confines writes to the default Pacman cache and private temporary directory.

Monitoring emits `metrics` events at a configured 1–60 second interval, with 30 seconds when document visibility is false. Frontend history is capped at 60 samples. Scan events are emitted on completed steps rather than artificial timer percentages. IO-heavy scan steps are serial, limiting scan concurrency to one. The backend maintenance reservation blocks scan/clean/schedule/autostart/privileged-cache conflicts within the app instance and a dedicated flock serializes maintenance across instances.

Data flow: native sources → typed Rust snapshot/task → local Tauri IPC → Zustand → accessible UI. Mutations reverse direction through fixed backend commands; frontend confirmation is never the privilege boundary.
