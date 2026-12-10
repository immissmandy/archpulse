# SQLite schema

User data location: `$XDG_DATA_HOME/archpulse/archpulse.db`, fallback `~/.local/share/archpulse/archpulse.db`. Application directory mode 0700, database mode 0600. WAL and foreign keys enabled; busy timeout three seconds; quick_check on open. The user data directory must be trusted and not shared with a different UID.

Schema v1 migration creates settings(id INTEGER PRIMARY KEY CHECK id=1, body TEXT), history(id INTEGER PRIMARY KEY, at INTEGER, category TEXT, body TEXT), history_at index and startup_backups(id TEXT PRIMARY KEY, body TEXT). All settings bodies are decoded and revalidated. Recovery records contain only supported autostart data, not passwords or browser databases.

History is ordered newest first, at most 1000 rows returned. Retention is 1..3650 days, default 90, applied on record insertion. Clearing own history leaves recovery records intact. JSON export happens locally in the WebView. Filesystem paths in explicitly exported reports can be personal; review before sharing.

A corrupt database fails with an explicit error. There is no silent reset, automatic repair, encrypted database or arbitrary future-schema migration. Before manually replacing a database, close ArchPulse and preserve the DB plus -wal/-shm files together. No privileged daemon state is read from this user database.
