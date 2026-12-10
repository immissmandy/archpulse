//! Same-user process termination via pidfd, with exact /proc start-tick identity.
use crate::*;
use serde::Serialize;
use std::{
    collections::HashSet,
    fs,
    os::{
        fd::{AsRawFd, FromRawFd},
        unix::fs::MetadataExt,
    },
};
pub fn parse_stat(s: &str) -> Option<(u32, String)> {
    let (_, tail) = s.rsplit_once(')')?;
    let fields: Vec<_> = tail.split_whitespace().collect();
    Some((
        fields.get(1)?.parse().ok()?,
        fields.get(19)?.parse::<u64>().ok()?.to_string(),
    ))
}
pub fn identity(pid: u32) -> Option<String> {
    parse_stat(&fs::read_to_string(format!("/proc/{pid}/stat")).ok()?).map(|(_, ticks)| ticks)
}
pub fn ancestors() -> HashSet<u32> {
    let mut out = HashSet::new();
    let mut pid = std::process::id();
    for _ in 0..128 {
        if pid <= 1 || !out.insert(pid) {
            break;
        }
        let Some((parent, _)) = fs::read_to_string(format!("/proc/{pid}/stat"))
            .ok()
            .and_then(|s| parse_stat(&s))
        else {
            break;
        };
        pid = parent;
    }
    out.insert(1);
    out
}
fn critical(name: &str) -> bool {
    [
        "systemd",
        "dbus-daemon",
        "dbus-broker",
        "kwin_wayland",
        "kwin_x11",
        "gnome-shell",
        "plasmashell",
        "cosmic-comp",
        "sway",
        "Hyprland",
        "Xorg",
        "pipewire",
        "wireplumber",
        "archpulse",
        "polkit",
        "gnome-keyring-daemon",
        "gpg-agent",
        "ssh-agent",
        "Xwayland",
        "ksmserver",
        "kded6",
        "cosmic-session",
        "xfce4-session",
        "cinnamon-session",
    ]
    .iter()
    .any(|critical| name == *critical || (critical.len() > 15 && name == &critical[..15]))
        || name.starts_with("xdg-desktop-")
}
pub fn allowed(pid: u32, name: &str, protected: &HashSet<u32>) -> bool {
    if pid <= 1 || pid > i32::MAX as u32 || protected.contains(&pid) || critical(name) {
        return false;
    } // SAFETY: geteuid has no preconditions.
    let uid = unsafe { libc::geteuid() };
    uid != 0 && fs::metadata(format!("/proc/{pid}")).is_ok_and(|m| m.uid() == uid)
}
#[derive(Debug, Serialize)]
pub struct Termination {
    pub pid: u32,
    pub force: bool,
    pub exited: bool,
    pub available_before: Option<u64>,
    pub available_after: Option<u64>,
    pub measured_memory_delta: Option<i128>,
}
pub fn terminate(pid: u32, expected: &str, force: bool) -> Result<Termination> {
    if expected.is_empty() || expected.len() > 24 || !expected.bytes().all(|b| b.is_ascii_digit()) {
        return Err(AppError::new(
            "InvalidConfiguration",
            "Invalid process identity",
        ));
    }
    // SAFETY: pid and flags are scalar syscall arguments. Never signal by a reused PID.
    let fd = unsafe { libc::syscall(libc::SYS_pidfd_open, pid, 0) };
    if fd < 0 {
        return Err(AppError::new(
            "UnsupportedHardware",
            std::io::Error::last_os_error(),
        ));
    }
    // SAFETY: pidfd_open returned a fresh owned file descriptor.
    let pidfd = unsafe { std::fs::File::from_raw_fd(fd as i32) };
    let name = system::read(format!("/proc/{pid}/comm"));
    if !allowed(pid, &name, &ancestors()) {
        return Err(AppError::new(
            "PermissionDenied",
            "Only noncritical programs owned by your user may be closed",
        ));
    }
    if identity(pid).as_deref() != Some(expected) {
        return Err(AppError::new(
            "FileChanged",
            "Process identity changed; refresh the list",
        ));
    }
    let before = system::parse_meminfo(&system::read("/proc/meminfo"))
        .get("MemAvailable")
        .copied();
    // SAFETY: valid pidfd, fixed signal, null optional siginfo, zero flags.
    if unsafe {
        libc::syscall(
            libc::SYS_pidfd_send_signal,
            pidfd.as_raw_fd(),
            if force { libc::SIGKILL } else { libc::SIGTERM },
            std::ptr::null::<libc::siginfo_t>(),
            0,
        )
    } < 0
    {
        return Err(AppError::new(
            "OperationFailed",
            std::io::Error::last_os_error(),
        ));
    }
    let mut poll = libc::pollfd {
        fd: pidfd.as_raw_fd(),
        events: libc::POLLIN,
        revents: 0,
    }; // SAFETY: one valid mutable pollfd, bounded wait for actual process exit.
    let exited = unsafe { libc::poll(&mut poll, 1, 3000) } > 0 && poll.revents & libc::POLLIN != 0;
    let after = system::parse_meminfo(&system::read("/proc/meminfo"))
        .get("MemAvailable")
        .copied();
    Ok(Termination {
        pid,
        force,
        exited,
        available_before: before,
        available_after: after,
        measured_memory_delta: before.zip(after).map(|(a, b)| b as i128 - a as i128),
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn protects_kernel_truncated_session_names() {
        assert!(critical("gnome-keyring-d"));
        assert!(critical("xdg-desktop-por"));
        assert!(critical("gnome-shell"));
        assert!(!critical("sleep"));
    }
    #[test]
    fn parses_comm_with_spaces_and_parentheses() {
        let mut fields = vec!["S".to_owned(), "42".into()];
        fields.extend((0..17).map(|_| "0".into()));
        fields.push("12345".into());
        assert_eq!(
            parse_stat(&format!("99 (strange ) comm) {}", fields.join(" "))),
            Some((42, "12345".into()))
        );
    }
    #[test]
    fn rejects_critical_and_stale_identity_then_closes_fixture() {
        let mut child = std::process::Command::new("/usr/bin/sleep")
            .arg("30")
            .spawn()
            .unwrap();
        let pid = child.id();
        let ticks = identity(pid).unwrap(); // Never touch any process other than this owned fixture child.
        // SAFETY: geteuid has no preconditions.
        if unsafe { libc::geteuid() } == 0 {
            assert_eq!(
                terminate(pid, &ticks, false).unwrap_err().code,
                "PermissionDenied"
            );
            child.kill().unwrap();
            child.wait().unwrap();
            return;
        }
        assert_eq!(terminate(pid, "0", false).unwrap_err().code, "FileChanged");
        assert!(child.try_wait().unwrap().is_none());
        let result = terminate(pid, &ticks, false).unwrap();
        assert!(result.exited);
        child.wait().unwrap();
        assert!(
            terminate(
                std::process::id(),
                &identity(std::process::id()).unwrap(),
                true
            )
            .is_err()
        );
    }
}
