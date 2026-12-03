// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! What an import run reports: per file, and through a [`ProgressSink`] while it runs
//! (ADR 0020 §1).

use std::io;
use std::path::{Path, PathBuf};

use domain::Checksum;
use files::{CopyError, PlainReason};
use history::HistoryError;
use metadata::NoCaptureTime;
use metadata::xmp::SidecarError;
use naming::{RenderError, SequenceError};

use crate::backup::{BackupCounts, BackupDestinationError, BackupReport};
use crate::conflicts::ConflictError;
use crate::destinations::{DestinationNotCreated, DestinationNotWritable, VideoDestinationError};
use crate::free_space::{FreeSpaceUnknown, NotEnoughSpace};
use crate::job_code::MissingJobCode;
use crate::scan::{LeftOut, LeftOutReason, ScanError, SourceScan};
use crate::sequence::MixedSequenceKinds;

mod sidecars;

pub use sidecars::{CarriedSidecar, ExistingValue, ExistingValueResult, SidecarField};

/// Receives the progress of an [`ImportRun`](crate::ImportRun) on the caller's thread,
/// as each step happens.
pub trait ProgressSink {
    /// The source was scanned; the run now dates, names and copies `scan.files`.
    fn scan_finished(&mut self, scan: &SourceScan);
    /// The run starts to resolve and copy the file at `path`, relative to the source.
    fn file_started(&mut self, path: &Path);
    /// The file is done: copied, not copied, or failed.
    fn file_finished(&mut self, report: &FileReport);
    /// Asked before each file: whether the run goes on. When it answers `false`, the
    /// run ends without starting the remaining files (IMPORT-004, "Stopping"). The
    /// default goes on.
    fn should_continue(&mut self) -> bool {
        true
    }
}

/// A [`ProgressSink`] that ignores every step, for callers that only need the
/// [`ImportSummary`].
#[derive(Debug, Clone, Copy, Default)]
pub struct NoProgress;

impl ProgressSink for NoProgress {
    fn scan_finished(&mut self, _scan: &SourceScan) {}
    fn file_started(&mut self, _path: &Path) {}
    fn file_finished(&mut self, _report: &FileReport) {}
}

/// What happened to one file the scan found.
#[derive(Debug)]
pub struct FileReport {
    /// The file, relative to the source.
    pub path: PathBuf,
    /// Why the file has no capture time, when it is dated by its modification time
    /// (CORE-005); `None` when it is dated by its capture time or failed before it
    /// was dated.
    pub dated_by_modification_time: Option<NoCaptureTime>,
    /// What happened to it at the import destination.
    pub outcome: FileOutcome,
    /// What happened to it at each backup destination, in the order of the settings
    /// (IMPORT-007). Empty when the file is not backed up: when it failed before it
    /// was copied, was skipped or is a duplicate, and in a dry run.
    pub backups: Vec<BackupReport>,
    /// Whether its target is below the video destination rather than the import
    /// destination: a video of a run whose video destination is a folder of its own
    /// (IMPORT-013).
    pub in_video_destination: bool,
    /// The locations it must be verified at for the source to be formatted
    /// (IMPORT-008): its import destination and each of its backup destinations,
    /// which are the video ones for a video (IMPORT-013).
    pub required_locations: usize,
    /// Its XMP sidecar, relative to the destination with `/` between segments: the
    /// one written, or in a dry run the one that would be written (IMPORT-019).
    /// `None` when it gets none. It is a carried-along sidecar when the values went
    /// into one (IMPORT-020).
    pub sidecar: Option<String>,
    /// The source sidecars that came with it, in byte order of their paths
    /// (IMPORT-020).
    pub carried_sidecars: Vec<CarriedSidecar>,
    /// The values the carried-along sidecar already had that differ from the
    /// import's, and which of them it now holds (IMPORT-020.7).
    pub existing_values: Vec<ExistingValue>,
    /// Why a sidecar could not be written at the import destination. The copy stays
    /// recorded as imported, and a re-run writes the sidecar (IMPORT-019.16).
    pub sidecar_error: Option<SidecarError>,
}

