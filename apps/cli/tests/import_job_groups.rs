// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! `framehive import` with job groups (CLI-031, IMPORT-024): the groups in a dry run,
//! `--job-gap`, `--split-jobs` and `--group-job-code`.

#![allow(clippy::unwrap_used, reason = "test helpers may panic on bad fixtures")]

mod support;

use std::fs;

use metadata::testing::raf;
use support::{Folders, lines, photo_taken_at, stderr, stdout};

const JOB_TEMPLATE: &str = "{job}/{name}.{ext}";
const COUNTER_TEMPLATE: &str = "{seq_stored:3}.{ext}";

fn add_photo(folders: &Folders, name: &str, time: &str) {
    folders.add(name, &photo_taken_at(time));
}

/// `a.jpg` at 09:00 and `b.jpg` at 19:30 of one day: two job groups at the default gap.
fn two_shoots() -> Folders {
    let folders = Folders::new();
    add_photo(&folders, "a.jpg", "2026:10:17 09:00:00");
    add_photo(&folders, "b.jpg", "2026:10:17 19:30:00");
    folders
}

fn position(output: &std::process::Output, start: &str) -> usize {
    let found = lines(output)
        .iter()
        .position(|line| line.starts_with(start));
    assert!(
        found.is_some(),
        "no line starting with {start:?}:\n{}",
        stdout(output)
    );
    found.unwrap_or_default()
}

fn group_lines(output: &std::process::Output) -> Vec<String> {
    lines(output)
        .into_iter()
        .filter(|line| line.starts_with("group "))
        .collect()
}

