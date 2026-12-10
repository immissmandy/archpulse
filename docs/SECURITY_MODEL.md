# Security model

## Privileged API

System bus name/interface `org.archpulse.Maintenance1`, object `/org/archpulse/Maintenance1`.

- `Version() -> string`: no mutation, no authorization.
- `TrimPackageCache(keep: u32) -> string`: accepts only 3–20. Acquires daemon operation mutex, obtains sender unique bus name from the message header, calls PolicyKit CheckAuthorization using subject `system-bus-name`, action `org.archpulse.package-cache`, interaction flag 1. Denial/error fails closed. Checks `/var/lib/pacman/db.lck`. Runs fixed `/usr/bin/paccache -r -k N` through coreutils timeout (120 seconds, SIGTERM followed by group SIGKILL after five seconds), null stdin and a clean environment. A 150-second outer watchdog remains as a last resort. Logs operation ID, sender and outcome to journald.

Polkit policy: inactive/remote callers denied; active local sessions require `auth_admin` for each call. There is no `auth_admin_keep`, sudoers mutation, password handling or authorization import. System-bus policy only root can own the service name. Installation does not grant automatic cleaning.

The service unit uses ProtectSystem=strict, ProtectHome, NoNewPrivileges, no capabilities, private devices/tmp, AF_UNIX only and kernel protection directives. Only `/var/cache/pacman/pkg` is writable in the host filesystem. Custom configured cache locations outside that path fail rather than escape sandboxing.

## User operations

Thumbnail plans are generated from the backend-derived `$XDG_CACHE_HOME/thumbnails/normal`; the frontend submits selected basenames, never replacement roots or plans. Every ancestor is opened O_DIRECTORY|O_NOFOLLOW, group/world-writable ancestors rejected, final directory must belong to effective UID. Candidates are regular, same-device, same-UID, one-hardlink PNG names with seven-day minimum age. Execution uses a backend-held plan <=300 seconds old and validates device/inode/size/mtime/ctime/nanoseconds. Each object moves with renameat2(RENAME_NOREPLACE) into a fresh mode-0700 quarantine. Only a revalidated regular file inside quarantine is unlinked; changed objects remain for manual inspection. No recursive deletion, mount traversal or root authority occurs.

Autostart writes are limited to validated desktop basenames in the user's autostart directory. System originals stay unchanged. Original content and intended output hash are persisted before applying the override. Restore checks the hash; changed third-party content blocks undo. Files are written atomically through an anchored directory and synced. Config imports deny unknown fields and cannot include authorizations.

User process closing uses pidfd and exact start ticks. Only noncritical same-UID programs can be targeted; root use, other-user targets and the app ancestor chain are denied. SIGTERM is the default; expert SIGKILL requires another GUI confirmation. Neither operation promises to preserve unsaved data or undo termination.

## Residual limitations

- Administrative paccache maintenance currently confirms a retention policy, not an exact per-file transaction preview. It is not included in automatic maintenance or Optimize Now. A full administrative preview/revalidation model remains a release gap.


- Same-UID malicious processes are outside the protection boundary. Linux cannot atomically unlink a named file conditional on an inode equality check; private quarantine narrows the name race, and no privileged generic cleaner exists.
- Pacman's lock is advisory. A new transaction could begin after the cache lock check. The helper does not lock or change Pacman's database; it only removes older cached archives. It is not a general package transaction coordinator.
- A timed-out helper may have removed some cache files. Errors must not imply rollback. Manual inspection may be necessary.
- User maintenance and scheduled diagnosis share a dedicated flock reservation under XDG_STATE_HOME/archpulse. A daemon mutex separately serializes root cache calls. These locks do not coordinate unrelated third-party package tools; prepared user plans still revalidate.
- User SQLite/XDG parents are trusted; database encryption and adversarial same-UID DB tampering are not addressed. Import validation does not trust UI-provided plans.
- Read-only directory analysis is bounded, skips observed symlinks and devices, but does not constitute a security boundary against a hostile concurrent same-UID filesystem mutator.
- There has been no independent security audit or successful root mutation test on the development host. See TESTING.md for exact evidence.
