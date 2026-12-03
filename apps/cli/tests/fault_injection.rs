// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The binary built with the fault-injection point (ADR 0048), run with real adapters.
//! It compiles only with the feature `fault-injection`, which the CI step
//! `fault injection` sets.

#![cfg(feature = "fault-injection")]
#![allow(clippy::unwrap_used, reason = "test helpers may panic on bad fixtures")]

mod support;

use std::fs;
use std::os::unix::process::ExitStatusExt;
use std::process::Output;

use metadata::testing::raf;
use support::{DEFAULT_TARGET, Folders, has_line, lines, photo, picture, stderr, summary_line};

const NAMES: [&str; 3] = ["DSCF0001.RAF", "DSCF0002.RAF", "DSCF0003.RAF"];
const SIGABRT: i32 = 6;

/// Adds the three files of [`NAMES`] to the source, each with its own content.
fn add_three_files(folders: &Folders) {
    for name in NAMES {
        folders.add(name, &raf(&picture(name)));
    }
}

fn target(name: &str) -> String {
    format!("2026/2026-10-17/{name}")
}

fn copied(name: &str) -> String {
    format!("copied  {name} -> {}", target(name))
}

fn imported_before(name: &str) -> String {
    format!("imported before  {name} -> {}", target(name))
}

/// Runs `framehive import <source> --destination <destination>` with `fault` in
/// `FRAMEHIVE_FAULT`.
fn import_with_fault(folders: &Folders, fault: &str) -> Output {
    import_with_fault_and_options(folders, fault, &[])
}

/// As [`import_with_fault`], with `options` after the destination.
fn import_with_fault_and_options(folders: &Folders, fault: &str, options: &[&str]) -> Output {
    let source = folders.source().display().to_string();
    let destination = folders.destination().display().to_string();
    let mut arguments = vec!["import", &source, "--destination", &destination];
    arguments.extend_from_slice(options);
    folders
        .framehive_command(&arguments)
        .env("FRAMEHIVE_FAULT", fault)
        .output()
        .unwrap()
}

/// The line that reports `name` as failed, or an empty one.
fn failed_line(output: &Output, name: &str) -> String {
    let start = format!("failed  {name}: cannot read the source: ");
    lines(output)
        .into_iter()
        .find(|line| line.starts_with(&start))
        .unwrap_or_default()
}

fn assert_target_is_source(folders: &Folders, name: &str) {
    assert_eq!(
        fs::read(folders.destination().join(target(name))).unwrap(),
        raf(&picture(name)),
        "{name}"
    );
}