/// What happened to one file.
#[derive(Debug)]
pub enum FileOutcome {
    /// Copied to `target` and verified (IMPORT-004).
    Copied {
        /// The path relative to the destination, with `/` between segments.
        target: String,
        /// The checksum of the content, of the source and of the target.
        checksum: Checksum,
    },
    /// A dry run: the file would be copied to `target`; nothing was written.
    WouldCopy {
        /// The path relative to the destination, with `/` between segments.
        target: String,
    },
    /// The destination already holds the content at `target`; not copied (IMPORT-003).
    AlreadyImported {
        /// The existing file, relative to the destination.
        target: String,
    },
    /// The import history holds a verified copy of the file at the import destination;
    /// not copied, and the destination is not looked at (IMPORT-009).
    ImportedBefore {
        /// The target of the most recent recorded copy, relative to the destination.
        target: String,
    },
    /// An earlier file of the run has the same target and content; not copied.
    DuplicateOf {
        /// The earlier file, relative to the source.
        earlier: PathBuf,
    },
    /// The target holds a different file and the conflict policy is `skip`.
    SkippedNameConflict {
        /// The planned target.
        target: String,
    },
    /// The file failed; nothing of it is left at the destination.
    Failed(FileError),
}

impl FileOutcome {
    /// The outcome in a word, as the diagnostic output names it.
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            FileOutcome::Copied { .. } => "copied",
            FileOutcome::WouldCopy { .. } => "would copy",
            FileOutcome::AlreadyImported { .. } => "already imported",
            FileOutcome::ImportedBefore { .. } => "imported before",
            FileOutcome::DuplicateOf { .. } => "duplicate",
            FileOutcome::SkippedNameConflict { .. } => "skipped",
            FileOutcome::Failed(_) => "failed",
        }
    }
}

