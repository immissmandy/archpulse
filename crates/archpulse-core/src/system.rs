use crate::*;
use serde::Serialize;
use std::{collections::BTreeMap, fs, path::Path};
use sysinfo::{
    Components, Disks, Gpus, Networks, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind,
};
#[derive(Debug, Clone, Serialize)]
pub struct Process {
    pub pid: u32,
    pub start_time: u64,
    pub identity: Option<String>,
    pub can_signal: bool,
    pub parent: Option<u32>,
    pub name: String,
    pub cpu: f32,
    pub memory: u64,
    pub status: String,
    pub user: Option<String>,
    pub executable: Option<String>,
}
#[derive(Debug, Clone, Serialize)]
pub struct Volume {
    pub name: String,
    pub mount: String,
    pub filesystem: String,
    pub total: u64,
    pub available: u64,
    pub removable: bool,
}
#[derive(Debug, Clone, Serialize)]
pub struct Sensor {
    pub name: String,
    pub temperature: Option<f32>,
    pub critical: Option<f32>,
}
#[derive(Debug, Clone, Serialize)]
pub struct Network {
    pub name: String,
    pub received: u64,
    pub transmitted: u64,
    pub total_received: u64,
    pub total_transmitted: u64,
}
#[derive(Debug, Clone, Serialize)]
pub struct Battery {
    pub name: String,
    pub values: BTreeMap<String, String>,
}
#[derive(Debug, Clone, Serialize)]
pub struct Gpu {
    pub model: Option<String>,
    pub vendor: Option<String>,
    pub usage: Option<f32>,
    pub total_memory: Option<u64>,
    pub used_memory: Option<u64>,
}
#[derive(Debug, Clone, Serialize)]
pub struct Snapshot {
    pub timestamp: u64,
    pub distribution: String,
    pub kernel: String,
    pub hostname: String,
    pub desktop: String,
    pub session: String,
    pub cpu_model: String,
    pub cpu: f32,
    pub cores: Vec<f32>,
    pub frequency: u64,
    pub uptime: u64,
    pub memory: BTreeMap<String, u64>,
    pub pressure: String,
    pub swap: String,
    pub volumes: Vec<Volume>,
    pub processes: Vec<Process>,
    pub sensors: Vec<Sensor>,
    pub gpus: Vec<Gpu>,
    pub networks: Vec<Network>,
    pub batteries: Vec<Battery>,
    pub hardware: BTreeMap<String, String>,
    pub capabilities: Vec<Capability>,
}
pub fn read(path: impl AsRef<Path>) -> String {
    fs::read_to_string(path)
        .unwrap_or_default()
        .trim()
        .to_owned()
}
pub fn parse_meminfo(s: &str) -> BTreeMap<String, u64> {
    s.lines()
        .filter_map(|line| {
            let (k, v) = line.split_once(':')?;
            let mut fields = v.split_whitespace();
            let n = fields.next()?.parse::<u64>().ok()?;
            if fields.next() != Some("kB") {
                return None;
            } // Page counts are not byte quantities.
            Some((k.to_owned(), n.saturating_mul(1024)))
        })
        .collect()
}
pub fn parse_os(s: &str) -> BTreeMap<String, String> {
    s.lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once('='))
        .map(|(k, v)| {
            (
                k.to_owned(),
                v.trim_matches('"').trim_matches('\'').to_owned(),
            )
        })
        .collect()
}
// GPU driver handles are thread-affine (!Send). Retain them on the sampling worker,
// rather than repeatedly initializing Vulkan/NVML or asserting unsafe Send.
thread_local! { static GPU_ADAPTER:std::cell::RefCell<Option<Gpus>>=std::cell::RefCell::new(Gpus::new().ok()); }
fn sample_gpus() -> Vec<Gpu> {
    GPU_ADAPTER.with(|adapter| {
        let mut adapter = adapter.borrow_mut();
        let Some(gpus) = adapter.as_mut() else {
            return vec![];
        };
        gpus.refresh(true);
        gpus.iter()
            .map(|g| Gpu {
                model: g.model().map(str::to_owned),
                vendor: g.vendor().map(str::to_owned),
                usage: g.usage(),
                total_memory: g.total_memory(),
                used_memory: g.used_memory(),
            })
            .collect()
    })
}
pub struct Monitor {
    system: System,
    networks: Option<Networks>,
    components: Option<Components>,
}
impl Monitor {
    pub fn new() -> Result<Self> {
        Ok(Self {
            system: System::new().map_err(|e| AppError::new("InternalError", e))?,
            networks: Networks::new_with_refreshed_list().ok(),
            components: Components::new_with_refreshed_list().ok(),
        })
    }
}
impl Monitor {
    pub fn sample(&mut self) -> Snapshot {
        self.system.refresh_cpu_all();
        self.system.refresh_memory();
        self.system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing()
                .without_tasks()
                .with_memory()
                .with_cpu()
                .with_exe(UpdateKind::OnlyIfNotSet)
                .with_user(UpdateKind::OnlyIfNotSet),
        );
        if let Some(n) = &mut self.networks {
            n.refresh(true);
        }
        if let Some(c) = &mut self.components {
            c.refresh(true);
        }
        let os = parse_os(&read("/etc/os-release"));
        let protected = crate::process::ancestors();
        let mut processes: Vec<_> = self
            .system
            .processes()
            .iter()
            .map(|(pid, p)| Process {
                pid: pid.as_u32(),
                start_time: p.start_time(),
                identity: crate::process::identity(pid.as_u32()),
                can_signal: crate::process::allowed(
                    pid.as_u32(),
                    &p.name().to_string_lossy(),
                    &protected,
                ),
                parent: p.parent().map(|p| p.as_u32()),
                name: p.name().to_string_lossy().into(),
                cpu: p.cpu_usage(),
                memory: p.memory(),
                status: format!("{:?}", p.status()),
                user: p.user_id().map(|u| format!("{u:?}")),
                executable: p.exe().map(|p| p.to_string_lossy().into()),
            })
            .collect();
        processes.sort_by_key(|p| std::cmp::Reverse(p.memory));
        let volumes = Disks::new_with_refreshed_list()
            .ok()
            .iter()
            .flat_map(|d| d.iter())
            .map(|d| Volume {
                name: d.name().to_string_lossy().into(),
                mount: d.mount_point().to_string_lossy().into(),
                filesystem: d.file_system().to_string_lossy().into(),
                total: d.total_space(),
                available: d.available_space(),
                removable: d.is_removable(),
            })
            .collect();
        let sensors = self
            .components
            .iter()
            .flat_map(|c| c.iter())
            .map(|c| Sensor {
                name: c.label().into(),
                temperature: c.temperature(),
                critical: c.critical(),
            })
            .collect();
        let networks = self
            .networks
            .iter()
            .flat_map(|n| n.iter())
            .map(|(n, d)| Network {
                name: n.to_string_lossy().into_owned(),
                received: d.received(),
                transmitted: d.transmitted(),
                total_received: d.total_received(),
                total_transmitted: d.total_transmitted(),
            })
            .collect();
        let mut batteries = vec![];
        if let Ok(entries) = fs::read_dir("/sys/class/power_supply") {
            for e in entries.flatten() {
                if read(e.path().join("type")) == "Battery" {
                    let values = [
                        "status",
                        "capacity",
                        "energy_now",
                        "energy_full",
                        "energy_full_design",
                        "power_now",
                        "cycle_count",
                        "charge_control_start_threshold",
                        "charge_control_end_threshold",
                    ]
                    .into_iter()
                    .filter_map(|k| {
                        let v = read(e.path().join(k));
                        (!v.is_empty()).then(|| (k.into(), v))
                    })
                    .collect();
                    batteries.push(Battery {
                        name: e.file_name().to_string_lossy().into(),
                        values,
                    });
                }
            }
        }
        let hardware = [
            ("vendor", "/sys/class/dmi/id/sys_vendor"),
            ("product", "/sys/class/dmi/id/product_name"),
            (
                "governor",
                "/sys/devices/system/cpu/cpufreq/policy0/scaling_governor",
            ),
            (
                "driver",
                "/sys/devices/system/cpu/cpufreq/policy0/scaling_driver",
            ),
            (
                "governors",
                "/sys/devices/system/cpu/cpufreq/policy0/scaling_available_governors",
            ),
            ("swappiness", "/proc/sys/vm/swappiness"),
        ]
        .into_iter()
        .map(|(k, p)| (k.into(), read(p)))
        .collect();
        Snapshot {
            timestamp: now(),
            distribution: os
                .get("PRETTY_NAME")
                .cloned()
                .unwrap_or_else(|| "Linux".into()),
            kernel: System::kernel_version().unwrap_or_default(),
            hostname: System::host_name().unwrap_or_default(),
            desktop: std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default(),
            session: std::env::var("XDG_SESSION_TYPE").unwrap_or_default(),
            cpu_model: self
                .system
                .cpus()
                .first()
                .map(|c| c.brand().into())
                .unwrap_or_default(),
            cpu: self.system.global_cpu_usage(),
            cores: self.system.cpus().iter().map(|c| c.usage()).collect(),
            frequency: self
                .system
                .cpus()
                .first()
                .map(|c| c.frequency())
                .unwrap_or_default(),
            uptime: System::uptime().unwrap_or_default(),
            memory: parse_meminfo(&read("/proc/meminfo")),
            pressure: read("/proc/pressure/memory"),
            swap: read("/proc/swaps"),
            volumes,
            processes,
            sensors,
            gpus: sample_gpus(),
            networks,
            batteries,
            hardware,
            capabilities: capabilities(),
        }
    }
}
pub fn capabilities() -> Vec<Capability> {
    let mut caps = vec![];
    for (id, path) in [
        ("pacman", "/usr/bin/pacman"),
        ("checkupdates", "/usr/bin/checkupdates"),
        ("flatpak", "/usr/bin/flatpak"),
        ("yay", "/usr/bin/yay"),
        ("paru", "/usr/bin/paru"),
        ("snapper", "/usr/bin/snapper"),
        ("paccache", "/usr/bin/paccache"),
        ("gamemoded", "/usr/bin/gamemoded"),
        ("gamescope", "/usr/bin/gamescope"),
        ("mangohud", "/usr/bin/mangohud"),
        ("powerprofilesctl", "/usr/bin/powerprofilesctl"),
        ("smartctl", "/usr/bin/smartctl"),
    ] {
        let ok = Path::new(path).is_file();
        caps.push(Capability {
            id: id.into(),
            state: if ok {
                CapabilityState::Supported
            } else {
                CapabilityState::MissingDependency
            },
            reason: if ok {
                "Executable detected; operation prerequisites checked separately"
            } else {
                "Optional executable missing"
            }
            .into(),
            source: path.into(),
        });
    }
    caps.push(Capability {
        id: "systemd".into(),
        state: if Path::new("/run/systemd/system").exists() {
            CapabilityState::Supported
        } else {
            CapabilityState::Unsupported
        },
        reason: "Runtime detection".into(),
        source: "/run/systemd/system".into(),
    });
    for id in [
        "tdp-write",
        "gpu-profile-write",
        "kernel-removal",
        "browser-history-clean",
        "automatic-updates",
    ] {
        caps.push(Capability {
            id: id.into(),
            state: CapabilityState::Unsupported,
            reason: "No audited write adapter in this release; operation blocked".into(),
            source: "ArchPulse safety policy".into(),
        });
    }
    caps
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_real_units() {
        let m = parse_meminfo("MemTotal: 42 kB\nMemAvailable: 4 kB\ninvalid");
        assert_eq!(m["MemTotal"], 43008);
        assert_eq!(m["MemAvailable"], 4096);
    }
    #[test]
    fn does_not_treat_page_counts_as_bytes() {
        let m = parse_meminfo("MemTotal: 42 kB\nHugePages_Total: 8\n");
        assert_eq!(m["MemTotal"], 43008);
        assert!(!m.contains_key("HugePages_Total"));
    }
    #[test]
    fn does_not_enumerate_threads_as_programs() {
        let (id_tx, id_rx) = std::sync::mpsc::channel();
        let (done_tx, done_rx) = std::sync::mpsc::channel();
        let worker = std::thread::spawn(move || {
            // SAFETY: gettid has no preconditions.
            let tid = unsafe { libc::syscall(libc::SYS_gettid) } as u32;
            id_tx.send(tid).unwrap();
            done_rx.recv().unwrap();
        });
        let tid = id_rx.recv().unwrap();
        let snapshot = Monitor::new().unwrap().sample();
        done_tx.send(()).unwrap();
        worker.join().unwrap();
        assert!(
            snapshot
                .processes
                .iter()
                .any(|p| p.pid == std::process::id())
        );
        assert!(!snapshot.processes.iter().any(|p| p.pid == tid));
    }
    #[test]
    fn parses_distribution() {
        assert_eq!(
            parse_os("ID=cachyos\nPRETTY_NAME=\"CachyOS Linux\"")["ID"],
            "cachyos"
        );
    }
}
