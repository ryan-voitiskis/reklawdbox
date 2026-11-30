//! Exercise the process contract with no configured library or persistent audit state.
use std::{fs, process::Command};

#[test]
fn incomplete_file_report_retains_errors_and_never_creates_a_ledger() {
    let temp = tempfile::tempdir().unwrap();
    let crate_dir = temp.path().join("test crate");
    fs::create_dir(&crate_dir).unwrap();
    let nested = crate_dir.join("nested");
    fs::create_dir(&nested).unwrap();
    let corrupt = nested.join("damaged.flac");
    fs::write(&corrupt, b"invalid audio bytes").unwrap();
    let state = temp.path().join("no-audit.db");
    let database = temp.path().join("no-library.db");
    let run = |directory: &str| {
        Command::new(env!("CARGO_BIN_EXE_reklawdbox"))
            .env_clear()
            .current_dir(temp.path())
            .env("HOME", temp.path())
            .env("CRATE_DIG_STORE_PATH", &state)
            .env("REKORDBOX_DB_PATH", &database)
            .arg("audit-files")
            .arg(directory)
            .output()
            .unwrap()
    };
    let output = run("test crate");
    assert_eq!(output.status.code(), Some(1));
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["complete"], false);
    assert_eq!(report["files_in_scope"], 1);
    assert_eq!(report["files_read"], 0);
    assert_eq!(report["failed_reads"], 1);
    assert!(
        report["warnings"][0]
            .as_str()
            .unwrap()
            .contains("damaged.flac")
    );
    assert_eq!(fs::read(&corrupt).unwrap(), b"invalid audio bytes");

    fs::remove_file(corrupt).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(temp.path(), nested.join("cycle")).unwrap();
    let output = run("test crate");
    assert!(output.status.success());
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["complete"], true);
    assert_eq!(report["files_in_scope"], 0);
    let output = run("missing directory");
    assert_eq!(output.status.code(), Some(2));
    let failure: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(failure["complete"], false);
    assert_eq!(failure["directory"], "missing directory");
    assert!(
        failure["error"]
            .as_str()
            .unwrap()
            .contains("missing directory")
    );

    assert!(!state.exists());
    assert!(!database.exists());
}