/// Why one file failed. The run goes on with the next file (IMPORT-004.11).
#[derive(Debug, thiserror::Error)]
pub enum FileError {
    /// The file could not be read to find its capture time or its checksum.
    #[error("cannot be read: {}", PlainReason(.error))]
    CannotBeRead {
        /// The error of the file system.
        #[source]
        error: io::Error,
    },
    /// The file name is not valid UTF-8, so no target name can be made from it.
    #[error("the file name is not valid UTF-8")]
    NameNotUtf8,
    /// The modification time is outside the years 0 to 9999 in local time.
    #[error("the modification time cannot be shown as a local date and time")]
    ModificationTimeOutOfRange,
    /// The name template gives no valid target for this file (IMPORT-001).
    #[error("cannot be named: {0}")]
    CannotBeNamed(#[source] RenderError),
    /// The target holds a different file and the conflict policy is `fail`
    /// (IMPORT-003).
    #[error("name conflict: {target} holds a different file")]
    NameConflict {
        /// The planned target.
        target: String,
    },
    /// A folder of the target path is a file at the destination (IMPORT-017).
    #[error("the target folder {} is a file", folder.display())]
    TargetFolderIsAFile {
        /// The file in the way.
        folder: PathBuf,
    },
    /// The import plan has no entry for this file. Never expected: the plan has one
    /// entry for each file that could be dated; reported instead of panicking.
    #[error("the import plan has no target for this file")]
    NotPlanned,
    /// The target folder or a file to compare with could not be read.
    #[error(transparent)]
    CannotCheckTarget(#[from] ConflictError),
    /// A step of the verified copy failed (IMPORT-004).
    #[error(transparent)]
    Copy(#[from] CopyError),
}

/// Why an import run did not start. Nothing was copied.
#[derive(Debug, thiserror::Error)]
pub enum RunError {
    /// A template uses `{job}`, but the import has no job code (IMPORT-006).
    #[error(transparent)]
    MissingJobCode(#[from] MissingJobCode),
    /// The two templates number by different sequence kinds (IMPORT-018).
    #[error(transparent)]
    MixedSequenceKinds(#[from] MixedSequenceKinds),
    /// The source cannot be scanned (IMPORT-005).
    #[error(transparent)]
    Scan(#[from] ScanError),
    /// The clock shows a time outside the years 0 to 9999 in local time.
    #[error("the current time cannot be shown as a local date and time")]
    ImportTimeOutOfRange,
    /// The import cannot get its sequence numbers (IMPORT-002).
    #[error(transparent)]
    Sequence(#[from] SequenceError),
    /// A backup destination is invalid (IMPORT-007.11).
    #[error(transparent)]
    BackupDestination(#[from] BackupDestinationError),
    /// The video destination is invalid (IMPORT-013.8).
    #[error(transparent)]
    VideoDestination(#[from] VideoDestinationError),
    /// A video backup destination is invalid (IMPORT-013.8).
    #[error("invalid video backup destination {}: {}", .0.path.display(), .0.problem)]
    VideoBackupDestination(BackupDestinationError),
    /// A file system cannot hold what the run writes to it (IMPORT-012).
    #[error(transparent)]
    NotEnoughSpace(#[from] NotEnoughSpace),
    /// A missing destination cannot be created when the run starts (IMPORT-012).
    #[error(transparent)]
    DestinationNotCreated(#[from] DestinationNotCreated),
    /// A destination cannot be written to (CLI-001).
    #[error(transparent)]
    DestinationNotWritable(#[from] DestinationNotWritable),
    /// The import history cannot be used (IMPORT-009).
    #[error(transparent)]
    History(#[from] HistoryError),
    /// The run would write XMP sidecars, but it was given no XML syntax to write them
    /// with (IMPORT-019).
    #[error("the import would write XMP sidecars but has no XML syntax to write them")]
    SidecarsWithoutXmlSyntax,
    /// The thread that reads the source cannot be started (IMPORT-022, ADR 0049).
    #[error("the thread that reads the source cannot be started: {0}")]
    SourceThread(#[source] io::Error),
}

/// The result of a finished import run, in scan order.
#[derive(Debug, Default)]
pub struct ImportSummary {
    /// What happened to each file the scan found.
    pub files: Vec<FileReport>,
    /// The files and folders the scan left out.
    pub left_out: Vec<LeftOut>,
    /// Whether the [`ProgressSink`] stopped the run before every file was done; the
    /// files it did not start are not in `files`.
    pub stopped: bool,
    /// Whether the run was a dry run: it only reported where each file would go and
    /// wrote nothing (IMPORT-004).
    pub dry_run: bool,
    /// Why the import history could not record a copy or the end of the run. The run
    /// stopped after the file whose copy it could not record (IMPORT-009.16); the
    /// files it did not start are not in `files`.
    pub history_error: Option<HistoryError>,
    /// What each backup destination got, in the order of the settings (IMPORT-007).
    pub backups: Vec<BackupCounts>,
    /// The destinations whose free space could not be read when the run started; the
    /// run went on without checking them (IMPORT-012).
    pub free_space_unknown: Vec<FreeSpaceUnknown>,
    /// The `.part` files and unverified targets that failed copies could not remove,
    /// in the order of the files; the user has to remove them.
    pub left_behind: Vec<PathBuf>,
}

impl ImportSummary {
    /// Whether a file failed, the scan could not read a file or folder, or the import
    /// history could not record (CLI-001, exit code 1).
    #[must_use]
    pub fn has_failures(&self) -> bool {
        let failed = |report: &FileReport| {
            matches!(report.outcome, FileOutcome::Failed(_)) || report.sidecar_error.is_some()
        };
        self.history_error.is_some()
            || self.files.iter().any(failed)
            || self
                .left_out
                .iter()
                .any(|left_out| matches!(left_out.reason, LeftOutReason::CannotBeRead(_)))
    }
}
