// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use import::LeftOutReason;

use super::*;

fn report(path: &str, outcome: FileOutcome) -> FileReport {
    FileReport {
        path: PathBuf::from(path),
        dated_by_modification_time: None,
        outcome,
        backups: Vec::new(),
        in_video_destination: false,
        required_locations: 1,
        sidecar: None,
        carried_sidecars: Vec::new(),
        existing_values: Vec::new(),
        sidecar_error: None,
    }
}

/// spec: IMPORT-019.16
#[test]
fn a_failed_sidecar_is_printed_as_its_own_line() {
    let mut copied = report(
        "DSCF0042.RAF",
        FileOutcome::DuplicateOf {
            earlier: PathBuf::from("DSCF0041.RAF"),
        },
    );
    copied.sidecar_error = Some(metadata::xmp::SidecarError {
        path: PathBuf::from("/library/a.RAF.xmp"),
        kind: metadata::xmp::SidecarErrorKind::NotAFile,
        part_left: None,
    });
    let mut printer = ReportPrinter::new(Vec::new(), false);

    printer.file_finished(&copied);

    let written = String::from_utf8(printer.take_written()).unwrap();
    assert!(
        written.contains("failed  sidecar of DSCF0042.RAF: "),
        "{written}"
    );
    assert!(written.contains("/library/a.RAF.xmp"), "{written}");
}

#[test]
fn a_duplicate_names_the_earlier_file() {
    let duplicate = report(
        "DCIM/101/DSCF0001.RAF",
        FileOutcome::DuplicateOf {
            earlier: PathBuf::from("DCIM/100/DSCF0001.RAF"),
        },
    );

    assert_eq!(
        file_line(&duplicate),
        "duplicate  DCIM/101/DSCF0001.RAF = DCIM/100/DSCF0001.RAF"
    );
}

/// spec: CLI-024.5
#[test]
fn a_crafted_name_is_escaped_in_each_line() {
    let copied = report(
        "a\u{1b}[2J\nb.jpg",
        FileOutcome::DuplicateOf {
            earlier: PathBuf::from("c\rd.jpg"),
        },
    );

    assert_eq!(
        file_line(&copied),
        "duplicate  a\\u001b[2J\\nb.jpg = c\\rd.jpg"
    );
}

/// spec: CLI-024.5
#[test]
fn a_crafted_name_is_escaped_in_a_left_out_line() {
    let left_out = LeftOut {
        path: PathBuf::from("a\u{85}b"),
        reason: LeftOutReason::Hidden,
    };

    assert!(left_out_line(&left_out).contains("a\\u0085b"));
}

#[test]
fn the_summary_counts_each_outcome_and_what_was_left_out() {
    let summary = ImportSummary {
        files: vec![
            report(
                "a.jpg",
                FileOutcome::WouldCopy {
                    target: "a.jpg".to_owned(),
                },
            ),
            report(
                "b.jpg",
                FileOutcome::DuplicateOf {
                    earlier: PathBuf::from("a.jpg"),
                },
            ),
            report("c.jpg", FileOutcome::Failed(FileError::NotPlanned)),
        ],
        left_out: vec![LeftOut {
            path: PathBuf::from("notes.txt"),
            reason: LeftOutReason::UnsupportedType,
        }],
        stopped: false,
        dry_run: true,
        history_error: None,
        backups: Vec::new(),
        free_space_unknown: Vec::new(),
        left_behind: Vec::new(),
    };

    assert_eq!(
        summary_line(&summary, true),
        "1 would copy, 0 already imported, 1 duplicates, 0 skipped, 1 failed, 1 left out"
    );
}

/// spec: CLI-029.3
#[test]
fn identical_failures_in_one_folder_are_reported_as_one_line() {
    let failed = |name: &str| {
        report(
            name,
            FileOutcome::Failed(FileError::CannotBeRead {
                error: std::io::Error::from(std::io::ErrorKind::PermissionDenied),
            }),
        )
    };
    let mut printer = ReportPrinter::new(Vec::new(), false).collapsing_failures();

    printer.file_finished(&failed("DCIM/a/1.RAF"));
    printer.file_finished(&failed("DCIM/a/2.RAF"));
    printer.file_finished(&failed("DCIM/b/3.RAF"));
    assert!(printer.take_written().is_empty());
    printer.write_collapsed_failures();

    let written = String::from_utf8(printer.take_written()).unwrap();
    let lines: Vec<&str> = written.lines().collect();
    assert_eq!(lines.len(), 2, "{written}");
    assert!(
        lines[0].starts_with("2 files failed: cannot be read: "),
        "{written}"
    );
    assert!(lines[0].ends_with(" in DCIM/a"), "{written}");
    assert!(lines[1].contains("3.RAF"), "{written}");
}
