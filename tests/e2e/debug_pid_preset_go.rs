use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn unique_temp_dir(prefix: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock before unix epoch")
        .as_nanos();
    std::env::temp_dir().join(format!("{prefix}-{nanos}"))
}

fn test_data_layout(root: &Path) -> (PathBuf, Vec<(&'static str, PathBuf)>) {
    #[cfg(target_os = "windows")]
    {
        let appdata = root.join("AppData").join("Roaming");
        let app_dir = appdata.join("deskup");
        (app_dir, vec![("APPDATA", appdata)])
    }

    #[cfg(target_os = "macos")]
    {
        let home = root.join("home");
        let app_dir = home
            .join("Library")
            .join("Application Support")
            .join("deskup");
        (app_dir, vec![("HOME", home)])
    }

    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        let data_home = root.join("data-home");
        let app_dir = data_home.join("deskup");
        (
            app_dir,
            vec![("XDG_DATA_HOME", data_home), ("HOME", root.join("home"))],
        )
    }
}

#[test]
fn preset_go_debug_binding_completes_with_pid_simulation() {
    let root = unique_temp_dir("deskup-e2e-debug");
    let (app_dir, env_overrides) = test_data_layout(&root);
    fs::create_dir_all(&app_dir).expect("failed to create test data dir");

    let mut save_command = Command::new(env!("CARGO_BIN_EXE_deskup"));
    save_command.args(["preset", "save", "sit", "98"]);
    save_command.env("DESKUP_ENABLE_DEBUG_DEVICES", "1");
    for (key, value) in &env_overrides {
        save_command.env(key, value);
    }

    let save_output = save_command
        .output()
        .expect("failed to run deskup preset save sit 98");
    let save_stdout = String::from_utf8_lossy(&save_output.stdout);
    let save_stderr = String::from_utf8_lossy(&save_output.stderr);
    assert!(
        save_output.status.success(),
        "preset save failed\nstdout:\n{}\nstderr:\n{}",
        save_stdout,
        save_stderr
    );

    let mut command = Command::new(env!("CARGO_BIN_EXE_deskup"));
    command.args([
        "-v",
        "--enable-debug-devices",
        "--device",
        "debug-virtual-device",
        "preset",
        "go",
        "sit",
    ]);
    for (key, value) in &env_overrides {
        command.env(key, value);
    }

    let output = command
        .output()
        .expect("failed to run deskup preset go sit");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "command failed\nstdout:\n{}\nstderr:\n{}",
        stdout,
        stderr
    );
    assert!(
        stderr.contains("Virtual debug height"),
        "expected PID progress notifications in logs\nstdout:\n{}\nstderr:\n{}",
        stdout,
        stderr
    );

    let _ = fs::remove_dir_all(root);
}
