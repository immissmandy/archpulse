# Automation

Automatic maintenance starts disabled. The UI can create `archpulse-diagnosis.service` and `.timer` under `$XDG_CONFIG_HOME/systemd/user`. Calendar is exactly daily, weekly or monthly. Optional ConditionACPower=true skips when AC is absent. Persistent=true catches missed runs and RandomizedDelaySec=15m spreads load.

The unit runs the current ArchPulse executable with `--scheduled-diagnosis`. This path is absolute and limited to alphanumeric / _ - . characters; systemd specifiers/newlines/argument injection are rejected. The process does not start GTK. It executes the same read-only scan and stores a local report. No cache deletion, package changes, process termination or profile change can be authorized by this schedule. Unit files are atomically written and systemctl --user daemon-reload plus enable/disable --now is checked. A systemctl error reports that unit files may already have changed.

The executable must remain at its configured path. For a stable schedule use the installed `/usr/bin/archpulse`, not a movable development build. Disable at any time using the UI or `systemctl --user disable --now archpulse-diagnosis.timer`.

CPU/disk/gaming/update conditions, startup/login triggers, threshold triggers, automatic root maintenance, backoff/retry are not implemented. A dedicated flock prevents overlapping ArchPulse maintenance. A conflict fails explicitly; no unbounded retry is scheduled. User timers require the user's systemd manager; execution after logout requires separately configured user lingering and is not enabled by ArchPulse.