/// Without a fault, the import of a binary with the fault-injection point copies as
/// the released binary does.
/// spec: CLI-001.1
#[test]
fn imports_as_usual_without_a_fault() {
    let folders = Folders::new();
    folders.add_raf();

    let output = folders.import(&[]);

    assert_eq!(
        summary_line(&output),
        "1 copied, 0 already imported, 0 duplicates, 0 skipped, 0 failed, 0 left out"
    );
    assert_eq!(
        fs::read(folders.destination().join(DEFAULT_TARGET)).unwrap(),
        raf(&photo())
    );
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

/// The killed run's output is not checked: like a kill, the abort can beat the report.
/// spec: CLI-025.1
#[test]
fn a_killed_import_leaves_only_a_part_file_and_resumes() {
    let folders = Folders::new();
    add_three_files(&folders);

    let killed = import_with_fault(&folders, "abort-while-writing DSCF0002.RAF");

    assert_eq!(killed.status.signal(), Some(SIGABRT), "{}", stderr(&killed));
    assert_target_is_source(&folders, "DSCF0001.RAF");
    let part = folders.destination().join(target("DSCF0002.RAF.part"));
    let written = raf(&picture("DSCF0002.RAF"));
    assert_eq!(fs::read(&part).unwrap(), written[..written.len() / 2]);
    assert!(!folders.destination().join(target("DSCF0002.RAF")).exists());
    assert!(!folders.destination().join(target("DSCF0003.RAF")).exists());

    let resumed = folders.import(&[]);

    assert!(has_line(&resumed, &imported_before("DSCF0001.RAF")));
    assert!(has_line(&resumed, &copied("DSCF0002.RAF")));
    assert!(has_line(&resumed, &copied("DSCF0003.RAF")));
    assert_eq!(
        summary_line(&resumed),
        "2 copied, 1 already imported, 0 duplicates, 0 skipped, 0 failed, 0 left out"
    );
    for name in NAMES {
        assert_target_is_source(&folders, name);
    }
    assert!(!part.exists());
    assert_eq!(resumed.status.code(), Some(0), "{}", stderr(&resumed));
}

/// spec: CLI-025.2
#[test]
fn a_bit_error_at_the_destination_fails_the_file_and_a_rerun_copies_it() {
    let folders = Folders::new();
    add_three_files(&folders);

    let output = import_with_fault(&folders, "flip-bit-after-sync DSCF0002.RAF");

    assert!(has_line(&output, &copied("DSCF0001.RAF")));
    let failed = lines(&output)
        .into_iter()
        .find(|line| line.starts_with("failed  DSCF0002.RAF: "))
        .unwrap_or_default();
    assert!(
        failed.starts_with(
            "failed  DSCF0002.RAF: cannot verify the target: the target has the checksum blake3:"
        ) && failed.contains(", the source blake3:"),
        "{failed}"
    );
    assert!(has_line(&output, &copied("DSCF0003.RAF")));
    assert_eq!(
        summary_line(&output),
        "2 copied, 0 already imported, 0 duplicates, 0 skipped, 1 failed, 0 left out"
    );
    assert!(has_line(
        &output,
        "STOP: Do not format the source: not every file is verified in 1 location."
    ));
    assert!(has_line(
        &output,
        "  DSCF0002.RAF: verified in 0 of 1 location"
    ));
    assert!(!folders.destination().join(target("DSCF0002.RAF")).exists());
    assert!(
        !folders
            .destination()
            .join(target("DSCF0002.RAF.part"))
            .exists()
    );
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));

    let rerun = folders.import(&[]);

    assert!(has_line(&rerun, &copied("DSCF0002.RAF")));
    assert_eq!(
        summary_line(&rerun),
        "1 copied, 2 already imported, 0 duplicates, 0 skipped, 0 failed, 0 left out"
    );
    assert_target_is_source(&folders, "DSCF0002.RAF");
    assert_eq!(rerun.status.code(), Some(0), "{}", stderr(&rerun));
}

/// spec: CLI-025.3
#[test]
fn an_unplugged_source_fails_the_remaining_files_and_a_rerun_copies_them() {
    let folders = Folders::new();
    add_three_files(&folders);

    let output = import_with_fault(&folders, "unplug-while-reading DSCF0002.RAF");

    assert!(has_line(&output, &copied("DSCF0001.RAF")));
    assert!(has_line(
        &output,
        "  2 files in .: verified in 0 of 1 location"
    ));
    for name in ["DSCF0002.RAF", "DSCF0003.RAF"] {
        let failed = failed_line(&output, name);
        assert!(
            failed.ends_with("Input/output error (os error 5)"),
            "{failed}"
        );
        assert!(!folders.destination().join(target(name)).exists());
        assert!(
            !folders
                .destination()
                .join(target(&format!("{name}.part")))
                .exists()
        );
    }
    assert_eq!(
        summary_line(&output),
        "1 copied, 0 already imported, 0 duplicates, 0 skipped, 2 failed, 0 left out"
    );
    assert!(has_line(
        &output,
        "STOP: Do not format the source: not every file is verified in 1 location."
    ));
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));

    let rerun = folders.import(&[]);

    assert!(has_line(&rerun, &imported_before("DSCF0001.RAF")));
    assert_eq!(
        summary_line(&rerun),
        "2 copied, 1 already imported, 0 duplicates, 0 skipped, 0 failed, 0 left out"
    );
    for name in NAMES {
        assert_target_is_source(&folders, name);
    }
    assert!(has_line(
        &rerun,
        "STOP: Verified in 1 location only. There is no backup; formatting leaves a single copy."
    ));
    assert_eq!(rerun.status.code(), Some(0), "{}", stderr(&rerun));
}

