use crate::*;
use rusqlite::{Connection, params};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
};
pub fn xdg(variable: &str, fallback: &str) -> Result<PathBuf> {
    if let Some(v) = std::env::var_os(variable) {
        let p = PathBuf::from(v);
        if p.is_absolute() {
            return Ok(p);
        }
    }
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .ok_or_else(|| AppError::new("InvalidConfiguration", "HOME unavailable"))?;
    Ok(home.join(fallback))
}
pub fn validate_owned_directory(path: &Path) -> Result<std::fs::File> {
    crate::cleaner::anchor(path)
}
/// Interprocess reservation shared by GUI maintenance and scheduled diagnosis.
pub fn maintenance_lock() -> Result<std::fs::File> {
    let directory = xdg("XDG_STATE_HOME", ".local/state")?.join("archpulse");
    fs::create_dir_all(&directory)?;
    let m = fs::symlink_metadata(&directory)?;
    if m.file_type().is_symlink() || !m.is_dir() {
        return Err(AppError::new("PermissionDenied", "Unsafe state directory"));
    }
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o700))?;
    lock_at(&directory)
}
fn lock_at(directory: &Path) -> Result<std::fs::File> {
    use std::os::{
        fd::AsRawFd,
        unix::fs::{MetadataExt, OpenOptionsExt},
    };
    let dir = crate::cleaner::anchor(directory)?;
    let path = PathBuf::from(format!("/proc/self/fd/{}", dir.as_raw_fd())).join("maintenance.lock");
    let file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW)
        .open(path)?;
    let m = file.metadata()?;
    if !m.is_file() || m.nlink() != 1 || m.mode() & 0o077 != 0 {
        return Err(AppError::new("PermissionDenied", "Unsafe maintenance lock"));
    }
    // SAFETY: valid owned descriptor; flock affects only this app's dedicated lock.
    if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
        return Err(AppError::new(
            "OperationConflict",
            "Another ArchPulse process is performing maintenance",
        ));
    }
    Ok(file)
}
pub struct Store {
    connection: Connection,
}
impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        let connection = Connection::open(path)?;
        connection.busy_timeout(std::time::Duration::from_secs(3))?;
        let version: i64 = connection.pragma_query_value(None, "user_version", |r| r.get(0))?;
        if version > 1 {
            return Err(AppError::new(
                "DatabaseError",
                "Database schema is newer than this application; refusing downgrade",
            ));
        }
        connection.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")?;
        if version == 0 {
            connection.execute_batch("BEGIN IMMEDIATE; CREATE TABLE settings(id INTEGER PRIMARY KEY CHECK(id=1), body TEXT NOT NULL); CREATE TABLE history(id INTEGER PRIMARY KEY, at INTEGER NOT NULL, category TEXT NOT NULL, body TEXT NOT NULL); CREATE INDEX history_at ON history(at); CREATE TABLE startup_backups(id TEXT PRIMARY KEY, body TEXT NOT NULL); PRAGMA user_version=1; COMMIT;")?;
        }

        let check: String = connection.query_row("PRAGMA quick_check", [], |r| r.get(0))?;
        if check != "ok" {
            return Err(AppError::new("DatabaseError", check));
        }
        Ok(Self { connection })
    }
    pub fn user() -> Result<Self> {
        let p = xdg("XDG_DATA_HOME", ".local/share")?.join("archpulse");
        fs::create_dir_all(&p)?;
        let metadata = fs::symlink_metadata(&p)?;
        if metadata.file_type().is_symlink() || !metadata.is_dir() {
            return Err(AppError::new(
                "PermissionDenied",
                "Application data directory must not be a symlink",
            ));
        }
        fs::set_permissions(&p, fs::Permissions::from_mode(0o700))?;
        let db = p.join("archpulse.db");
        if db
            .symlink_metadata()
            .is_ok_and(|m| m.file_type().is_symlink())
        {
            return Err(AppError::new(
                "PermissionDenied",
                "Database symlink rejected",
            ));
        }
        let store = Self::open(&db)?;
        fs::set_permissions(db, fs::Permissions::from_mode(0o600))?;
        Ok(store)
    }
    pub fn settings(&self) -> Result<Settings> {
        let s = self
            .connection
            .query_row("SELECT body FROM settings WHERE id=1", [], |r| {
                r.get::<_, String>(0)
            });
        match s {
            Ok(s) => {
                let v: Settings = serde_json::from_str(&s)
                    .map_err(|e| AppError::new("InvalidConfiguration", e))?;
                v.validate()?;
                Ok(v)
            }
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(Settings::default()),
            Err(e) => Err(e.into()),
        }
    }
    pub fn save_settings(&self, s: &Settings) -> Result<()> {
        s.validate()?;
        self.connection.execute(
            "INSERT INTO settings VALUES(1,?1) ON CONFLICT(id) DO UPDATE SET body=excluded.body",
            [serde_json::to_string(s).map_err(|e| AppError::new("InternalError", e))?],
        )?;
        Ok(())
    }
    pub fn record(&self, category: &str, value: &serde_json::Value) -> Result<()> {
        let days = self.settings()?.retention_days;
        let transaction = self.connection.unchecked_transaction()?;
        transaction.execute(
            "INSERT INTO history(at,category,body) VALUES(?1,?2,?3)",
            params![now() as i64, category, value.to_string()],
        )?;
        transaction.execute(
            "DELETE FROM history WHERE at < ?1",
            [now().saturating_sub(days as u64 * 86400) as i64],
        )?;
        transaction.commit()?;
        Ok(())
    }
    pub fn history(&self) -> Result<Vec<serde_json::Value>> {
        let mut s = self
            .connection
            .prepare("SELECT id,at,category,body FROM history ORDER BY id DESC LIMIT 1000")?;
        let rows = s.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
            ))
        })?;
        rows.map(|r|{let(id,at,category,body)=r?;Ok(serde_json::json!({"id":id,"at":at,"category":category,"detail":serde_json::from_str::<serde_json::Value>(&body).map_err(|e|AppError::new("DatabaseError",e))?}))}).collect()
    }
    pub fn backup(&self, backup: &crate::startup::Backup) -> Result<()> {
        self.connection.execute_batch(
            "CREATE TABLE IF NOT EXISTS startup_backups(id TEXT PRIMARY KEY, body TEXT NOT NULL)",
        )?;
        self.connection.execute(
            "INSERT INTO startup_backups(id,body) VALUES(?1,?2)",
            params![
                backup.id,
                serde_json::to_string(backup).map_err(|e| AppError::new("InternalError", e))?
            ],
        )?;
        Ok(())
    }
    pub fn backups(&self) -> Result<Vec<crate::startup::Backup>> {
        self.connection.execute_batch(
            "CREATE TABLE IF NOT EXISTS startup_backups(id TEXT PRIMARY KEY, body TEXT NOT NULL)",
        )?;
        let mut q = self
            .connection
            .prepare("SELECT body FROM startup_backups")?;
        let rows = q.query_map([], |r| r.get::<_, String>(0))?;
        rows.map(|r| serde_json::from_str(&r?).map_err(|e| AppError::new("DatabaseError", e)))
            .collect()
    }
    pub fn forget_backup(&self, id: &str) -> Result<()> {
        self.connection
            .execute("DELETE FROM startup_backups WHERE id=?1", [id])?;
        Ok(())
    }
    pub fn clear_history(&self) -> Result<()> {
        self.connection.execute("DELETE FROM history", [])?;
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refuses_future_schema() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("future.db");
        let connection = Connection::open(&path).unwrap();
        connection.pragma_update(None, "user_version", 99).unwrap();
        drop(connection);
        assert!(Store::open(&path).is_err());
        let connection = Connection::open(path).unwrap();
        let v: i64 = connection
            .pragma_query_value(None, "user_version", |r| r.get(0))
            .unwrap();
        assert_eq!(v, 99);
    }
    #[test]
    fn interprocess_reservation_releases() {
        let d = tempfile::Builder::new()
            .prefix(".archpulse-lock-")
            .tempdir_in(std::env::var_os("HOME").unwrap())
            .unwrap();
        let first = lock_at(d.path()).unwrap();
        assert_eq!(lock_at(d.path()).unwrap_err().code, "OperationConflict");
        drop(first);
        assert!(lock_at(d.path()).is_ok());
    }
    #[test]
    fn migrations_and_roundtrip() {
        let mut store = Store::open(Path::new(":memory:")).unwrap();
        let s = Settings {
            language: "de".into(),
            ..Settings::default()
        };
        store.save_settings(&s).unwrap();
        assert_eq!(store.settings().unwrap().language, "de");
        store
            .record("test", &serde_json::json!({"ok":true}))
            .unwrap();
        assert_eq!(store.history().unwrap().len(), 1);
        store.clear_history().unwrap();
        assert!(store.history().unwrap().is_empty());
        let _ = &mut store;
    }
}
