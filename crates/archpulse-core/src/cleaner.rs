//! Conservative thumbnail-only cleaner. Plans never grant authority over arbitrary paths.
use crate::*;
use serde::{Deserialize, Serialize};
use std::{
    ffi::CString,
    fs::{self, File},
    os::{
        fd::{AsRawFd, FromRawFd},
        unix::{ffi::OsStrExt, fs::MetadataExt},
    },
    path::{Component, Path},
};
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Candidate {
    pub name: String,
    pub bytes: u64,
    pub allocated: u64,
    pub inode: u64,
    pub device: u64,
    pub modified: i64,
    pub modified_ns: i64,
    pub changed: i64,
    pub changed_ns: i64,
    pub uid: u32,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plan {
    pub id: String,
    pub created_at: u64,
    pub root: String,
    pub files: Vec<Candidate>,
    pub estimated_bytes: u64,
    pub examined: usize,
    pub risk: Risk,
    pub reversible: bool,
}
#[derive(Debug, Clone, Serialize)]
pub struct CleanResult {
    pub removed: usize,
    pub estimated_bytes: u64,
    pub available_before: u64,
    pub available_after: u64,
    pub measured_available_delta: i128,
    pub skipped: Vec<String>,
}
fn c(s: &std::ffi::OsStr) -> Result<CString> {
    CString::new(s.as_bytes()).map_err(|_| AppError::new("InvalidConfiguration", "NUL in path"))
}
fn opened(fd: i32) -> Result<File> {
    if fd < 0 {
        Err(std::io::Error::last_os_error().into())
    } else {
        // SAFETY: fd is a new owned descriptor from open/openat.
        Ok(unsafe { File::from_raw_fd(fd) })
    }
}
fn at(parent: &File, name: &str, flags: i32) -> Result<File> {
    let n = c(name.as_ref())?; // SAFETY: valid directory descriptor, NUL-terminated name, no creation flags.
    opened(unsafe {
        libc::openat(
            parent.as_raw_fd(),
            n.as_ptr(),
            flags | libc::O_CLOEXEC | libc::O_NOFOLLOW,
        )
    })
}
/// Open every component without following symlinks, retaining the final directory descriptor.
pub(crate) fn anchor(path: &Path) -> Result<File> {
    if !path.is_absolute() {
        return Err(AppError::new(
            "InvalidConfiguration",
            "Absolute path required",
        ));
    }
    let mut dir = File::open("/")?;
    for part in path.components() {
        match part {
            Component::RootDir => {}
            Component::Normal(n) => {
                let n = n
                    .to_str()
                    .ok_or_else(|| AppError::new("InvalidConfiguration", "Non UTF-8 path"))?;
                dir = at(&dir, n, libc::O_DIRECTORY | libc::O_RDONLY)?;
                let m = dir.metadata()?;
                if m.mode() & 0o022 != 0 {
                    return Err(AppError::new(
                        "PermissionDenied",
                        "Group/world writable ancestor",
                    ));
                }
            }
            _ => return Err(AppError::new("InvalidConfiguration", "Traversal rejected")),
        }
    }
    let m = dir.metadata()?;
    if m.uid() != uid() {
        return Err(AppError::new(
            "PermissionDenied",
            "Cache is not owned by current user",
        ));
    }
    Ok(dir)
}
fn uid() -> u32 {
    // SAFETY: geteuid has no preconditions.
    unsafe { libc::geteuid() }
}
fn fingerprint(name: String, m: &fs::Metadata) -> Candidate {
    Candidate {
        name,
        bytes: m.len(),
        allocated: m.blocks() * 512,
        inode: m.ino(),
        device: m.dev(),
        modified: m.mtime(),
        modified_ns: m.mtime_nsec(),
        changed: m.ctime(),
        changed_ns: m.ctime_nsec(),
        uid: m.uid(),
    }
}
fn safe_name(n: &str) -> bool {
    n.len() == 36 && n.ends_with(".png") && n[..32].bytes().all(|b| b.is_ascii_hexdigit())
}
fn eligible(m: &fs::Metadata, device: u64, t: u64) -> bool {
    m.is_file()
        && m.uid() == uid()
        && m.nlink() == 1
        && m.dev() == device
        && m.mtime() >= 0
        && t.saturating_sub(m.mtime() as u64) >= 7 * 86400
}
pub fn plan(root: &Path) -> Result<Plan> {
    let dir = anchor(root)?;
    let device = dir.metadata()?.dev();
    let mut files = vec![];
    let mut examined = 0;
    let t = now();
    for entry in fs::read_dir(format!("/proc/self/fd/{}", dir.as_raw_fd()))? {
        let entry = entry?;
        examined += 1;
        if examined > 100_000 {
            return Err(AppError::new(
                "OperationConflict",
                "Thumbnail limit exceeded",
            ));
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if !safe_name(&name) {
            continue;
        }
        if let Ok(f) = at(&dir, &name, libc::O_RDONLY | libc::O_NONBLOCK) {
            let m = f.metadata()?;
            if eligible(&m, device, t) {
                files.push(fingerprint(name, &m));
            }
        }
    }
    let estimated_bytes = files.iter().map(|f| f.allocated).sum();
    Ok(Plan {
        id: operation_id("plan"),
        created_at: t,
        root: root.to_string_lossy().into(),
        files,
        estimated_bytes,
        examined,
        risk: Risk::Safe,
        reversible: false,
    })
}
fn available(dir: &File) -> Result<u64> {
    let mut stat = std::mem::MaybeUninit::<libc::statvfs>::uninit(); // SAFETY: writable output pointer and valid fd; read only on success.
    if unsafe { libc::fstatvfs(dir.as_raw_fd(), stat.as_mut_ptr()) } != 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    let stat = unsafe { stat.assume_init() };
    Ok(stat.f_bavail.saturating_mul(stat.f_frsize))
}
/// Mutation requires a backend-held plan and explicit selected basenames. Quarantine then
/// revalidate before unlink; changed objects are retained, never silently deleted.
pub fn execute(plan: &Plan, selected: &[String], dry_run: bool) -> Result<CleanResult> {
    execute_inner(plan, selected, dry_run).map_err(|mut e| {
        if !dry_run && e.code == "FilesystemError" {
            e.changed = true;
        }
        e
    })
}
fn execute_inner(plan: &Plan, selected: &[String], dry_run: bool) -> Result<CleanResult> {
    if now().saturating_sub(plan.created_at) > 300 {
        return Err(AppError::new("FileChanged", "Plan expired"));
    }
    if selected.len() > plan.files.len() {
        return Err(AppError::new("InvalidConfiguration", "Invalid selection"));
    }
    let dir = anchor(Path::new(&plan.root))?;
    let before = available(&dir)?;
    let mut result = CleanResult {
        removed: 0,
        estimated_bytes: 0,
        available_before: before,
        available_after: before,
        measured_available_delta: 0,
        skipped: vec![],
    };
    let mut names = std::collections::HashSet::new();
    for name in selected {
        if !names.insert(name) || !safe_name(name) {
            return Err(AppError::new(
                "InvalidConfiguration",
                "Duplicate or invalid filename",
            ));
        }
        let expected = plan
            .files
            .iter()
            .find(|f| &f.name == name)
            .ok_or_else(|| AppError::new("InvalidConfiguration", "File not in plan"))?;
        let file = match at(&dir, name, libc::O_RDONLY | libc::O_NONBLOCK) {
            Ok(f) => f,
            Err(_) => {
                result.skipped.push(name.clone());
                continue;
            }
        };
        let m = file.metadata()?;
        if fingerprint(name.clone(), &m) != *expected || !eligible(&m, dir.metadata()?.dev(), now())
        {
            result.skipped.push(name.clone());
            continue;
        }
        if dry_run {
            result.estimated_bytes += expected.allocated;
            continue;
        }
        // A private quarantine name avoids recursive deletion and keeps replacement objects recoverable.
        let qname = format!(".archpulse-{}-{}", std::process::id(), expected.inode);
        let q = c(qname.as_ref())?;
        // SAFETY: descriptor anchored directory, validated name; mode only grants owner access.
        if unsafe { libc::mkdirat(dir.as_raw_fd(), q.as_ptr(), 0o700) } != 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        let quarantine = at(&dir, &qname, libc::O_RDONLY | libc::O_DIRECTORY)?;
        let source = c(name.as_ref())?;
        let dest = c("item".as_ref())?;
        // SAFETY: both descriptors owned; RENAME_NOREPLACE prevents overwriting an existing object.
        if unsafe {
            libc::renameat2(
                dir.as_raw_fd(),
                source.as_ptr(),
                quarantine.as_raw_fd(),
                dest.as_ptr(),
                libc::RENAME_NOREPLACE,
            )
        } != 0
        {
            result.skipped.push(name.clone());
            continue;
        }
        let moved = at(&quarantine, "item", libc::O_RDONLY | libc::O_NONBLOCK);
        let valid = moved
            .as_ref()
            .ok()
            .and_then(|f| f.metadata().ok())
            .is_some_and(|m| {
                m.ino() == expected.inode
                    && m.dev() == expected.device
                    && m.len() == expected.bytes
                    && m.mtime() == expected.modified
                    && m.mtime_nsec() == expected.modified_ns
                    && m.uid() == expected.uid
                    && m.nlink() == 1
                    && m.is_file()
            });
        if !valid {
            result
                .skipped
                .push(format!("{name}: changed; retained in {qname}/item"));
            continue;
        }
        // SAFETY: fixed basename in a freshly created owner-only quarantine, validated immediately above.
        if unsafe { libc::unlinkat(quarantine.as_raw_fd(), dest.as_ptr(), 0) } != 0 {
            let mut e = AppError::from(std::io::Error::last_os_error());
            e.changed = true;
            return Err(e);
        }
        drop(moved);
        drop(file);
        result.removed += 1;
        result.estimated_bytes += expected.allocated;
        // SAFETY: only remove now-empty quarantine directory; never recursive.
        if unsafe { libc::unlinkat(dir.as_raw_fd(), q.as_ptr(), libc::AT_REMOVEDIR) } != 0 {
            result
                .skipped
                .push(format!("Empty quarantine retained: {qname}"));
        }
    }
    result.available_after = available(&dir)?;
    result.measured_available_delta = result.available_after as i128 - before as i128;
    Ok(result)
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::{PermissionsExt, symlink};
    use tempfile::tempdir;
    fn fixture() -> (tempfile::TempDir, std::path::PathBuf, String) {
        let d = tempdir().unwrap(); // /tmp is intentionally unsafe as ancestor; isolated fixtures live in private HOME.
        let base = std::env::var_os("HOME").unwrap();
        let d = tempfile::Builder::new()
            .prefix(".archpulse-test-")
            .tempdir_in(base)
            .unwrap_or(d);
        fs::set_permissions(d.path(), fs::Permissions::from_mode(0o700)).unwrap();
        let p = d.path().join("thumbs");
        fs::create_dir(&p).unwrap();
        let n = format!("{}.png", "a".repeat(32));
        fs::write(p.join(&n), b"fixture").unwrap();
        File::options()
            .write(true)
            .open(p.join(&n))
            .unwrap()
            .set_times(std::fs::FileTimes::new().set_modified(
                std::time::UNIX_EPOCH + std::time::Duration::from_secs(now() - 8 * 86400),
            ))
            .unwrap();
        (d, p, n)
    }
    #[test]
    fn dry_run_then_delete() {
        let (_d, p, n) = fixture();
        let plan = plan(&p).unwrap();
        assert_eq!(plan.files.len(), 1);
        assert_eq!(
            execute(&plan, std::slice::from_ref(&n), true)
                .unwrap()
                .removed,
            0
        );
        assert!(p.join(&n).exists());
        assert_eq!(
            execute(&plan, std::slice::from_ref(&n), false)
                .unwrap()
                .removed,
            1
        );
        assert!(!p.join(n).exists());
    }
    #[test]
    fn symlink_swap_is_rejected() {
        let (_d, p, n) = fixture();
        let plan = plan(&p).unwrap();
        let protected = p.join("important");
        fs::write(&protected, b"safe").unwrap();
        fs::remove_file(p.join(&n)).unwrap();
        symlink(&protected, p.join(&n)).unwrap();
        assert_eq!(execute(&plan, &[n], false).unwrap().removed, 0);
        assert_eq!(fs::read(protected).unwrap(), b"safe");
    }
    #[test]
    fn changed_and_traversal_rejected() {
        let (_d, p, n) = fixture();
        let plan = plan(&p).unwrap();
        fs::write(p.join(&n), b"changed-content").unwrap();
        assert_eq!(execute(&plan, &[n], false).unwrap().removed, 0);
        assert!(execute(&plan, &["../important".into()], false).is_err());
        assert!(anchor(&p.join("../thumbs")).is_err());
    }
    #[test]
    fn expired_and_duplicate_selection_rejected() {
        let (_d, p, n) = fixture();
        let mut plan = plan(&p).unwrap();
        assert!(execute(&plan, &[n.clone(), n.clone()], false).is_err());
        plan.created_at = now() - 301;
        assert_eq!(execute(&plan, &[n], false).unwrap_err().code, "FileChanged");
    }
    #[test]
    fn allocated_size_distinguishes_sparse_file() {
        let (_d, p, n) = fixture();
        let f = File::options().write(true).open(p.join(&n)).unwrap();
        f.set_len(16 * 1024 * 1024).unwrap();
        f.set_times(std::fs::FileTimes::new().set_modified(
            std::time::UNIX_EPOCH + std::time::Duration::from_secs(now() - 8 * 86400),
        ))
        .unwrap();
        let plan = plan(&p).unwrap();
        assert_eq!(plan.files[0].bytes, 16 * 1024 * 1024);
        assert!(plan.files[0].allocated < plan.files[0].bytes);
    }
    #[test]
    fn hardlinks_are_excluded() {
        let (_d, p, n) = fixture();
        fs::hard_link(p.join(n), p.join("other")).unwrap();
        assert!(plan(&p).unwrap().files.is_empty());
    }
    #[test]
    fn ancestor_symlink_is_rejected() {
        let (d, p, _) = fixture();
        let link = d.path().join("link");
        symlink(p, &link).unwrap();
        assert!(plan(&link).is_err());
    }
}
