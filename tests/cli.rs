// SPDX-License-Identifier: GPL-3.0-or-later
//! Integration tests for sigmaos-tasksel (`tasksel` CLI).
//! Pattern: Arrange -> Act -> Assert (AAA).

use std::fs;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_tasks_dir() -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("sigmaos_tasksel_{nanos}"));
    fs::create_dir_all(&dir).expect("create tasks dir");
    fs::write(
        dir.join("xfce-desktop.desc"),
        "Task: xfce-desktop\n\
         Relevance: 8\n\
         Section: desktop\n\
         Description: SigmaOS XFCE desktop\n\
         \x20 Complete lightweight desktop workstation.\n",
    )
    .expect("write desc");
    fs::write(
        dir.join("standard.desc"),
        "Task: standard\n\
         Relevance: 9\n\
         Section: base\n\
         Description: SigmaOS standard system\n\
         \x20 Core CLI and security utilities.\n",
    )
    .expect("write desc 2");
    dir
}

#[test]
fn cli_list_show_search_and_install_succeed() {
    // Arrange
    let dir = temp_tasks_dir();
    let bin = env!("CARGO_BIN_EXE_tasksel");
    let tasks_flag = format!("--tasks={}", dir.display());

    // Act
    let list = Command::new(bin)
        .args([&tasks_flag, "list"])
        .output()
        .expect("list");
    let show = Command::new(bin)
        .args([&tasks_flag, "show", "xfce-desktop"])
        .output()
        .expect("show");
    let search = Command::new(bin)
        .args([&tasks_flag, "search", "XFCE"])
        .output()
        .expect("search");
    let install = Command::new(bin)
        .args([&tasks_flag, "install", "standard", "xfce-desktop"])
        .output()
        .expect("install");
    let _ = fs::remove_dir_all(&dir);

    // Assert
    assert!(list.status.success());
    let list_out = String::from_utf8_lossy(&list.stdout);
    assert!(list_out.contains("standard"));
    assert!(list_out.contains("xfce-desktop"));

    assert!(show.status.success());
    assert!(String::from_utf8_lossy(&show.stdout).contains("task-xfce-desktop"));

    assert!(search.status.success());
    assert!(String::from_utf8_lossy(&search.stdout).contains("xfce-desktop"));

    assert!(install.status.success());
    let inst_out = String::from_utf8_lossy(&install.stdout);
    assert!(inst_out.contains("task-standard"));
    assert!(inst_out.contains("task-xfce-desktop"));
}

#[test]
fn cli_rejects_missing_dir_and_unknown_command() {
    // Arrange
    let dir = temp_tasks_dir();
    let bin = env!("CARGO_BIN_EXE_tasksel");
    let tasks_flag = format!("--tasks={}", dir.display());

    // Act
    let missing_dir = Command::new(bin)
        .args(["--tasks=/tmp/no-such-sigmaos-tasks-dir", "list"])
        .output()
        .expect("missing dir");
    let bad_cmd = Command::new(bin)
        .args([&tasks_flag, "bogus"])
        .output()
        .expect("bad cmd");
    let _ = fs::remove_dir_all(&dir);

    // Assert
    assert!(!missing_dir.status.success());
    assert!(!bad_cmd.status.success());
}
