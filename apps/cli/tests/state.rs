// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! `framehive state export` and `framehive state import` (CLI-026), run as the binary.

#![allow(clippy::unwrap_used, reason = "test helpers may panic on bad fixtures")]

mod support;

use std::fs;
use std::path::Path;

use support::{Folders, stderr, stdout, summary_line};

const FILES: [(&str, &[u8]); 3] = [
    ("import-history.sqlite", b"SQLite format 3\0history"),
    ("sequence-counters.txt", b"counters"),
    ("guided-import.txt", b"answers"),
];

fn write_state(folder: &Path) {
    fs::create_dir_all(folder).unwrap();
    for (name, content) in FILES {
        fs::write(folder.join(name), content).unwrap();
    }
}

fn target(folders: &Folders) -> std::path::PathBuf {
    folders.root.path().join("export")
}

fn assert_holds_files(folder: &Path) {
    for (name, content) in FILES {
        assert_eq!(fs::read(folder.join(name)).unwrap(), content, "{name}");
    }
}

/// spec: CLI-026.1
#[test]
fn export_copies_the_state_files_and_nothing_else() {
    let folders = Folders::new();
    write_state(&folders.state_folder());
    fs::write(folders.state_folder().join("notes.txt"), "mine").unwrap();
    let target = target(&folders);

    let output = folders.framehive(&["state", "export", target.to_str().unwrap()]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        format!("exported 3 files to {}\n", target.display())
    );
    assert_holds_files(&target);
    assert!(!target.join("notes.txt").exists());
}

/// spec: CLI-026.2
#[test]
fn export_refuses_a_folder_that_holds_files() {
    let folders = Folders::new();
    write_state(&folders.state_folder());
    let target = target(&folders);
    fs::create_dir_all(&target).unwrap();
    fs::write(target.join("other"), "x").unwrap();

    let output = folders.framehive(&["state", "export", target.to_str().unwrap()]);

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr(&output),
        format!("error: {} holds files already\n", target.display())
    );
    assert_eq!(fs::read_dir(&target).unwrap().count(), 1);
}

/// spec: CLI-026.3
#[test]
fn export_refuses_an_open_history() {
    let folders = Folders::new();
    write_state(&folders.state_folder());
    fs::write(folders.state_folder().join("import-history.sqlite-wal"), "").unwrap();
    let target = target(&folders);

    let output = folders.framehive(&["state", "export", target.to_str().unwrap()]);

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stderr(&output), "error: the import history is in use\n");
    assert!(!target.exists());
}

/// spec: CLI-026.4
#[test]
fn import_restores_the_state_files() {
    let folders = Folders::new();
    let target = target(&folders);
    write_state(&target);

    let output = folders.framehive(&["state", "import", target.to_str().unwrap()]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        format!("imported 3 files from {}\n", target.display())
    );
    assert_holds_files(&folders.state_folder());
}

/// spec: CLI-026.5
#[test]
fn import_keeps_existing_state_without_replace() {
    let folders = Folders::new();
    let target = target(&folders);
    write_state(&target);
    let own = folders.state_folder().join("sequence-counters.txt");
    fs::create_dir_all(own.parent().unwrap()).unwrap();
    fs::write(&own, "own").unwrap();

    let output = folders.framehive(&["state", "import", target.to_str().unwrap()]);

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr(&output),
        "error: the state folder holds state already; give --replace to overwrite it\n"
    );
    assert_eq!(fs::read(&own).unwrap(), b"own");

    let output = folders.framehive(&["state", "import", "--replace", target.to_str().unwrap()]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(fs::read(&own).unwrap(), b"counters");
}

/// spec: CLI-026.6
#[test]
fn import_refuses_a_folder_that_is_not_an_export() {
    let folders = Folders::new();
    let empty = target(&folders);
    fs::create_dir_all(&empty).unwrap();
    let text = folders.root.path().join("text-history");
    fs::create_dir_all(&text).unwrap();
    fs::write(text.join("import-history.sqlite"), "not a database").unwrap();

    let output = folders.framehive(&["state", "import", empty.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr(&output),
        format!("error: {} holds no state file\n", empty.display())
    );

    let output = folders.framehive(&["state", "import", text.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr(&output),
        format!(
            "error: {} is not a SQLite database\n",
            text.join("import-history.sqlite").display()
        )
    );
    assert!(!folders.state_folder().exists());
}

/// spec: CLI-026.7
#[test]
fn a_restored_state_skips_the_files_imported_before() {
    let folders = Folders::new();
    folders.add_raf();
    let output = folders.import(&[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let target = target(&folders);
    let output = folders.framehive(&["state", "export", target.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    fs::remove_dir_all(folders.state_folder()).unwrap();
    fs::remove_dir_all(folders.destination()).unwrap();

    let output = folders.framehive(&["state", "import", target.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let output = folders.import(&[]);

    assert_eq!(
        summary_line(&output),
        "0 copied, 1 already imported, 0 duplicates, 0 skipped, 0 failed, 0 left out"
    );
}

/// spec: CLI-026.8
#[test]
fn the_state_folder_is_the_configuration_folder_on_macos_and_below_the_home_on_linux() {
    let folders = Folders::new();
    let state = if cfg!(target_os = "macos") {
        folders.configuration_folder()
    } else {
        folders.home().join(".local/state/framehive")
    };
    write_state(&state);
    let target = target(&folders);
    let mut command = folders.framehive_command(&["state", "export", target.to_str().unwrap()]);
    command.env_remove("XDG_STATE_HOME");
    if cfg!(target_os = "macos") {
        command.env("XDG_STATE_HOME", folders.root.path().join("ignored"));
    }

    let output = command.output().unwrap();

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_holds_files(&target);
}
