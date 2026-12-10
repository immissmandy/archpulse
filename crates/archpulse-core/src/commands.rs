//! Fixed executables and typed arguments; no shell and bounded captured output.
use crate::*;
use tokio::{
    io::AsyncReadExt,
    process::Command,
    time::{Duration, timeout},
};
#[derive(Debug, Clone, Copy)]
pub enum Query {
    Packages,
    Foreign,
    Orphans,
    Updates,
    Flatpaks,
    Services,
    UserServices,
    Failed,
    Startup,
    Journal,
    JournalBoots,
    Kernels,
    Network,
    Trim,
    Snapshots,
    Gaming,
    Power,
    Integrity,
}
pub async fn query(q: Query) -> Result<String> {
    let (exe, args, seconds): (&str, &[&str], u64) = match q {
        Query::Packages => ("/usr/bin/pacman", &["-Qi"], 30),
        Query::Foreign => ("/usr/bin/pacman", &["-Qm"], 20),
        Query::Orphans => ("/usr/bin/pacman", &["-Qdt"], 20),
        Query::Updates => ("/usr/bin/checkupdates", &[], 120),
        Query::Flatpaks => (
            "/usr/bin/flatpak",
            &["list", "--columns=application,name,version,size,origin"],
            30,
        ),
        Query::Services => (
            "/usr/bin/systemctl",
            &[
                "list-units",
                "--all",
                "--no-pager",
                "--plain",
                "--output=json",
            ],
            20,
        ),
        Query::UserServices => (
            "/usr/bin/systemctl",
            &[
                "--user",
                "list-units",
                "--all",
                "--no-pager",
                "--plain",
                "--output=json",
            ],
            20,
        ),
        Query::Failed => (
            "/usr/bin/systemctl",
            &["--failed", "--no-pager", "--plain", "--output=json"],
            20,
        ),
        Query::Startup => (
            "/usr/bin/systemd-analyze",
            &["--user", "blame", "--no-pager"],
            20,
        ),
        Query::Journal => ("/usr/bin/journalctl", &["--disk-usage"], 20),
        Query::JournalBoots => (
            "/usr/bin/journalctl",
            &["--list-boots", "--no-pager", "-n", "20"],
            20,
        ),
        Query::Kernels => ("/usr/bin/pacman", &["-Q"], 20),
        Query::Network => ("/usr/bin/ip", &["-json", "address", "show"], 10),
        Query::Trim => (
            "/usr/bin/systemctl",
            &["status", "fstrim.timer", "--no-pager"],
            10,
        ),
        Query::Snapshots => ("/usr/bin/snapper", &["list-configs", "--csvout"], 20),
        Query::Gaming => ("/usr/bin/gamemoded", &["-s"], 10),
        Query::Power => ("/usr/bin/powerprofilesctl", &["list"], 10),
        Query::Integrity => ("/usr/bin/pacman", &["-Dk"], 60),
    };
    if !std::path::Path::new(exe).is_file() {
        return Err(AppError::new("MissingDependency", exe));
    }
    let mut child = Command::new(exe)
        .args(args)
        .env("LC_ALL", "C")
        .env("SYSTEMD_PAGER", "")
        .env("PAGER", "cat")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true)
        .spawn()?;
    let mut out = child
        .stdout
        .take()
        .ok_or_else(|| AppError::new("InternalError", "stdout"))?
        .take(4 * 1024 * 1024 + 1);
    let mut err = child
        .stderr
        .take()
        .ok_or_else(|| AppError::new("InternalError", "stderr"))?
        .take(64 * 1024 + 1);
    let result = timeout(Duration::from_secs(seconds), async {
        let (mut a, mut b) = (vec![], vec![]);
        let (x, y) = tokio::join!(out.read_to_end(&mut a), err.read_to_end(&mut b));
        x?;
        y?;
        if a.len() > 4 * 1024 * 1024 || b.len() > 64 * 1024 {
            return Err(AppError::new("OperationConflict", "Output limit exceeded"));
        }
        let status = child.wait().await?;
        if !status.success()
            && !matches!(
                (q, status.code()),
                (Query::Updates, Some(2)) | (Query::Orphans, Some(1))
            )
        {
            return Err(AppError::new(
                "OperationFailed",
                String::from_utf8_lossy(&b),
            ));
        }
        Ok(String::from_utf8_lossy(&a).into_owned())
    })
    .await;
    result.map_err(|_| AppError::new("OperationTimeout", "Command exceeded time limit"))?
}
