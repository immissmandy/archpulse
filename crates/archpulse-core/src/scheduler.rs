//! Read-only scheduled diagnostics. Never authorizes cleaning or root operations.
use crate::*;
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Schedule {
    pub enabled: bool,
    pub frequency: String,
    pub ac_only: bool,
}
impl Schedule {
    pub fn validate(&self) -> Result<()> {
        if !["daily", "weekly", "monthly"].contains(&self.frequency.as_str()) {
            return Err(AppError::new("InvalidConfiguration", "Unknown calendar"));
        }
        Ok(())
    }
    pub fn units(&self, exe: &std::path::Path) -> Result<(String, String)> {
        self.validate()?;
        let s = exe
            .to_str()
            .ok_or_else(|| AppError::new("InvalidConfiguration", "Executable path"))?;
        if !exe.is_absolute()
            || !s
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"/_-.".contains(&c))
        {
            return Err(AppError::new(
                "InvalidConfiguration",
                "Unsafe systemd executable path",
            ));
        }
        Ok((
            format!(
                "[Unit]\nDescription=ArchPulse read-only diagnosis\n{}\n[Service]\nType=oneshot\nExecStart={} --scheduled-diagnosis\nNoNewPrivileges=yes\nPrivateTmp=yes\n",
                if self.ac_only {
                    "ConditionACPower=true"
                } else {
                    ""
                },
                s
            ),
            format!(
                "[Unit]\nDescription=ArchPulse diagnosis schedule\n[Timer]\nOnCalendar={}\nPersistent=true\nRandomizedDelaySec=15m\n[Install]\nWantedBy=timers.target\n",
                self.frequency
            ),
        ))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn injection_rejected() {
        let s = Schedule {
            enabled: true,
            frequency: "weekly\nExecStart=evil".into(),
            ac_only: true,
        };
        assert!(s.validate().is_err());
        let s = Schedule {
            frequency: "weekly".into(),
            ..s
        };
        assert!(s.units(std::path::Path::new("/tmp/a%h")).is_err());
        assert!(
            s.units(std::path::Path::new("/usr/bin/archpulse"))
                .unwrap()
                .1
                .contains("OnCalendar=weekly")
        );
    }
}
