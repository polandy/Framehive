// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use crate::{FormatBlocker, FormatReadiness, ImportSummary};

/// Where one destination stands: the import destination or a backup (IMPORT-025,
/// "Progress").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DestinationProgress {
    /// The destination as the user named it.
    pub name: String,
    /// The files verified there so far.
    pub verified: usize,
}

/// Why a job waits and which numbers it reserved (IMPORT-015).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaitReason {
    /// The resource the job waits for, in plain words.
    pub reason: String,
    /// The sequence numbers reserved, e.g. `0455–0668`.
    pub reserved: String,
}

/// A job behind the shown one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueuedJob {
    /// The source, the profile and the file count, in one line.
    pub description: String,
    /// Whether it waits, and why.
    pub waiting: Option<WaitReason>,
}

/// A line of the activity log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogLine {
    /// The time, `HH:MM:SS`.
    pub time: String,
    /// The file or the thing the line is about.
    pub subject: String,
    /// What happened to it.
    pub state: String,
    /// Whether the line is a warning.
    pub warning: bool,
}

/// Whether the source can be formatted when a job ends (IMPORT-025, "Progress").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceRelease {
    /// True only when every file exists at every destination with a matching checksum.
    pub safe_to_format: bool,
    /// The files that keep the source, relative to it.
    pub not_saved: Vec<PathBuf>,
}

impl SourceRelease {
    /// The verdict of the finished job behind `summary`, from the format readiness
    /// (IMPORT-008), which the CLI shows as well (IMPORT-025.9).
    #[must_use]
    pub fn of(summary: &ImportSummary) -> Self {
        let readiness = FormatReadiness::of(summary);
        let not_saved = readiness
            .blockers
            .iter()
            .map(|blocker| match blocker {
                FormatBlocker::NotSaved { path, .. } | FormatBlocker::LeftOut { path, .. } => {
                    path.clone()
                }
            })
            .collect();
        Self {
            safe_to_format: readiness.can_be_formatted(),
            not_saved,
        }
    }
}

/// What the progress screen shows of the one job it follows. The caller updates the
/// fields from the job's events; the screen only displays them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobProgress {
    /// The profile's name.
    pub profile: String,
    /// The job code, if the job has one.
    pub job_code: Option<String>,
    /// The files in the job's plan.
    pub planned: usize,
    /// The files verified at every destination.
    pub verified: usize,
    /// The throughput as shown, e.g. `612 MB/s`.
    pub throughput: String,
    /// The time remaining as shown, e.g. `0:42`.
    pub remaining: String,
    /// The source and what has been read of it.
    pub source: String,
    /// The import destination.
    pub destination: DestinationProgress,
    /// The backup destinations.
    pub backups: Vec<DestinationProgress>,
    /// The jobs behind this one.
    pub queue: Vec<QueuedJob>,
    /// The activity log, newest first.
    pub log: Vec<LogLine>,
    /// Why the job waits for a resource, if it does.
    pub waiting: Option<WaitReason>,
    /// How the job ended, once it has.
    pub release: Option<SourceRelease>,
}

impl JobProgress {
    /// The files done of the files planned, e.g. `10 / 42` (IMPORT-025.8).
    #[must_use]
    pub fn files_text(&self) -> String {
        format!("{} / {}", self.verified, self.planned)
    }

    /// The share done in percent, `0` for an empty plan.
    #[must_use]
    pub fn percent(&self) -> usize {
        (self.verified * 100).checked_div(self.planned).unwrap_or(0)
    }

    /// The warnings of the log.
    #[must_use]
    pub fn warnings(&self) -> usize {
        self.log.iter().filter(|line| line.warning).count()
    }
}
