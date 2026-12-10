# Recovery

Autostart undo is implemented. Before applying an override, ArchPulse persists original content (or absence), original mode, intended output SHA-256 and timestamp. The original source in /etc/xdg is never modified. A prepared-but-not-applied record can be safely restored as a no-op. After an override, recovery only proceeds when current content still matches the expected ArchPulse output; an external modification produces FileChanged.

Restoration puts back original content/mode atomically or removes the newly created user override. Backup records live separately from activity history, so clearing history does not silently delete recovery data. Review/restore overrides before deleting the entire application database.

Thumbnail deletion and package-cache deletion are irreversible. Regeneration/redownload is not undo. A retained quarantine object is not automatically deleted again.

The Recovery Center can inspect Snapper configurations if available. Snapshot creation, deletion and rollback are unimplemented and blocked; no snapshot is claimed on unsupported filesystems. Even a real local snapshot would not replace an independent backup against physical disk failure.
