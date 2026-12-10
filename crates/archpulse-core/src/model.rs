use serde::{Deserialize, Serialize};
use std::{
    fmt,
    time::{SystemTime, UNIX_EPOCH},
};
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
pub fn operation_id(prefix: &str) -> String {
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    format!(
        "{}-{}-{}-{}",
        prefix,
        now(),
        std::process::id(),
        COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    )
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppError {
    pub code: String,
    pub details: String,
    pub feature: String,
    pub changed: bool,
}
impl AppError {
    pub fn new(code: &str, details: impl ToString) -> Self {
        Self {
            code: code.into(),
            details: details.to_string(),
            feature: "archpulse".into(),
            changed: false,
        }
    }
}
impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.details)
    }
}
impl std::error::Error for AppError {}
impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self {
        Self::new("FilesystemError", e)
    }
}
impl From<rusqlite::Error> for AppError {
    fn from(e: rusqlite::Error) -> Self {
        Self::new("DatabaseError", e)
    }
}
pub type Result<T> = std::result::Result<T, AppError>;
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum CapabilityState {
    Supported,
    Unsupported,
    MissingDependency,
    PermissionRequired,
    TemporarilyUnavailable,
    ConflictDetected,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Capability {
    pub id: String,
    pub state: CapabilityState,
    pub reason: String,
    pub source: String,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Risk {
    Safe,
    Review,
    Advanced,
    Critical,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TaskStatus {
    Pending,
    WaitingForAuthorization,
    Running,
    Paused,
    Completed,
    CompletedWithWarnings,
    Failed,
    Cancelled,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub category: String,
    pub operation: String,
    pub status: TaskStatus,
    pub risk: Risk,
    pub completed_steps: usize,
    pub total_steps: usize,
    pub examined: usize,
    pub started_at: u64,
    pub finished_at: Option<u64>,
    pub cancellation_state: bool,
    pub warnings: Vec<String>,
    pub error: Option<AppError>,
    pub result: serde_json::Value,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub language: String,
    pub theme: String,
    pub accent: String,
    pub interval_ms: u64,
    pub reduced_motion: bool,
    pub expert: bool,
    pub retention_days: u32,
}
pub fn language_from_locale(locale: &str) -> String {
    let locale = locale.to_ascii_lowercase();
    if locale.starts_with("de") {
        "de".into()
    } else if locale.starts_with("pt") {
        "pt-BR".into()
    } else {
        "en".into()
    }
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            language: language_from_locale(
                &["LC_ALL", "LC_MESSAGES", "LANG"]
                    .into_iter()
                    .find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty()))
                    .unwrap_or_default(),
            ),
            theme: "dark".into(),
            accent: "#00D9FF".into(),
            interval_ms: 2000,
            reduced_motion: false,
            expert: false,
            retention_days: 90,
        }
    }
}
impl Settings {
    pub fn validate(&self) -> Result<()> {
        if !["de", "en", "pt-BR"].contains(&self.language.as_str())
            || !["dark", "light", "amoled", "arch", "cyberpunk", "system"]
                .contains(&self.theme.as_str())
            || !(1000..=60000).contains(&self.interval_ms)
            || !(1..=3650).contains(&self.retention_days)
            || self.accent.len() != 7
            || !self.accent.starts_with('#')
            || !self.accent[1..].bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Err(AppError::new("InvalidConfiguration", "Invalid settings"));
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn system_language_mapping() {
        assert_eq!(language_from_locale("de_DE.UTF-8"), "de");
        assert_eq!(language_from_locale("pt_BR.UTF-8"), "pt-BR");
        assert_eq!(language_from_locale("C.UTF-8"), "en");
    }
    #[test]
    fn imports_are_strict() {
        assert!(
            serde_json::from_str::<Settings>(r#"{"language":"en","authorize_root":true}"#).is_err()
        );
        let mut s = Settings {
            interval_ms: 0,
            ..Settings::default()
        };
        assert!(s.validate().is_err());
        s.interval_ms = 2000;
        s.accent = "😀aaa".into();
        assert!(s.validate().is_err());
    }
}
