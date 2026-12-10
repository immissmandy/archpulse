//! Bounded read-only directory analysis. Never follows symlinks or crosses devices.
use crate::*;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashSet},
    fs::{self, File},
    io::Read,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
};
#[derive(Debug, Clone, Serialize)]
pub struct Entry {
    pub path: String,
    pub bytes: u64,
    pub allocated: u64,
}
#[derive(Debug, Clone, Serialize)]
pub struct Analysis {
    pub root: String,
    pub examined: usize,
    pub logical_bytes: u64,
    pub allocated_bytes: u64,
    pub largest: Vec<Entry>,
    pub extensions: BTreeMap<String, u64>,
    pub duplicates: Vec<Vec<Entry>>,
    pub warnings: Vec<String>,
    pub truncated: bool,
}
pub fn analyze(path: &Path, cancel: &tasks::Cancellation) -> Result<Analysis> {
    let root = path.canonicalize()?;
    let home = storage::xdg("HOME", "")?.canonicalize()?;
    if !root.starts_with(&home) || root == home.parent().unwrap_or(Path::new("/")) {
        return Err(AppError::new(
            "PermissionDenied",
            "Analysis is limited to your home directory",
        ));
    }
    let meta = fs::metadata(&root)?;
    if !meta.is_dir() {
        return Err(AppError::new("InvalidConfiguration", "Directory required"));
    }
    let device = meta.dev();
    let mut result = Analysis {
        root: root.to_string_lossy().into(),
        examined: 0,
        logical_bytes: 0,
        allocated_bytes: 0,
        largest: vec![],
        extensions: BTreeMap::new(),
        duplicates: vec![],
        warnings: vec![],
        truncated: false,
    };
    let mut stack = vec![(root.clone(), 0)];
    let mut inodes = HashSet::new();
    let mut by_size: BTreeMap<u64, Vec<(PathBuf, u64, i64, i64)>> = BTreeMap::new();
    while let Some((dir, depth)) = stack.pop() {
        if cancel.cancelled() {
            return Err(AppError::new("OperationCancelled", "Analysis cancelled"));
        }
        if depth > 32 {
            result.truncated = true;
            continue;
        }
        let entries = match fs::read_dir(&dir) {
            Ok(e) => e,
            Err(e) => {
                if result.warnings.len() < 100 {
                    result.warnings.push(format!("{}: {e}", dir.display()));
                }
                continue;
            }
        };
        for entry in entries.flatten() {
            result.examined += 1;
            if result.examined >= 50000 {
                result.truncated = true;
                stack.clear();
                break;
            }
            let path = entry.path();
            let m = match fs::symlink_metadata(&path) {
                Ok(m) => m,
                Err(_) => continue,
            };
            if m.dev() != device || m.file_type().is_symlink() {
                continue;
            }
            if m.is_dir() {
                stack.push((path, depth + 1));
                continue;
            }
            if !m.is_file() || !inodes.insert((m.dev(), m.ino())) {
                continue;
            }
            result.logical_bytes = result.logical_bytes.saturating_add(m.len());
            result.allocated_bytes = result.allocated_bytes.saturating_add(m.blocks() * 512);
            let extension = path
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("∅")
                .to_lowercase();
            if result.extensions.len() < 500 || result.extensions.contains_key(&extension) {
                *result.extensions.entry(extension).or_default() += m.len();
            }
            let e = Entry {
                path: path.to_string_lossy().into(),
                bytes: m.len(),
                allocated: m.blocks() * 512,
            };
            result.largest.push(e);
            result.largest.sort_by_key(|e| std::cmp::Reverse(e.bytes));
            result.largest.truncate(100);
            if m.len() > 0 && m.len() <= 256 * 1024 * 1024 {
                by_size.entry(m.len()).or_default().push((
                    path,
                    m.ino(),
                    m.mtime(),
                    m.mtime_nsec(),
                ));
            }
        }
    }
    let mut budget = 512u64 * 1024 * 1024;
    for (size, entries) in by_size.into_iter().filter(|(_, v)| v.len() > 1) {
        let mut hashes: BTreeMap<Vec<u8>, Vec<Entry>> = BTreeMap::new();
        for (path, inode, mtime, ns) in entries {
            if cancel.cancelled() {
                return Err(AppError::new("OperationCancelled", "Hashing cancelled"));
            }
            if size > budget {
                result.truncated = true;
                continue;
            }
            budget -= size;
            use std::os::unix::fs::OpenOptionsExt;
            let mut f = match File::options()
                .read(true)
                .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
                .open(&path)
            {
                Ok(f) => f,
                Err(_) => continue,
            };
            let before = f.metadata()?;
            if !before.is_file()
                || before.dev() != device
                || before.ino() != inode
                || before.mtime() != mtime
                || before.mtime_nsec() != ns
                || before.len() != size
            {
                continue;
            }
            let mut hash = Sha256::new();
            let mut buffer = [0u8; 65536];
            let mut bytes_read = 0u64;
            loop {
                let n = f.read(&mut buffer)?;
                if n == 0 {
                    break;
                }
                bytes_read += n as u64;
                if bytes_read > size {
                    break;
                }
                hash.update(&buffer[..n]);
            }
            let after = f.metadata()?;
            if bytes_read != size
                || after.ctime() != before.ctime()
                || after.ctime_nsec() != before.ctime_nsec()
                || after.len() != size
            {
                continue;
            }
            hashes
                .entry(hash.finalize().to_vec())
                .or_default()
                .push(Entry {
                    path: path.to_string_lossy().into(),
                    bytes: size,
                    allocated: after.blocks() * 512,
                });
        }
        result
            .duplicates
            .extend(hashes.into_values().filter(|v| v.len() > 1));
    }
    Ok(result)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn duplicates_and_hardlinks() {
        let d = tempfile::Builder::new()
            .prefix(".archpulse-analysis-")
            .tempdir_in(std::env::var_os("HOME").unwrap())
            .unwrap();
        fs::write(d.path().join("a"), b"same").unwrap();
        fs::write(d.path().join("b"), b"same").unwrap();
        fs::hard_link(d.path().join("a"), d.path().join("hardlink")).unwrap();
        std::os::unix::fs::symlink("/etc", d.path().join("link")).unwrap();
        let r = analyze(d.path(), &tasks::Cancellation::default()).unwrap();
        assert_eq!(r.logical_bytes, 8);
        assert_eq!(r.duplicates.len(), 1);
        assert_eq!(r.duplicates[0].len(), 2);
    }
    #[test]
    fn cancellation_and_scope() {
        let c = tasks::Cancellation::default();
        c.cancel();
        assert!(analyze(Path::new("/etc"), &c).is_err());
        assert!(analyze(&PathBuf::from(std::env::var_os("HOME").unwrap()), &c).is_err());
    }
}
