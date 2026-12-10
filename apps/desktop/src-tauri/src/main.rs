#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use archpulse_core::{
    cleaner::{CleanResult, Plan},
    storage::Store,
    system::{Monitor, Snapshot},
    tasks::Cancellation,
    *,
};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, AtomicU64, Ordering},
};
use tauri::{Emitter, Manager, State};
struct Backend {
    monitor: Mutex<Monitor>,
    store: Mutex<Store>,
    plan: Mutex<Option<Plan>>,
    busy: Arc<AtomicBool>,
    cancel: Mutex<Option<Cancellation>>,
    interval: AtomicU64,
    visible: AtomicBool,
}
fn lock<T>(m: &Mutex<T>) -> Result<std::sync::MutexGuard<'_, T>> {
    m.lock()
        .map_err(|_| AppError::new("InternalError", "State lock poisoned"))
}
#[tauri::command]
fn snapshot(state: State<Backend>) -> Result<Snapshot> {
    Ok(lock(&state.monitor)?.sample())
}
#[tauri::command]
fn settings(state: State<Backend>) -> Result<Settings> {
    lock(&state.store)?.settings()
}
#[tauri::command]
fn save_settings(state: State<Backend>, settings: Settings) -> Result<()> {
    settings.validate()?;
    lock(&state.store)?.save_settings(&settings)?;
    state
        .interval
        .store(settings.interval_ms, Ordering::Relaxed);
    Ok(())
}
#[tauri::command]
fn visibility(state: State<Backend>, visible: bool) {
    state.visible.store(visible, Ordering::Relaxed);
}
#[tauri::command]
fn history(state: State<Backend>) -> Result<Vec<serde_json::Value>> {
    lock(&state.store)?.history()
}
#[tauri::command]
fn clear_history(state: State<Backend>) -> Result<()> {
    lock(&state.store)?.clear_history()
}
#[tauri::command]
async fn query(kind: String) -> Result<String> {
    use commands::Query::*;
    let q = match kind.as_str() {
        "packages" => Packages,
        "foreign" => Foreign,
        "orphans" => Orphans,
        "updates" => Updates,
        "flatpak" => Flatpaks,
        "services" => Services,
        "user-services" => UserServices,
        "failed" => Failed,
        "startup" => Startup,
        "journal" => Journal,
        "journal-boots" => JournalBoots,
        "kernels" => Kernels,
        "network" => Network,
        "trim" => Trim,
        "snapshots" => Snapshots,
        "gaming" => Gaming,
        "power" => Power,
        "integrity" => Integrity,
        _ => return Err(AppError::new("InvalidConfiguration", "Unknown query")),
    };
    commands::query(q).await
}
struct Busy(Arc<AtomicBool>, Option<std::fs::File>);
impl Drop for Busy {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}
fn post_change(mut error: AppError) -> AppError {
    error.changed = true;
    error
}
fn reserve(state: &Backend) -> Result<Busy> {
    lock(&state.store)?.settings()?;
    state
        .busy
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Relaxed)
        .map_err(|_| AppError::new("OperationConflict", "Another maintenance task is running"))?;
    let mut guard = Busy(state.busy.clone(), None);
    guard.1 = Some(storage::maintenance_lock()?);
    Ok(guard)
}
#[tauri::command]
async fn scan(app: tauri::AppHandle, state: State<'_, Backend>) -> Result<Task> {
    let _busy = reserve(&state)?;
    let cancel = Cancellation::default();
    *lock(&state.cancel)? = Some(cancel.clone());
    let task = tasks::smart_scan(cancel, |t| {
        if let Err(e) = app.emit("task", t) {
            eprintln!("task event: {e}");
        }
    })
    .await;
    if let Some(p) = task.result.get("thumbnail_plan") {
        let plan: Plan =
            serde_json::from_value(p.clone()).map_err(|e| AppError::new("InternalError", e))?;
        *lock(&state.plan)? = Some(plan);
    }
    lock(&state.store)?.record(
        "scan",
        &serde_json::to_value(&task).map_err(|e| AppError::new("InternalError", e))?,
    )?;
    *lock(&state.cancel)? = None;
    Ok(task)
}
#[tauri::command]
fn cancel_scan(state: State<Backend>) -> Result<()> {
    if let Some(c) = lock(&state.cancel)?.as_ref() {
        c.cancel();
    }
    Ok(())
}
#[tauri::command]
async fn clean(
    state: State<'_, Backend>,
    selected: Vec<String>,
    dry_run: bool,
) -> Result<CleanResult> {
    let _busy = reserve(&state)?;
    let plan = lock(&state.plan)?
        .clone()
        .ok_or_else(|| AppError::new("InvalidConfiguration", "Run Smart Scan first"))?;
    let result =
        tauri::async_runtime::spawn_blocking(move || cleaner::execute(&plan, &selected, dry_run))
            .await
            .map_err(|e| AppError::new("InternalError", e))??;
    lock(&state.store)?
        .record(
            if dry_run { "dry-run" } else { "clean" },
            &serde_json::to_value(&result).map_err(|e| AppError::new("InternalError", e))?,
        )
        .map_err(|e| if !dry_run { post_change(e) } else { e })?;
    Ok(result)
}
#[tauri::command]
async fn daemon_status() -> Result<String> {
    let conn = zbus::Connection::system()
        .await
        .map_err(|e| AppError::new("MissingDependency", e))?;
    let proxy = zbus::Proxy::new(
        &conn,
        "org.archpulse.Maintenance1",
        "/org/archpulse/Maintenance1",
        "org.archpulse.Maintenance1",
    )
    .await
    .map_err(|e| AppError::new("MissingDependency", e))?;
    proxy
        .call("Version", &())
        .await
        .map_err(|e| AppError::new("MissingDependency", e))
}
#[tauri::command]
async fn trim_package_cache(state: State<'_, Backend>, keep: u32) -> Result<String> {
    let _busy = reserve(&state)?;
    if !(3..=20).contains(&keep) {
        return Err(AppError::new("InvalidConfiguration", "Keep must be 3..20"));
    }
    let conn = zbus::Connection::system()
        .await
        .map_err(|e| AppError::new("MissingDependency", e))?;
    let proxy = zbus::Proxy::new(
        &conn,
        "org.archpulse.Maintenance1",
        "/org/archpulse/Maintenance1",
        "org.archpulse.Maintenance1",
    )
    .await
    .map_err(|e| AppError::new("MissingDependency", e))?;
    let result: std::result::Result<String, _> = proxy.call("TrimPackageCache", &(keep,)).await;
    match result {
        Ok(output) => {
            lock(&state.store)?
                .record("package-cache", &serde_json::json!({"output":output}))
                .map_err(post_change)?;
            Ok(output)
        }
        Err(e) => {
            let text = e.to_string();
            let (code, changed) = if text.contains("AccessDenied") {
                ("AuthorizationCancelled", false)
            } else if text.contains("ServiceUnknown") {
                ("MissingDependency", false)
            } else if text.contains("PackageManagerLocked") {
                ("PackageManagerLocked", false)
            } else {
                ("OperationFailed", true)
            };
            let mut error = AppError::new(code, text);
            error.changed = changed;
            Err(error)
        }
    }
}
#[tauri::command]
async fn schedule(state: State<'_, Backend>, config: scheduler::Schedule) -> Result<()> {
    config.validate()?;
    let _busy = reserve(&state)?;
    let directory = storage::xdg("XDG_CONFIG_HOME", ".config")?.join("systemd/user");
    std::fs::create_dir_all(&directory)?;
    let _directory_guard = storage::validate_owned_directory(&directory)?;
    let (service, timer) = config.units(&std::env::current_exe()?)?;
    for (name, body) in [
        ("archpulse-diagnosis.service", service),
        ("archpulse-diagnosis.timer", timer),
    ] {
        let path = directory.join(name);
        if path
            .symlink_metadata()
            .is_ok_and(|m| m.file_type().is_symlink())
        {
            return Err(AppError::new("PermissionDenied", "Unit symlink rejected"));
        }
        if path.exists()
            && !std::fs::read_to_string(&path)?.starts_with("[Unit]\nDescription=ArchPulse ")
        {
            return Err(AppError::new(
                "OperationConflict",
                "Existing unit is not managed by ArchPulse",
            ));
        }
        let temp = directory.join(format!(".{name}.{}", std::process::id()));
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        let mut f = std::fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .mode(0o600)
            .open(&temp)?;
        f.write_all(body.as_bytes())?;
        f.sync_all()?;
        std::fs::rename(temp, path)?;
    }
    for args in [
        vec!["--user", "daemon-reload"],
        vec![
            "--user",
            if config.enabled { "enable" } else { "disable" },
            "--now",
            "archpulse-diagnosis.timer",
        ],
    ] {
        let output = tokio::time::timeout(
            std::time::Duration::from_secs(15),
            tokio::process::Command::new("/usr/bin/systemctl")
                .args(args)
                .kill_on_drop(true)
                .output(),
        )
        .await
        .map_err(|_| AppError::new("OperationTimeout", "systemctl"))??;
        if !output.status.success() {
            let mut e = AppError::new("OperationFailed", String::from_utf8_lossy(&output.stderr));
            e.changed = true;
            return Err(e);
        }
    }
    lock(&state.store)?
        .record(
            "schedule",
            &serde_json::to_value(config).map_err(|e| AppError::new("InternalError", e))?,
        )
        .map_err(post_change)?;
    Ok(())
}
#[tauri::command]
async fn analyze_directory(state: State<'_, Backend>, path: String) -> Result<analyzer::Analysis> {
    let _busy = reserve(&state)?;
    let cancel = Cancellation::default();
    *lock(&state.cancel)? = Some(cancel.clone());
    let r = tauri::async_runtime::spawn_blocking(move || {
        analyzer::analyze(std::path::Path::new(&path), &cancel)
    })
    .await
    .map_err(|e| AppError::new("InternalError", e))?;
    *lock(&state.cancel)? = None;
    r
}
#[tauri::command]
fn autostart() -> Result<Vec<startup::Autostart>> {
    startup::list()
}
#[tauri::command]
fn startup_backups(state: State<Backend>) -> Result<Vec<startup::Backup>> {
    lock(&state.store)?.backups()
}
#[tauri::command]
fn disable_autostart(state: State<Backend>, id: String) -> Result<()> {
    let _busy = reserve(&state)?;
    let store = lock(&state.store)?;
    if store.backups()?.iter().any(|b| b.id == id) {
        return Err(AppError::new(
            "OperationConflict",
            "Backup already exists; restore first",
        ));
    }
    let (b, content) = startup::prepare_disable(&id)?;
    store.backup(&b)?; // Persist before mutation: crash recovery remains possible.
    startup::apply_disable(&b, &content)?;

    store
        .record(
            "autostart-disable",
            &serde_json::json!({"id":id,"reversible":true}),
        )
        .map_err(post_change)
}
#[tauri::command]
fn restore_autostart(state: State<Backend>, id: String) -> Result<()> {
    let _busy = reserve(&state)?;
    let store = lock(&state.store)?;
    let b = store
        .backups()?
        .into_iter()
        .find(|b| b.id == id)
        .ok_or_else(|| AppError::new("InvalidConfiguration", "No ArchPulse backup"))?;
    startup::restore(&b)?;
    store.forget_backup(&id)?;
    store
        .record("autostart-restore", &serde_json::json!({"id":id}))
        .map_err(post_change)
}
#[tauri::command]
async fn terminate_process(
    state: State<'_, Backend>,
    pid: u32,
    identity: String,
    force: bool,
) -> Result<process::Termination> {
    let _busy = reserve(&state)?;
    let result =
        tauri::async_runtime::spawn_blocking(move || process::terminate(pid, &identity, force))
            .await
            .map_err(|e| AppError::new("InternalError", e))??;
    lock(&state.store)?
        .record(
            "process-close",
            &serde_json::to_value(&result).map_err(|e| AppError::new("InternalError", e))?,
        )
        .map_err(post_change)?;
    Ok(result)
}
fn main() {
    // GUI must never run with root authority.
    // SAFETY: geteuid has no preconditions.
    if unsafe { libc::geteuid() } == 0 {
        eprintln!("ArchPulse must run as a normal user");
        std::process::exit(1);
    }
    if std::env::args().any(|a| a == "--scheduled-diagnosis") {
        let result = (|| -> Result<()> {
            let _reservation = storage::maintenance_lock()?;
            let rt = tokio::runtime::Runtime::new()?;
            let task = rt.block_on(tasks::smart_scan(Cancellation::default(), |_| {}));
            Store::user()?.record(
                "scheduled-diagnosis",
                &serde_json::to_value(task).map_err(|e| AppError::new("InternalError", e))?,
            )
        })();
        if let Err(e) = result {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return;
    }
    let store = match Store::user() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    let interval = store.settings().map(|s| s.interval_ms).unwrap_or(2000);
    let monitor = match Monitor::new() {
        Ok(m) => m,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    let result = tauri::Builder::default()
        .manage(Backend {
            monitor: Mutex::new(monitor),
            store: Mutex::new(store),
            plan: Mutex::new(None),
            busy: Arc::new(AtomicBool::new(false)),
            cancel: Mutex::new(None),
            interval: AtomicU64::new(interval),
            visible: AtomicBool::new(true),
        })
        .invoke_handler(tauri::generate_handler![
            terminate_process,
            analyze_directory,
            autostart,
            startup_backups,
            disable_autostart,
            restore_autostart,
            snapshot,
            settings,
            save_settings,
            visibility,
            history,
            clear_history,
            query,
            scan,
            cancel_scan,
            clean,
            daemon_status,
            trim_package_cache,
            schedule
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                loop {
                    let state = handle.state::<Backend>();
                    let interval = if state.visible.load(Ordering::Relaxed) {
                        state.interval.load(Ordering::Relaxed)
                    } else {
                        30000
                    };
                    tokio::time::sleep(std::time::Duration::from_millis(interval)).await;
                    let h = handle.clone();
                    let result = tauri::async_runtime::spawn_blocking(move || {
                        let state = h.state::<Backend>();
                        lock(&state.monitor).map(|mut m| m.sample())
                    })
                    .await;
                    match result {
                        Ok(Ok(s)) => {
                            if let Err(e) = handle.emit("metrics", s) {
                                eprintln!("metrics event: {e}");
                            }
                        }
                        e => eprintln!("Monitoring: {e:?}"),
                    }
                }
            });
            let show =
                tauri::menu::MenuItem::with_id(app, "show", "ArchPulse", true, None::<&str>)?;
            let quit = tauri::menu::MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = tauri::menu::Menu::with_items(app, &[&show, &quit])?;
            let mut tray = tauri::tray::TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("ArchPulse");
            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            if let Err(e) = tray
                .on_menu_event(|app, event| {
                    if event.id.as_ref() == "quit" {
                        app.exit(0);
                    } else if let Some(window) = app.get_webview_window("main")
                        && let Err(e) = window.show().and_then(|_| window.set_focus())
                    {
                        eprintln!("Show window: {e}");
                    }
                })
                .build(app)
            {
                eprintln!("Tray unavailable: {e}");
            }
            Ok(())
        })
        .run(tauri::generate_context!());
    if let Err(e) = result {
        eprintln!("ArchPulse startup: {e}");
        std::process::exit(1);
    }
}
