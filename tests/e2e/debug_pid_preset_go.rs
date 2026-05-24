use std::fs;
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

#[test]
fn preset_go_debug_binding_completes_with_pid_simulation() {
    let root = unique_temp_dir("deskup-e2e-debug");
    let data_home = root.join("data-home");
    let app_dir = data_home.join("deskup");
    fs::create_dir_all(&app_dir).expect("failed to create test data dir");

    let config = r#"{
  "version": 2,
  "device": "debug-virtual-device",
  "binding": {
    "device_name": "debug-virtual-device",
    "transport": "debug",
    "endpoint": {
      "kind": "debug_virtual",
      "value": "virtual://debug-1"
    },
    "scanner_id": "debug-blt-scanner-v1",
    "scanner_display_name": "Debug BLT Scanner",
    "protocol_id": "debug-protocol-v1",
    "protocol_display_name": "Debug Protocol V1"
  }
}"#;
    fs::write(app_dir.join("config.json"), config).expect("failed to write config.json");

    let presets = r#"{
  "version": 1,
  "presets": {
    "sit": 98.0
  }
}"#;
    fs::write(app_dir.join("presets.json"), presets).expect("failed to write presets.json");

    // Convert path to string for environment variable
    let data_home_str = data_home
        .to_str()
        .expect("data_home path is not valid UTF-8")
        .to_string();

    let output = Command::new(env!("CARGO_BIN_EXE_deskup"))
        .args([
            "-v",
            "--device",
            "debug-virtual-device",
            "preset",
            "go",
            "sit",
        ])
        .env("XDG_DATA_HOME", &data_home_str)
        .env("HOME", root.join("home").to_str().unwrap_or("/tmp"))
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
