// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The import screen's progress and end verdict (IMPORT-025).

#![allow(clippy::unwrap_used, reason = "test helpers may panic on bad fixtures")]

use std::path::PathBuf;

use import::{
    BackupError, BackupOutcome, BackupReport, DestinationProgress, FileOutcome, FileReport,
    ImportSummary, JobProgress, SourceRelease,
};

fn progress(planned: usize, verified: usize) -> JobProgress {
    JobProgress {
        profile: "Vacation".to_owned(),
        job_code: Some("Dolomiten".to_owned()),
        planned,
        verified,
        throughput: "612 MB/s".to_owned(),
        remaining: "0:42".to_owned(),
        source: "Fujifilm X-T5".to_owned(),
        destination: DestinationProgress {
            name: "~/Pictures/Archive".to_owned(),
            verified,
        },
        backups: Vec::new(),
        queue: Vec::new(),
        log: Vec::new(),
        waiting: None,
        release: None,
    }
}

/// spec: IMPORT-025.8
#[test]
fn progress_shows_the_files_done_of_the_files_planned() {
    let progress = progress(42, 10);
    assert_eq!(progress.files_text(), "10 / 42");
    assert_eq!(progress.job_code.as_deref(), Some("Dolomiten"));
    assert_eq!(progress.profile, "Vacation");
}

fn report(name: &str, backup: BackupOutcome) -> FileReport {
    FileReport {
        path: PathBuf::from(name),
        dated_by_modification_time: None,
        outcome: FileOutcome::Copied {
            target: format!("2026/{name}"),
            checksum: domain::Checksum::new(domain::Checksum::BLAKE3, vec![7; 32]).unwrap(),
        },
        backups: vec![BackupReport {
            destination: PathBuf::from("/nas"),
            outcome: backup,
        }],
        in_video_destination: false,
        required_locations: 2,
        sidecar: None,
        carried_sidecars: Vec::new(),
        existing_values: Vec::new(),
        sidecar_error: None,
    }
}

/// spec: IMPORT-025.9
#[test]
fn the_source_is_released_only_when_every_file_is_saved() {
    let failed = BackupOutcome::Failed(BackupError::NameConflict {
        path: PathBuf::from("/nas/b.JPG"),
    });
    let mut summary = ImportSummary::default();
    summary.files.push(report("a.JPG", BackupOutcome::BackedUp));
    assert!(SourceRelease::of(&summary).safe_to_format);
    summary.files.push(report("b.JPG", failed));
    let release = SourceRelease::of(&summary);
    assert!(!release.safe_to_format);
    assert_eq!(release.not_saved, [PathBuf::from("b.JPG")]);
}
