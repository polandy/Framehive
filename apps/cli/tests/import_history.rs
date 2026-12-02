// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! `framehive import` with the import history in the state folder (CLI-008, IMPORT-009)
//! against the real binary, the real file system and a temporary state folder.

#![allow(clippy::unwrap_used, reason = "test helpers may panic on bad fixtures")]

mod support;

use std::fs;
use std::path::Path;

use support::{DEFAULT_TARGET, Folders, has_line, lines, stderr, stdout, summary_line};

const FIRST_RUN_SUMMARY: &str =
    "1 copied, 0 already imported, 0 duplicates, 0 skipped, 0 failed, 0 left out";
const SECOND_RUN_SUMMARY: &str =
    "0 copied, 1 already imported, 0 duplicates, 0 skipped, 0 failed, 0 left out";
const IMPORTED_BEFORE: &str = "imported before  DSCF0001.RAF -> 2026/2026-10-17/DSCF0001.RAF";

/// The files below `folder`, relative to it, sorted.
fn files_below(folder: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(current) = folders.pop() {
        let Ok(entries) = fs::read_dir(&current) else {
            continue;
        };
        for entry in entries {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else {
                let relative = path.strip_prefix(folder).unwrap();
                found.push(relative.display().to_string());
            }
        }
    }
    found.sort();
    found
}

/// spec: CLI-008.1
#[test]
fn a_second_run_with_a_persisted_counter_copies_nothing() {
    let folders = Folders::new();
    folders.add_raf();
    let template = ["--template", "{seq_stored:4}.{ext}"];
    let first = folders.import(&template);
    assert!(
        has_line(&first, "copied  DSCF0001.RAF -> 0001.RAF"),
        "{}",
        stdout(&first)
    );

    let output = folders.import(&template);

    assert!(
        has_line(&output, "imported before  DSCF0001.RAF -> 0001.RAF"),
        "{}",
        stdout(&output)
    );
    assert_eq!(summary_line(&output), SECOND_RUN_SUMMARY);
    let counters = fs::read_to_string(folders.counter_file()).unwrap();
    assert!(counters.contains("stored_last=1\n"), "{counters}");
    assert_eq!(stderr(&output), "");
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(files_below(&folders.destination()), ["0001.RAF"]);
}

/// spec: CLI-007.16
#[test]
fn files_imported_before_are_not_claimed_as_re_checked() {
    let folders = Folders::new();
    folders.add_raf();
    folders.import(&[]);

    let output = folders.import(&[]);

    assert!(
        has_line(
            &output,
            "1 imported before (not re-checked in the library)."
        ),
        "{}",
        stdout(&output)
    );
}

