//! XDG autostart inspection and reversible per-user Hidden=true overrides.
use crate::*;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
};
#[derive(Debug, Clone, Serialize)]
pub struct Autostart {
    pub id: String,
    pub name: String,
    pub exec: String,
    pub source: String,
    pub hidden: bool,
    pub desktop_scope: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Backup {
    pub id: String,
    pub original: Option<String>,
    pub original_mode: u32,
    pub expected: String,
    pub created_at: u64,
}
fn hash(s: &str) -> String {
    format!("{:x}", Sha256::digest(s.as_bytes()))
}
fn valid(id: &str) -> bool {
    id.ends_with(".desktop")
        && id.len() < 256
        && !id.starts_with('.')
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
}
fn directory() -> Result<PathBuf> {
    let p = storage::xdg("XDG_CONFIG_HOME", ".config")?.join("autostart");
    if !p.exists() {
        return Ok(p);
    }
    let mut current = PathBuf::from("/");
    for c in p.components() {
        if let std::path::Component::Normal(c) = c {
            current.push(c);
            let m = fs::symlink_metadata(&current)?;
            if m.file_type().is_symlink() || !m.is_dir() || m.mode() & 0o022 != 0 {
                return Err(AppError::new(
                    "PermissionDenied",
                    "Unsafe autostart ancestor",
                ));
            }
        }
    }
    Ok(p)
}
fn read_entry(path: &Path) -> Result<String> {
    let mut f = fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)?;
    if !f.metadata()?.is_file() || f.metadata()?.len() > 1024 * 1024 {
        return Err(AppError::new(
            "InvalidConfiguration",
            "Invalid desktop entry",
        ));
    }
    let mut s = String::new();
    use std::io::Read;
    f.read_to_string(&mut s)?;
    Ok(s)
}
fn fields(s: &str) -> BTreeMap<String, String> {
    let mut section = false;
    let mut values = BTreeMap::new();
    for l in s.lines() {
        if l.starts_with('[') {
            section = l.trim() == "[Desktop Entry]";
            continue;
        }
        if section && let Some((k, v)) = l.split_once('=') {
            values.insert(k.trim().into(), v.trim().into());
        }
    }
    values
}
pub fn list() -> Result<Vec<Autostart>> {
    let dirs = std::env::var("XDG_CONFIG_DIRS").unwrap_or_else(|_| "/etc/xdg".into());
    let mut roots: Vec<PathBuf> = dirs
        .split(':')
        .filter(|s| s.starts_with('/'))
        .map(|s| Path::new(s).join("autostart"))
        .collect();
    roots.reverse();
    roots.push(directory()?);
    let mut entries = BTreeMap::new();
    for root in roots {
        if let Ok(dir) = fs::read_dir(root) {
            for entry in dir.flatten() {
                let id = entry.file_name().to_string_lossy().into_owned();
                if !valid(&id) {
                    continue;
                }
                if let Ok(s) = read_entry(&entry.path()) {
                    let f = fields(&s);
                    entries.insert(
                        id.clone(),
                        Autostart {
                            id: id.clone(),
                            name: f.get("Name").cloned().unwrap_or(id),
                            exec: f.get("Exec").cloned().unwrap_or_default(),
                            source: entry.path().to_string_lossy().into(),
                            hidden: f.get("Hidden").is_some_and(|s| s == "true"),
                            desktop_scope: f.get("OnlyShowIn").cloned().unwrap_or_default(),
                        },
                    );
                }
            }
        }
    }
    Ok(entries.into_values().collect())
}
fn atomic(path: &Path, s: &str, mode: u32) -> Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| AppError::new("InvalidConfiguration", "Parent"))?;
    let dir = crate::cleaner::anchor(parent)?;
    use std::os::fd::AsRawFd;
    let anchored = PathBuf::from(format!("/proc/self/fd/{}", dir.as_raw_fd()));
    let temp = anchored.join(format!(".archpulse-{}-{}", std::process::id(), now()));
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&temp)?;
    f.write_all(s.as_bytes())?;
    f.set_permissions(fs::Permissions::from_mode(mode & 0o777))?;
    f.sync_all()?;
    let target = anchored.join(
        path.file_name()
            .ok_or_else(|| AppError::new("InvalidConfiguration", "Basename"))?,
    );
    fs::rename(&temp, target)?;
    dir.sync_all()?;
    Ok(())
}
pub fn prepare_disable(id: &str) -> Result<(Backup, String)> {
    if !valid(id) || !list()?.iter().any(|e| e.id == id) {
        return Err(AppError::new(
            "InvalidConfiguration",
            "Unknown autostart entry",
        ));
    }
    let directory = directory()?;
    fs::create_dir_all(&directory)?;
    let path = directory.join(id);
    let original = match read_entry(&path) {
        Ok(s) => Some(s),
        Err(e) if !path.exists() && e.code == "FilesystemError" => None,
        Err(e) => return Err(e),
    };
    let content = if let Some(s) = &original {
        let mut inside = false;
        let mut output = String::new();
        for line in s.lines() {
            if line.starts_with('[') {
                if inside {
                    output.push_str("Hidden=true\n");
                }
                inside = line.trim() == "[Desktop Entry]";
            }
            if inside && line.trim_start().starts_with("Hidden=") {
                continue;
            }
            output.push_str(line);
            output.push('\n');
        }
        if inside {
            output.push_str("Hidden=true\n");
        }
        output
    } else {
        "[Desktop Entry]\nType=Application\nName=ArchPulse override\nHidden=true\n".to_owned()
    };
    let original_mode = fs::symlink_metadata(&path)
        .map(|m| m.mode() & 0o777)
        .unwrap_or(0o600);
    Ok((
        Backup {
            id: id.into(),
            original,
            original_mode,
            expected: hash(&content),
            created_at: now(),
        },
        content,
    ))
}
pub fn apply_disable(backup: &Backup, content: &str) -> Result<()> {
    if !valid(&backup.id) || hash(content) != backup.expected {
        return Err(AppError::new(
            "InvalidConfiguration",
            "Invalid prepared override",
        ));
    }
    let path = directory()?.join(&backup.id);
    let current = if path.symlink_metadata().is_ok() {
        Some(read_entry(&path)?)
    } else {
        None
    };
    if current != backup.original {
        return Err(AppError::new(
            "FileChanged",
            "Entry changed before applying override",
        ));
    }
    atomic(&path, content, backup.original_mode)
}
pub fn restore(backup: &Backup) -> Result<()> {
    if !valid(&backup.id) {
        return Err(AppError::new("InvalidConfiguration", "Invalid backup id"));
    }
    let path = directory()?.join(&backup.id);
    let current = if path.symlink_metadata().is_ok() {
        Some(read_entry(&path)?)
    } else {
        None
    };
    // A prepared-but-not-applied backup or already-restored state is a safe no-op.
    if current == backup.original {
        return Ok(());
    }
    if current.as_ref().map(|s| hash(s)).as_deref() != Some(&backup.expected) {
        return Err(AppError::new(
            "FileChanged",
            "Autostart entry changed since ArchPulse modification",
        ));
    }
    if let Some(original) = &backup.original {
        atomic(&path, original, backup.original_mode)?;
    } else {
        let dir = crate::cleaner::anchor(&directory()?)?;
        use std::os::fd::AsRawFd;
        fs::remove_file(
            PathBuf::from(format!("/proc/self/fd/{}", dir.as_raw_fd())).join(&backup.id),
        )?;
        dir.sync_all()?;
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strict_desktop_ids() {
        assert!(!valid("../../etc/passwd.desktop"));
        assert!(!valid("x.desktop\n"));
        assert!(valid("org.example.App.desktop"));
    }
    #[test]
    fn ignores_exec_in_other_sections() {
        let f =
            fields("[Other]\nExec=wrong\n[Desktop Entry]\nName=App\nExec=/usr/bin/app --flag\n");
        assert_eq!(f["Exec"], "/usr/bin/app --flag");
    }
}
