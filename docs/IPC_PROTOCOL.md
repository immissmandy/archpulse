# IPC protocol 0.1

All Tauri calls are local. Commands: terminate_process, snapshot, settings, save_settings, visibility, history, clear_history, query, scan, cancel_scan, clean, analyze_directory, autostart, startup_backups, disable_autostart, restore_autostart, daemon_status, trim_package_cache, schedule.

`query.kind` is mapped exhaustively to fixed executables/arguments; unknown values produce InvalidConfiguration. No arbitrary executable/path/arguments are accepted. `clean` accepts selected basenames and dry_run; its plan/root come from backend-held scan state. `analyze_directory` accepts a read-only home-scoped directory; it is not a file mutation endpoint. `save_settings` rejects unknown fields/ranges. `disable_autostart`/`restore_autostart` accept validated known IDs, not paths or file content.

`metrics` emits a complete serialized Snapshot, configured interval 1000..60000 ms (hidden: 30000 ms). `task` emits Task state on completed scan checks. Progress is completed_steps/total_steps. Cancel marks cancellation and waits until the current bounded query finishes; no query is killed in the middle by the cancellation button.

Task states are typed. The current runner exercises Pending, Running, Completed, CompletedWithWarnings and Cancelled. Pausing, priorities, root authorization task events and arbitrary queued workflows are not implemented. Query output is capped at 4 MiB stdout/64 KiB stderr and queries have timeouts.

Errors contain code, technical details, feature and whether changes may remain. Known codes include InvalidConfiguration, MissingDependency, PermissionDenied, OperationConflict, OperationCancelled, FileChanged, FilesystemError and DatabaseError; operation-specific failures/timeouts retain their details. UI translates explanatory prose while external tool output remains technical source data.

D-Bus protocol is listed in SECURITY_MODEL.md. The caller cannot supply a UID/Polkit subject. There is no production test bypass or remote HTTP system API.

`terminate_process(pid, identity, force)` uses pidfd_open and pidfd_send_signal. It checks exact /proc start ticks, current effective user ownership, a critical-session denylist and the application ancestor chain. Root, other users and critical processes are rejected. Force maps only to SIGKILL, normal close to SIGTERM; no arbitrary signal or command is accepted. A bounded pidfd poll reports observed exit separately from signal delivery.