/// spec: CLI-031.1
#[test]
fn a_dry_run_shows_the_groups_before_their_files() {
    let folders = two_shoots();

    let output = folders.import(&["--dry-run"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let first = position(
        &output,
        "group 1 of 2: 2026-10-17 09:00 – 2026-10-17 09:00, 1 assets",
    );
    let second = position(
        &output,
        "group 2 of 2: 2026-10-17 19:30 – 2026-10-17 19:30, 1 assets",
    );
    let a = position(&output, "would copy  a.jpg");
    let b = position(&output, "would copy  b.jpg");
    assert!(first < a && a < second && second < b, "{}", stdout(&output));
}

/// spec: CLI-031.2
#[test]
fn one_group_shows_no_header() {
    let folders = Folders::new();
    add_photo(&folders, "a.jpg", "2026:10:17 09:00:00");
    add_photo(&folders, "b.jpg", "2026:10:17 10:00:00");

    let output = folders.import(&["--dry-run"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(group_lines(&output).is_empty(), "{}", stdout(&output));
}

/// spec: CLI-031.3
#[test]
fn the_job_gap_flag_turns_detection_off_or_widens_it() {
    let folders = two_shoots();

    for gap in ["0", "1440"] {
        let output = folders.import(&["--dry-run", "--job-gap", gap]);

        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert!(
            group_lines(&output).is_empty(),
            "{gap}: {}",
            stdout(&output)
        );
    }
}

/// spec: CLI-031.3
#[test]
fn the_job_gap_flag_overrides_the_profile() {
    let folders = two_shoots();
    folders.write_profile("wide", b"schema_version: 4\njob_gap_minutes: 1440\n");

    let by_profile = folders.import(&["--dry-run", "--profile", "wide"]);
    let by_flag = folders.import(&["--dry-run", "--profile", "wide", "--job-gap", "60"]);

    assert!(
        group_lines(&by_profile).is_empty(),
        "{}",
        stdout(&by_profile)
    );
    assert_eq!(group_lines(&by_flag).len(), 2, "{}", stdout(&by_flag));
}

/// spec: CLI-031.4
#[test]
fn a_job_gap_out_of_range_stops_before_the_scan() {
    let folders = two_shoots();

    let output = folders.import(&["--job-gap", "10081"]);

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr(&output),
        "error: --job-gap must be a whole number from 0 to 10080\n"
    );
    assert!(stdout(&output).is_empty());
    assert!(!folders.destination().exists());
}

/// spec: CLI-031.5
#[test]
fn without_the_split_flag_both_files_are_one_job() {
    let folders = two_shoots();

    let output = folders.import(&["--template", "{name}.{ext}"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(folders.destination().join("a.jpg").exists());
    assert!(folders.destination().join("b.jpg").exists());
    let summaries = lines(&output)
        .iter()
        .filter(|line| line.contains(" already imported, "))
        .count();
    assert_eq!(summaries, 1, "{}", stdout(&output));
    assert!(group_lines(&output).is_empty());
    assert_eq!(folders.import_log(&["2"]).status.code(), Some(2));
}

/// spec: CLI-031.6
#[test]
fn split_jobs_import_each_group_with_its_own_job_code() {
    let folders = two_shoots();
    let source = folders.source();

    let output = folders.import(&[
        "--template",
        JOB_TEMPLATE,
        "--split-jobs",
        "--group-job-code",
        "1=Wedding",
        "--group-job-code",
        "2=Portraits",
    ]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(folders.destination().join("Wedding/a.jpg").exists());
    assert!(folders.destination().join("Portraits/b.jpg").exists());
    let source = source.display();
    let first = position(&output, &format!("{source}, group 1 of 2 (Wedding):"));
    let second = position(&output, &format!("{source}, group 2 of 2 (Portraits):"));
    let summary = position(&output, "1 copied");
    assert!(first < second && summary > first, "{}", stdout(&output));
    assert_eq!(folders.import_log(&["2"]).status.code(), Some(0));
    assert_eq!(folders.import_log(&["3"]).status.code(), Some(2));
}

/// spec: CLI-031.7
#[test]
fn the_job_code_is_the_code_of_every_group_without_its_own() {
    let folders = two_shoots();

    let output = folders.import(&[
        "--template",
        JOB_TEMPLATE,
        "--split-jobs",
        "--job-code",
        "Trip",
        "--group-job-code",
        "2=Evening",
    ]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(folders.destination().join("Trip/a.jpg").exists());
    assert!(folders.destination().join("Evening/b.jpg").exists());
}

/// spec: CLI-031.8
#[test]
fn a_group_without_a_job_code_copies_nothing() {
    let folders = two_shoots();

    let output = folders.import(&[
        "--template",
        JOB_TEMPLATE,
        "--split-jobs",
        "--group-job-code",
        "1=Wedding",
    ]);

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stderr(&output), "error: group 2 has no job code\n");
    assert!(!folders.destination().exists());
}

/// spec: CLI-031.9
#[test]
fn wrong_group_codes_are_errors_and_copy_nothing() {
    let cases: [(&[&str], &str); 4] = [
        (
            &["--group-job-code", "1=A"],
            "--group-job-code needs --split-jobs",
        ),
        (
            &["--split-jobs", "--group-job-code", "3=A"],
            "--group-job-code 3: the source has 2 job groups",
        ),
        (
            &[
                "--split-jobs",
                "--group-job-code",
                "1=A",
                "--group-job-code",
                "1=B",
            ],
            "--group-job-code 1 is given twice",
        ),
        (
            &["--split-jobs", "--group-job-code", "A"],
            "--group-job-code expects <N>=<CODE>",
        ),
    ];
    for (options, message) in cases {
        let folders = two_shoots();

        let output = folders.import(options);

        assert_eq!(output.status.code(), Some(2), "{options:?}");
        assert_eq!(
            stderr(&output),
            format!("error: {message}\n"),
            "{options:?}"
        );
        assert!(!folders.destination().exists(), "{options:?}");
    }
}

fn dry_run_names(output: &std::process::Output) -> Vec<String> {
    lines(output)
        .into_iter()
        .filter(|line| line.starts_with("would copy"))
        .collect()
}

/// spec: CLI-031.10
#[test]
fn numbers_continue_across_the_groups_and_a_dry_run_shows_them() {
    let folders = two_shoots();
    folders.write_counters("format_version=1\nstored_last=100\n");
    let options = ["--template", COUNTER_TEMPLATE, "--split-jobs"];
    let counters_before = fs::read_to_string(folders.counter_file()).unwrap();

    let dry = folders.import(&[&options[..], &["--dry-run"]].concat());

    assert_eq!(dry.status.code(), Some(0), "{}", stderr(&dry));
    assert_eq!(
        fs::read_to_string(folders.counter_file()).unwrap(),
        counters_before
    );
    let real = folders.import(&options);
    assert_eq!(real.status.code(), Some(0), "{}", stderr(&real));
    assert!(folders.destination().join("101.jpg").exists());
    assert!(folders.destination().join("102.jpg").exists());
    let dry_names = dry_run_names(&dry);
    assert_eq!(dry_names.len(), 2, "{}", stdout(&dry));
    for (line, name) in dry_names
        .iter()
        .zip(["a.jpg -> 101.jpg", "b.jpg -> 102.jpg"])
    {
        assert!(line.contains(name), "{line}");
    }
}

/// spec: CLI-031.11
#[test]
fn a_raw_and_its_jpeg_stay_in_one_group() {
    let folders = Folders::new();
    folders.add("DSCF0001.RAF", &raf(&photo_taken_at("2026:10:17 09:00:00")));
    add_photo(&folders, "DSCF0001.JPG", "2026:10:17 09:00:00");
    add_photo(&folders, "DSCF0002.JPG", "2026:10:17 19:30:00");

    let output = folders.import(&["--dry-run", "--split-jobs"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let first = position(
        &output,
        "group 1 of 2: 2026-10-17 09:00 – 2026-10-17 09:00, 2 assets",
    );
    let second = position(&output, "group 2 of 2");
    for name in ["DSCF0001.RAF", "DSCF0001.JPG"] {
        let at = position(&output, &format!("would copy  {name}"));
        assert!(first < at && at < second, "{}", stdout(&output));
    }
    assert!(position(&output, "would copy  DSCF0002.JPG") > second);
}