/// spec: CLI-008.2
#[test]
fn a_file_renamed_in_the_library_is_imported_before() {
    let folders = Folders::new();
    folders.add_raf();
    folders.import(&[]);
    let library = folders.destination();
    fs::rename(
        library.join(DEFAULT_TARGET),
        library.join("2026/2026-10-17/best.RAF"),
    )
    .unwrap();

    let output = folders.import(&[]);

    assert!(has_line(&output, IMPORTED_BEFORE), "{}", stdout(&output));
    assert_eq!(summary_line(&output), SECOND_RUN_SUMMARY);
    assert_eq!(files_below(&library), ["2026/2026-10-17/best.RAF"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

/// spec: CLI-008.3
#[test]
fn a_file_backed_up_before_is_reported_below_its_line() {
    let folders = Folders::new();
    folders.add_raf();
    let backup = folders.root.path().join("backup").display().to_string();
    folders.import(&["--backup", &backup]);

    let output = folders.import(&["--backup", &backup]);

    let printed = lines(&output);
    let imported = printed
        .iter()
        .position(|line| line == IMPORTED_BEFORE)
        .unwrap_or_else(|| panic!("{}", stdout(&output)));
    assert_eq!(
        printed[imported + 1],
        format!("  backed up before  {backup}")
    );
    assert!(
        has_line(
            &output,
            &format!("backup {backup}: 0 backed up, 1 already backed up, 0 failed")
        ),
        "{}",
        stdout(&output)
    );
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

/// spec: CLI-008.4
#[test]
fn the_history_is_kept_in_the_state_folder() {
    let folders = Folders::new();
    folders.add_raf();
    fs::create_dir(folders.root.path().join("state")).unwrap();

    let output = folders.import(&[]);

    assert_eq!(summary_line(&output), FIRST_RUN_SUMMARY);
    assert!(folders.history_file().is_file());
}

/// spec: IMPORT-009.14
#[test]
fn a_dry_run_creates_no_history_file() {
    let folders = Folders::new();
    folders.add_raf();

    let output = folders.import(&["--dry-run"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(!folders.history_file().exists());
    assert!(!folders.history_file().parent().unwrap().exists());
}

/// spec: CLI-008.11
#[test]
fn a_dry_run_leaves_the_state_folder_as_it_was() {
    let folders = Folders::new();
    folders.add_raf();
    let first = folders.import(&[]);
    assert_eq!(summary_line(&first), FIRST_RUN_SUMMARY);
    let state_folder = folders.history_file().parent().unwrap().to_path_buf();
    let files_before = files_below(&state_folder);
    let history_before = fs::read(folders.history_file()).unwrap();

    let output = folders.import(&["--dry-run"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).contains(IMPORTED_BEFORE),
        "the history was read"
    );
    assert_eq!(files_below(&state_folder), files_before);
    assert_eq!(fs::read(folders.history_file()).unwrap(), history_before);
}

/// spec: CLI-008.10
#[test]
fn an_import_without_a_state_folder_stops() {
    let folders = Folders::new();
    folders.add_raf();

    let output = folders.import_without_state_folder(&["--dry-run"]);

    assert_eq!(
        stderr(&output),
        "error: the home folder is unknown; set HOME\n"
    );
    assert!(files_below(&folders.destination()).is_empty());
    assert_eq!(output.status.code(), Some(2));
}

/// spec: CLI-008.5
#[test]
fn a_history_that_is_not_a_database_stops_the_import() {
    let folders = Folders::new();
    folders.add_raf();
    let history = folders.history_file();
    fs::create_dir_all(history.parent().unwrap()).unwrap();
    let garbage = b"this is not a SQLite database, it is only text".repeat(100);
    fs::write(&history, &garbage).unwrap();

    let output = folders.import(&[]);

    let expected = format!(
        "error: the import history {} cannot be used: ",
        history.display()
    );
    assert!(
        stderr(&output).starts_with(&expected),
        "{}",
        stderr(&output)
    );
    assert!(files_below(&folders.destination()).is_empty());
    assert_eq!(fs::read(&history).unwrap(), garbage);
    assert_eq!(output.status.code(), Some(2));
}

/// The destination is identified by its canonical path (IMPORT-009): a later run
/// through a symbolic link to the library recognizes the files of the first run.
/// spec: CLI-008.12
#[test]
fn a_destination_named_through_a_link_is_the_same_destination() {
    let folders = Folders::new();
    folders.add_raf();
    folders.import(&[]);
    let link = folders.root.path().join("link-to-library");
    std::os::unix::fs::symlink(folders.destination(), &link).unwrap();
    fs::remove_file(folders.destination().join(DEFAULT_TARGET)).unwrap();

    let output = folders.import_into(&link, &[]);

    assert!(has_line(&output, IMPORTED_BEFORE), "{}", stdout(&output));
    assert_eq!(summary_line(&output), SECOND_RUN_SUMMARY);
}

/// spec: IMPORT-009.19
#[test]
fn a_backup_deleted_since_is_backed_up_again() {
    let folders = Folders::new();
    folders.add_raf();
    let backup = folders.root.path().join("backup");
    let backup_arg = backup.display().to_string();
    folders.import(&["--backup", &backup_arg]);
    fs::remove_file(backup.join(DEFAULT_TARGET)).unwrap();

    let output = folders.import(&["--backup", &backup_arg]);

    assert!(has_line(&output, IMPORTED_BEFORE), "{}", stdout(&output));
    assert!(backup.join(DEFAULT_TARGET).is_file());
    assert!(
        has_line(
            &output,
            "OK: The source can be formatted: every file is verified in 2 locations."
        ),
        "{}",
        stdout(&output)
    );
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

/// spec: IMPORT-009.20
#[test]
fn a_backup_cut_since_keeps_the_card() {
    let folders = Folders::new();
    folders.add_raf();
    let backup = folders.root.path().join("backup");
    let backup_arg = backup.display().to_string();
    folders.import(&["--backup", &backup_arg]);
    let target = backup.join(DEFAULT_TARGET);
    let content = fs::read(&target).unwrap();
    fs::write(&target, &content[..content.len() / 2]).unwrap();

    let output = folders.import(&["--backup", &backup_arg]);

    assert!(
        lines(&output)
            .iter()
            .any(|line| line.starts_with("STOP: Do not format")),
        "{}",
        stdout(&output)
    );
    assert_eq!(fs::read(&target).unwrap().len(), content.len() / 2);
}
