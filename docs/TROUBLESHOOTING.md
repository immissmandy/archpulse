# Troubleshooting

- MissingDependency: install an optional tool through your normal package manager if desired; ArchPulse never silently installs it. No data available can also mean the driver does not expose a sensor.
- No native bridge: start the Tauri binary, not a browser tab. For plain debug builds start Vite; alternatively build with tauri/custom-protocol after the frontend build.
- GUI will not run as root: start as the desktop user. The helper handles its own narrow authorized task.
- D-Bus service missing: install the packaged daemon, system unit, bus configuration/activation file and Polkit policy. Development mode intentionally works without these. Do not weaken the bus or Polkit rules.
- Authorization cancelled: no maintenance success is reported. Ensure a functioning desktop Polkit authentication agent; denial is a regular outcome.
- Pacman lock exists: wait for the real transaction. Never remove the lock just to make a tool run.
- Unsafe cache ancestor or symlink: the cleaner deliberately rejects it. Do not chmod unrelated directories or move user data to force cleanup.
- FileChanged: rerun the scan for a new plan. Autostart recovery requires reviewing an external edit; ArchPulse will not overwrite it automatically.
- Timeout: the read-only subprocess is bounded. An administrative cache timeout may leave partial cache changes; inspect logs. Never claim rollback.
- systemctl --user unavailable: the diagnosis timer cannot be installed; unit files may already have been written. No automatic root fallback exists.
- Custom Pacman CacheDir: service write confinement supports the standard cache only. An administrator must audit any drop-in changes; do not grant broad filesystem writes.
- Tray absent: continue using the normal window and launcher. Closing the window exits; automatic user timers remain managed by systemd.
- GPU or battery absent: null/unavailable is normal. No unknown hardware register writes are attempted.
