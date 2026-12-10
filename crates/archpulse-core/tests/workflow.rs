//! Process-isolated XDG integration tests: no global environment mutation.
use archpulse_core::{storage::Store, *};
use std::{fs, path::Path};
#[test]
fn isolated_workflow() {
    let dir = tempfile::Builder::new()
        .prefix(".archpulse-integration-")
        .tempdir_in(std::env::var_os("HOME").unwrap())
        .unwrap();
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact", "fixture_child", "--nocapture"])
        .env("ARCHPULSE_TEST_FIXTURE", dir.path())
        .env("XDG_CONFIG_HOME", dir.path().join("config"))
        .env("XDG_DATA_HOME", dir.path().join("data"))
        .env("XDG_CONFIG_DIRS", dir.path().join("etc"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
#[test]
#[ignore = "invoked in a separate process by isolated_workflow"]
fn fixture_child() {
    let root = std::env::var_os("ARCHPULSE_TEST_FIXTURE").expect("fixture marker required");
    let root = Path::new(&root);
    let autostart = root.join("etc/autostart");
    fs::create_dir_all(&autostart).unwrap();
    fs::write(
        autostart.join("fixture.desktop"),
        "[Desktop Entry]\nName=Fixture\nType=Application\nExec=/usr/bin/true\n",
    )
    .unwrap();
    assert_eq!(startup::list().unwrap().len(), 1);
    let (backup, content) = startup::prepare_disable("fixture.desktop").unwrap();
    let store = Store::user().unwrap();
    store.backup(&backup).unwrap();
    assert_eq!(store.backups().unwrap().len(), 1);
    startup::apply_disable(&backup, &content).unwrap();
    assert!(startup::list().unwrap()[0].hidden);
    let user = root.join("config/autostart/fixture.desktop");
    fs::write(&user, "[Desktop Entry]\nName=External change\n").unwrap();
    assert_eq!(startup::restore(&backup).unwrap_err().code, "FileChanged");
    fs::write(&user, &content).unwrap();
    startup::restore(&backup).unwrap();
    store.forget_backup(&backup.id).unwrap();
    assert!(!user.exists());
    assert!(!startup::list().unwrap()[0].hidden);
    assert!(autostart.join("fixture.desktop").exists());
    store
        .record("recovery", &serde_json::json!({"status":"Completed"}))
        .unwrap();
    assert_eq!(store.history().unwrap().len(), 1);
    drop(store);
    let store = Store::user().unwrap();
    assert_eq!(store.history().unwrap().len(), 1);
    assert!(store.backups().unwrap().is_empty());
}