/// The limit is the shortest the profile allows; the outcome does not depend on it,
/// because the hanging read never returns (ADR 0049 §4).
/// spec: CLI-025.5
#[test]
fn a_hanging_source_fails_the_remaining_files_and_the_run_ends() {
    let folders = Folders::new();
    add_three_files(&folders);
    folders.write_profile(
        "slow",
        b"schema_version: 3\nsource_stall_limit_seconds: 1\n",
    );

    let output = import_with_fault_and_options(
        &folders,
        "hang-while-reading DSCF0002.RAF",
        &["--profile", "slow"],
    );

    assert!(has_line(&output, &copied("DSCF0001.RAF")));
    let hanging = failed_line(&output, "DSCF0002.RAF");
    assert!(
        hanging.ends_with(": the source did not answer for 1 seconds"),
        "{hanging}"
    );
    let stopped = failed_line(&output, "DSCF0003.RAF");
    assert!(
        stopped.ends_with(": the source stopped answering"),
        "{stopped}"
    );
    for name in ["DSCF0002.RAF", "DSCF0003.RAF"] {
        assert!(!folders.destination().join(target(name)).exists());
        assert!(
            !folders
                .destination()
                .join(target(&format!("{name}.part")))
                .exists()
        );
    }
    assert_eq!(
        summary_line(&output),
        "1 copied, 0 already imported, 0 duplicates, 0 skipped, 2 failed, 0 left out"
    );
    assert!(has_line(
        &output,
        "STOP: Do not format the source: not every file is verified in 1 location."
    ));
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));

    let rerun = folders.import(&[]);

    assert!(has_line(&rerun, &imported_before("DSCF0001.RAF")));
    for name in NAMES {
        assert_target_is_source(&folders, name);
    }
    assert_eq!(rerun.status.code(), Some(0), "{}", stderr(&rerun));
}

/// spec: CLI-025.4
#[test]
fn an_unknown_fault_is_a_usage_error() {
    let folders = Folders::new();
    add_three_files(&folders);

    let output = import_with_fault(&folders, "flip-bits DSCF0002.RAF");

    assert_eq!(
        stderr(&output),
        "error: FRAMEHIVE_FAULT: unknown fault `flip-bits`; the faults are \
         abort-while-writing, flip-bit-after-sync, hang-while-reading, panic-while-writing, pull-card-after, unplug-while-reading\n"
    );
    assert!(!folders.destination().exists());
    assert_eq!(output.status.code(), Some(2));
}

/// spec: CLI-025.4
#[test]
fn a_fault_without_a_file_name_is_a_usage_error() {
    let folders = Folders::new();
    add_three_files(&folders);

    let output = import_with_fault(&folders, "unplug-while-reading");

    assert_eq!(
        stderr(&output),
        "error: FRAMEHIVE_FAULT: `unplug-while-reading` needs a file name\n"
    );
    assert!(!folders.destination().exists());
    assert_eq!(output.status.code(), Some(2));
}

/// spec: CLI-015.11
#[test]
fn an_import_that_stops_unexpectedly_is_reported() {
    let folders = Folders::new();
    folders.add("DSCF0001.RAF", &raf(&photo()));

    let output = import_with_fault(&folders, "panic-while-writing DSCF0001.RAF");

    assert!(
        stderr(&output).contains("error: the import ended unexpectedly, do not format the card\n"),
        "{}",
        stderr(&output)
    );
    assert!(!folders.destination().join(target("DSCF0001.RAF")).exists());
    assert_eq!(output.status.code(), Some(1));
}

/// spec: CLI-025.6
#[test]
fn a_free_space_script_that_cannot_be_read_is_a_usage_error() {
    let folders = Folders::new();
    add_three_files(&folders);

    let output = folders
        .framehive_command(&["import", &folders.source().display().to_string()])
        .env("FRAMEHIVE_FREE_SPACE", "library=lots")
        .output()
        .unwrap();

    assert_eq!(
        stderr(&output),
        "error: FRAMEHIVE_FREE_SPACE: `lots` is not a number or `unknown`\n"
    );
    assert!(!folders.destination().exists());
    assert_eq!(output.status.code(), Some(2));
}
