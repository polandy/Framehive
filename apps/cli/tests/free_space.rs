// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The free space of the destinations (CLI-011) in runs of the binary built with the
//! fault-injection point, which scripts the free space of a folder (ADR 0048).

#![cfg(feature = "fault-injection")]
#![allow(clippy::unwrap_used, reason = "test helpers may panic on bad fixtures")]

mod support;

use std::path::Path;
use std::process::Output;

use metadata::testing::raf;
use support::{BINARY, DEFAULT_TARGET, Folders, has_line, photo, stderr, stdout};

const VARIABLE: &str = "FRAMEHIVE_FREE_SPACE";
const SIZE: usize = 2_500_000;

/// A source with `DSCF0001.RAF` of 2.5 MB.
fn folders_with_a_large_raf() -> Folders {
    let folders = Folders::new();
    let mut content = raf(&photo());
    content.resize(SIZE, 0);
    folders.add("DSCF0001.RAF", &content);
    folders
}

fn backup(folders: &Folders) -> std::path::PathBuf {
    folders.root.path().join("backup")
}

/// Runs the import of the source into the destination, with `script` as the free space.
fn import_with_free_space(folders: &Folders, script: &str, options: &[&str]) -> Output {
    let mut arguments = vec![
        "import".to_owned(),
        folders.source().display().to_string(),
        "--destination".to_owned(),
        folders.destination().display().to_string(),
    ];
    arguments.extend(options.iter().map(|option| (*option).to_owned()));
    folders
        .framehive_command(&arguments.iter().map(String::as_str).collect::<Vec<_>>())
        .env(VARIABLE, script)
        .output()
        .unwrap()
}

fn short(destinations: &str, needs: &str, free: &str) -> String {
    format!("not enough space at {destinations}: needs {needs}, {free} free")
}

fn unknown_warnings(output: &Output, folder: &Path) -> usize {
    warnings_naming(&stderr(output), &folder.display().to_string())
}

/// How many `warning: cannot tell the free space: <reason>` lines name `folder` below.
fn warnings_naming(text: &str, folder: &str) -> usize {
    let lines: Vec<&str> = text.lines().collect();
    lines
        .windows(2)
        .filter(|pair| {
            pair[0].starts_with("warning: cannot tell the free space: ")
                && pair[1] == format!("  {folder}")
        })
        .count()
}

/// spec: CLI-011.1
#[test]
fn a_short_destination_stops_the_import() {
    let folders = folders_with_a_large_raf();

    let output = import_with_free_space(&folders, "library=1000000", &[]);

    let line = short(
        &folders.destination().display().to_string(),
        "2.5 MB",
        "1.0 MB",
    );
    assert!(stderr(&output).contains(&line), "{}", stderr(&output));
    assert!(!folders.destination().exists());
    assert_eq!(output.status.code(), Some(2));
}

/// spec: CLI-011.2
#[test]
fn destinations_on_one_file_system_are_named_together() {
    let folders = folders_with_a_large_raf();
    let backup = backup(&folders);

    let output = import_with_free_space(
        &folders,
        "library=4000000;backup=4000000",
        &["--backup", &backup.display().to_string()],
    );

    let names = format!("{}, {}", folders.destination().display(), backup.display());
    assert!(
        stderr(&output).contains(&short(&names, "5.0 MB", "4.0 MB")),
        "{}",
        stderr(&output)
    );
    assert!(!folders.destination().exists());
    assert!(!backup.exists());
    assert_eq!(output.status.code(), Some(2));
}

/// spec: CLI-011.3
#[test]
fn a_dry_run_reports_the_shortage() {
    let folders = folders_with_a_large_raf();

    let output = import_with_free_space(&folders, "library=1000000", &["--dry-run"]);

    assert!(
        has_line(
            &output,
            &format!("would copy  DSCF0001.RAF -> {DEFAULT_TARGET}")
        ),
        "{}",
        stdout(&output)
    );
    let line = short(
        &folders.destination().display().to_string(),
        "2.5 MB",
        "1.0 MB",
    );
    assert!(stderr(&output).contains(&line), "{}", stderr(&output));
    assert_eq!(output.status.code(), Some(2));
}

/// spec: CLI-011.4
#[test]
fn unknown_free_space_warns_once_and_the_file_is_copied() {
    let folders = folders_with_a_large_raf();

    let output = import_with_free_space(&folders, "library=unknown", &[]);

    assert_eq!(
        unknown_warnings(&output, &folders.destination()),
        1,
        "{}",
        stderr(&output)
    );
    assert!(folders.destination().join(DEFAULT_TARGET).is_file());
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

/// spec: CLI-011.8
#[test]
fn a_shortage_found_when_the_job_starts_creates_nothing() {
    let folders = folders_with_a_large_raf();

    let output = import_with_free_space(&folders, "library=10000000,1000000", &[]);

    let line = short(
        &folders.destination().display().to_string(),
        "2.5 MB",
        "1.0 MB",
    );
    assert!(stderr(&output).contains(&line), "{}", stderr(&output));
    assert!(!folders.destination().exists());
    assert_eq!(output.status.code(), Some(2));
}

/// spec: CLI-011.9
#[test]
fn unknown_free_space_found_when_the_job_starts_warns_after_the_summary() {
    let folders = folders_with_a_large_raf();
    let source = folders.source().display().to_string();
    let destination = folders.destination().display().to_string();

    // One stream for both outputs, so the order of the lines is the order written.
    let mut command = folders.isolated("sh");
    command
        .args(["-c", "exec \"$0\" \"$@\" 2>&1"])
        .arg(BINARY)
        .args(["import", &source, "--destination", &destination])
        .env(VARIABLE, "library=10000000,unknown");
    let output = command.output().unwrap();

    let text = stdout(&output);
    assert_eq!(warnings_naming(&text, &destination), 1, "{text}");
    let summary = text.find(" already imported, ").unwrap();
    let warning = text.find("warning: cannot tell the free space: ").unwrap();
    assert!(warning > summary, "{text}");
    assert!(folders.destination().join(DEFAULT_TARGET).is_file());
    assert_eq!(output.status.code(), Some(0), "{text}");
}
