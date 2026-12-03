// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! `framehive import` (CLI-001) runs that start, against the real binary, the real file
//! system and a temporary folder. The child process runs with `TZ=UTC`, so local time
//! is UTC.

#![allow(clippy::unwrap_used, reason = "test helpers may panic on bad fixtures")]

mod support;

use std::fs;

use metadata::testing::{raf, video};
use support::{
    COPIED_LINE, DEFAULT_TARGET, Folders, add_folder_nested_too_deep, has_line,
    has_line_starting_with, photo, stderr, stdout, summary_line,
};

const STOP: &str =
    "STOP: Verified in 1 location only. There is no backup; formatting leaves a single copy.";

/// spec: CLI-031.2
#[test]
fn a_video_is_filed_by_its_creation_time() {
    let folders = Folders::new();
    folders.add("clip.MOV", &video(0, 3_871_276_200));

    let output = folders.import(&[]);

    assert!(
        has_line(&output, "copied  clip.MOV -> 2026/2026-09-03/clip.MOV"),
        "{}",
        stdout(&output)
    );
}

/// spec: CLI-001.1
#[test]
fn imports_with_the_defaults() {
    let folders = Folders::new();
    folders.add_raf();

    let output = folders.import(&[]);

    assert_eq!(
        stdout(&output),
        format!(
            "{COPIED_LINE}\n\
             1 copied, 0 already imported, 0 duplicates, 0 skipped, 0 failed, 0 left out\n\
             \n{STOP}\n\n"
        )
    );
    assert_eq!(
        fs::read(folders.destination().join(DEFAULT_TARGET)).unwrap(),
        raf(&photo())
    );
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

/// spec: CLI-001.2
#[test]
fn a_second_run_copies_nothing() {
    let folders = Folders::new();
    folders.add_raf();
    folders.import(&[]);
    folders.forget_history();
    let target = folders.destination().join(DEFAULT_TARGET);
    let modified_before = fs::metadata(&target).unwrap().modified().unwrap();

    let output = folders.import(&[]);

    assert!(
        has_line(
            &output,
            "already imported  DSCF0001.RAF -> 2026/2026-10-17/DSCF0001.RAF"
        ),
        "{}",
        stdout(&output)
    );
    assert_eq!(fs::read(&target).unwrap(), raf(&photo()));
    assert_eq!(
        fs::metadata(&target).unwrap().modified().unwrap(),
        modified_before
    );
    assert_eq!(output.status.code(), Some(0));
}

/// spec: CLI-001.3
#[test]
fn uses_an_own_template() {
    let folders = Folders::new();
    folders.add_raf();

    let output = folders.import(&["--template", "{date:%Y%m%d}-{name}.{ext}"]);

    assert!(
        folders
            .destination()
            .join("20261017-DSCF0001.RAF")
            .is_file()
    );
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

/// spec: CLI-001.14
#[test]
fn puts_the_job_code_into_the_names() {
    let folders = Folders::new();
    folders.add_raf();

    let output = folders.import(&[
        "--template",
        "{job}/{name}.{ext}",
        "--job-code",
        " Smith wedding ",
    ]);

    assert!(
        folders
            .destination()
            .join("Smith wedding/DSCF0001.RAF")
            .is_file()
    );
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

/// spec: CLI-001.17
#[test]
fn warns_about_a_job_code_the_template_does_not_use() {
    let folders = Folders::new();
    folders.add_raf();

    let output = folders.import(&["--job-code", "Smith wedding"]);

    assert!(folders.destination().join(DEFAULT_TARGET).is_file());
    let error = stderr(&output);
    assert!(
        error.contains("warning: --job-code is not used, because the name template has no {job}"),
        "{error}"
    );
    assert_eq!(output.status.code(), Some(0), "{error}");
}

/// spec: CLI-001.4
#[test]
fn follows_the_conflict_policy() {
    let folders = Folders::new();
    folders.add_raf();
    let existing = folders.destination().join(DEFAULT_TARGET);
    fs::create_dir_all(existing.parent().unwrap()).unwrap();
    fs::write(&existing, b"another photo").unwrap();

    let skip = folders.import(&["--on-conflict", "skip"]);
    let fail = folders.import(&["--on-conflict", "fail"]);

    assert!(
        has_line(&skip, "skipped  DSCF0001.RAF: name conflict"),
        "{}",
        stdout(&skip)
    );
    assert_eq!(skip.status.code(), Some(0));
    assert!(
        has_line(&fail, "failed  DSCF0001.RAF: name conflict"),
        "{}",
        stdout(&fail)
    );
    assert_eq!(fail.status.code(), Some(1));
    assert_eq!(fs::read(&existing).unwrap(), b"another photo");
}

/// spec: CLI-001.5
#[test]
fn a_dry_run_copies_nothing() {
    let folders = Folders::new();
    folders.add_raf();

    let output = folders.import(&["--dry-run"]);

    assert!(
        has_line(
            &output,
            "would copy  DSCF0001.RAF -> 2026/2026-10-17/DSCF0001.RAF"
        ),
        "{}{}",
        stdout(&output),
        stderr(&output)
    );
    assert!(!folders.destination().exists());
    assert_eq!(output.status.code(), Some(0));
}

/// spec: CLI-001.6
#[test]
fn a_file_that_fails_does_not_stop_the_import() {
    let folders = Folders::new();
    for name in ["a.jpg", "b.jpg", "c.jpg"] {
        folders.add(name, &photo());
    }
    // A name conflict fails the file for every user; root reads any file regardless of its mode.
    let taken = folders.destination().join("2026/2026-10-17/b.jpg");
    fs::create_dir_all(taken.parent().unwrap()).unwrap();
    fs::write(&taken, b"another file").unwrap();

    let output = folders.import(&["--on-conflict", "fail"]);

    let day = folders.destination().join("2026/2026-10-17");
    assert!(day.join("a.jpg").is_file());
    assert!(day.join("c.jpg").is_file());
    assert!(
        has_line(&output, "failed  b.jpg: name conflict"),
        "{}",
        stdout(&output)
    );
    let summary = summary_line(&output);
    assert!(summary.starts_with("2 copied,"), "{summary}");
    assert!(summary.contains(" 1 failed,"), "{summary}");
    assert_eq!(output.status.code(), Some(1));
}

/// spec: CLI-001.7
#[test]
fn reports_files_left_out_and_dated_by_modification_time() {
    let folders = Folders::new();
    folders.add("notes.txt", b"notes");
    folders.add("clip.MOV", b"a video");

    let output = folders.import(&[]);

    assert!(
        has_line(&output, "left out  notes.txt: unsupported type"),
        "{}",
        stdout(&output)
    );
    assert!(
        has_line(
            &output,
            "copied  clip.MOV -> 2026/2026-10-17/clip.MOV \
             (dated by modification time: format not read)"
        ),
        "{}",
        stdout(&output)
    );
    assert_eq!(output.status.code(), Some(0));
}

/// spec: CLI-001.12
#[test]
fn creates_a_missing_destination_with_its_parents() {
    let folders = Folders::new();
    folders.add_raf();
    let destination = folders.root.path().join("new/library");

    let output = folders.import_into(&destination, &[]);

    assert!(destination.join(DEFAULT_TARGET).is_file());
    assert!(has_line(&output, COPIED_LINE), "{}", stdout(&output));
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

/// spec: CLI-001.13
#[test]
fn reports_a_folder_that_cannot_be_read() {
    let folders = Folders::new();
    folders.add_raf();
    add_folder_nested_too_deep(&folders.source().join("locked"));

    let output = folders.import(&[]);

    assert!(has_line(&output, COPIED_LINE), "{}", stdout(&output));
    assert!(
        has_line_starting_with(&output, "left out  locked/"),
        "{}",
        stdout(&output)
    );
    assert_eq!(output.status.code(), Some(1));
}

/// spec: CLI-019.1
#[test]
fn a_reason_from_the_system_is_in_plain_words() {
    let folders = Folders::new();
    folders.add_raf();
    let file = folders.destination().with_extension("txt");
    fs::write(&file, b"not a folder").unwrap();
    let destination = file.join("library");

    let output = folders.import_into(&destination, &[]);

    let expected = format!(
        "error: the destination {} cannot be read: a part of the path is not a folder",
        destination.display()
    );
    assert!(
        stderr(&output).lines().any(|line| line == expected),
        "{}",
        stderr(&output)
    );
    assert!(!stderr(&output).contains("os error"), "{}", stderr(&output));
    assert_eq!(output.status.code(), Some(2));
}

/// spec: IMPORT-004.14
#[test]
fn a_part_file_that_is_a_link_is_not_followed() {
    let folders = Folders::new();
    folders.add_raf();
    let target = folders.destination().join(DEFAULT_TARGET);
    fs::create_dir_all(target.parent().unwrap()).unwrap();
    let outside = folders.root.path().join("outside");
    fs::write(&outside, b"not ours").unwrap();
    std::os::unix::fs::symlink(&outside, target.with_extension("RAF.part")).unwrap();

    let output = folders.import(&[]);

    assert_eq!(fs::read(&outside).unwrap(), b"not ours");
    assert!(
        has_line_starting_with(&output, "failed  DSCF0001.RAF"),
        "{}",
        stdout(&output)
    );
    assert!(!target.exists());
    assert_eq!(output.status.code(), Some(1));
}
