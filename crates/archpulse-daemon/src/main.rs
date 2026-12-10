//! One narrowly scoped administrative operation. No path, command or UID from caller.
use std::collections::HashMap;
use tokio::sync::Mutex;
use zbus::{Connection, Proxy, Variant, interface, message::Header};
struct Maintenance {
    lock: Mutex<()>,
}
#[interface(name = "org.archpulse.Maintenance1")]
impl Maintenance {
    async fn version(&self) -> String {
        env!("CARGO_PKG_VERSION").into()
    }
    async fn trim_package_cache(
        &self,
        keep: u32,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> zbus::fdo::Result<String> {
        if !(3..=20).contains(&keep) {
            return Err(zbus::fdo::Error::InvalidArgs("Keep must be 3..20".into()));
        }
        let _guard = self
            .lock
            .try_lock()
            .map_err(|_| zbus::fdo::Error::Failed("OperationConflict".into()))?;
        let sender = header
            .sender()
            .ok_or_else(|| zbus::fdo::Error::AccessDenied("No sender".into()))?;
        let proxy = Proxy::new(
            connection,
            "org.freedesktop.PolicyKit1",
            "/org/freedesktop/PolicyKit1/Authority",
            "org.freedesktop.PolicyKit1.Authority",
        )
        .await
        .map_err(failed)?;
        let mut subject = HashMap::new();
        subject.insert("name", Variant::from(sender.as_str()));
        let details: HashMap<&str, &str> = HashMap::new();
        let (authorized, _, _): (bool, bool, HashMap<String, String>) = proxy
            .call(
                "CheckAuthorization",
                &(
                    ("system-bus-name", subject),
                    "org.archpulse.package-cache",
                    details,
                    1u32,
                    "",
                ),
            )
            .await
            .map_err(failed)?;
        if !authorized {
            return Err(zbus::fdo::Error::AccessDenied(
                "AuthorizationCancelled".into(),
            ));
        }
        if std::path::Path::new("/var/lib/pacman/db.lck").exists() {
            return Err(zbus::fdo::Error::Failed("PackageManagerLocked".into()));
        }
        // paccache handles configured CacheDir; retain >=3 versions, no package removal.
        // Pacman lock is advisory: another transaction can start later. This operation only
        // removes older cache artifacts; no pacman database or installed file is modified.
        let id = archpulse_core::operation_id("cache");
        tracing::info!(operation=%id,caller=%sender,keep,"Authorized cache maintenance");
        let output = tokio::time::timeout(
            std::time::Duration::from_secs(150),
            tokio::process::Command::new("/usr/bin/timeout")
                .args([
                    "--signal=TERM",
                    "--kill-after=5s",
                    "120s",
                    "/usr/bin/paccache",
                    "-r",
                    "-k",
                    &keep.to_string(),
                ])
                .env_clear()
                .env("PATH", "/usr/bin")
                .env("LC_ALL", "C")
                .stdin(std::process::Stdio::null())
                .kill_on_drop(true)
                .output(),
        )
        .await
        .map_err(|_| zbus::fdo::Error::Failed("OperationTimeout; inspect package cache".into()))?
        .map_err(failed)?;
        if !output.status.success() {
            tracing::error!(operation=%id,"Cache maintenance failed");
            return Err(zbus::fdo::Error::Failed(
                String::from_utf8_lossy(&output.stderr)
                    .chars()
                    .take(4096)
                    .collect(),
            ));
        }
        tracing::info!(operation=%id,"Cache maintenance completed");
        Ok(serde_json::json!({"id":id,"status":"Completed","output":String::from_utf8_lossy(&output.stdout)}).to_string())
    }
}
fn failed(e: impl std::fmt::Display) -> zbus::fdo::Error {
    zbus::fdo::Error::Failed(e.to_string())
}
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();
    let _connection = zbus::connection::Builder::system()
        .name("org.archpulse.Maintenance1")
        .serve_at(
            "/org/archpulse/Maintenance1",
            Maintenance {
                lock: Mutex::new(()),
            },
        )
        .build()
        .await?;
    std::future::pending::<()>().await;
    Ok(())
}
