// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The verdict on formatting the source: a minimum of locations and files the scan may
//! have missed (IMPORT-008).

#![allow(clippy::unwrap_used, reason = "test helpers may panic on bad fixtures")]

use std::path::PathBuf;

use domain::Checksum;
use import::{
    BackupCounts, BackupOutcome, BackupReport, FileOutcome, FileReport, FormatReadiness,
    FormatVerdict, ImportSummary, LeftOut, LeftOutReason,
};

const BACKUP: &str = "/backup";

fn left_out(path: &str, reason: LeftOutReason) -> LeftOut {
    LeftOut {
        path: PathBuf::from(path),
        reason,
    }
}

/// A finished run with `DSCF0001.RAF` copied, backed up to `backup_destinations`.
fn summary(backup_destinations: &[&str]) -> ImportSummary {
    let file = FileReport {
        path: PathBuf::from("DSCF0001.RAF"),
        dated_by_modification_time: None,
        outcome: FileOutcome::Copied {
            target: "2026/DSCF0001.RAF".to_owned(),
            checksum: Checksum::new(Checksum::BLAKE3, vec![7; 32]).unwrap(),
        },
        backups: backup_destinations
            .iter()
            .map(|destination| BackupReport {
                destination: PathBuf::from(destination),
                outcome: BackupOutcome::BackedUp,
            })
            .collect(),
        in_video_destination: false,
        required_locations: 1 + backup_destinations.len(),
        sidecar: None,
        carried_sidecars: Vec::new(),
        existing_values: Vec::new(),
        sidecar_error: None,
    };
    ImportSummary {
        files: vec![file],
        backups: backup_destinations
            .iter()
            .map(|destination| BackupCounts {
                destination: PathBuf::from(destination),
                receives_photos: true,
                ..BackupCounts::default()
            })
            .collect(),
        ..ImportSummary::default()
    }
}

/// spec: IMPORT-008.16
#[test]
fn a_single_location_does_not_reach_the_minimum_of_two() {
    let readiness = FormatReadiness::of(&summary(&[]));

    assert_eq!(
        readiness.verdict(2),
        FormatVerdict::TooFewLocations { locations: 1 }
    );
    assert_eq!(readiness.verdict(1), FormatVerdict::Ready);
}

/// spec: IMPORT-008.16
#[test]
fn two_locations_reach_the_minimum_of_two() {
    let readiness = FormatReadiness::of(&summary(&[BACKUP]));

    assert_eq!(readiness.verdict(2), FormatVerdict::Ready);
    assert_eq!(
        readiness.verdict(3),
        FormatVerdict::TooFewLocations { locations: 2 }
    );
}

/// spec: IMPORT-008.17
#[test]
fn files_the_scan_may_have_missed_are_named_and_keep_the_verdict_from_ready() {
    let mut run = summary(&[BACKUP]);
    run.left_out = vec![
        left_out("MISC/CAMERA.DAT", LeftOutReason::UnsupportedType),
        left_out(".Trashes", LeftOutReason::Hidden),
        left_out("LINK.RAF", LeftOutReason::SymbolicLink),
        left_out("clip.XYZ", LeftOutReason::UnsupportedType),
    ];

    let readiness = FormatReadiness::of(&run);

    assert_eq!(readiness.verdict(2), FormatVerdict::UncheckedFiles);
    assert_eq!(
        readiness.unchecked,
        vec![
            left_out("LINK.RAF", LeftOutReason::SymbolicLink),
            left_out("clip.XYZ", LeftOutReason::UnsupportedType),
        ]
    );
}

/// spec: IMPORT-008.17
#[test]
fn known_non_media_files_leave_the_verdict_ready() {
    let mut run = summary(&[BACKUP]);
    run.left_out = vec![
        left_out("MISC/CAMERA.dat", LeftOutReason::UnsupportedType),
        left_out(".Trashes", LeftOutReason::Hidden),
    ];

    assert_eq!(FormatReadiness::of(&run).verdict(2), FormatVerdict::Ready);
}
