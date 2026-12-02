// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The backup lines of an import report (CLI-005).

use std::path::{Path, PathBuf};

use import::{BackupError, BackupOutcome, BackupReport, ImportSummary};

/// A backup destination as the import run knows it, and as the report names it.
#[derive(Debug, Clone)]
pub(crate) struct BackupName {
    /// The resolved path, as in the settings of the run.
    pub(crate) path: PathBuf,
    /// The folder as the person gave it (CLI-005).
    pub(crate) shown: PathBuf,
}

/// The folder a backup destination is named by in the report: as given, if known.
fn shown<'n>(path: &'n Path, names: &'n [BackupName]) -> std::path::Display<'n> {
    names
        .iter()
        .find(|name| name.path == path)
        .map_or(path, |name| name.shown.as_path())
        .display()
}

/// The indented line of one backup of a file (CLI-005, "Report").
pub(crate) fn backup_line(backup: &BackupReport, names: &[BackupName]) -> String {
    let folder = shown(&backup.destination, names);
    match &backup.outcome {
        BackupOutcome::BackedUp => format!("  backed up  {folder}"),
        BackupOutcome::AlreadyBackedUp => format!("  already backed up  {folder}"),
        BackupOutcome::BackedUpBefore => format!("  backed up before  {folder}"),
        BackupOutcome::Failed(error) => {
            format!(
                "  backup failed  {folder}: {}",
                backup_failure_reason(error)
            )
        }
    }
}

/// The reason of a failed backup; a name conflict reads as for a failed file.
fn backup_failure_reason(error: &BackupError) -> String {
    match error {
        BackupError::NameConflict { .. } => "name conflict".to_owned(),
        error => error.to_string(),
    }
}

/// The line of each backup destination after the summary line (CLI-005).
pub(crate) fn backup_summary_lines(summary: &ImportSummary, names: &[BackupName]) -> Vec<String> {
    summary
        .backups
        .iter()
        .map(|counts| {
            format!(
                "backup {}: {} backed up, {} already backed up, {} failed",
                shown(&counts.destination, names),
                counts.backed_up,
                // Backed up before counts as already backed up (CLI-008).
                counts.already_backed_up + counts.backed_up_before,
                counts.failed
            )
        })
        .collect()
}

/// Whether a file failed at a backup destination, which makes the exit code 1
/// (CLI-005); `ImportSummary::has_failures` counts only the import destination.
pub(crate) fn has_backup_failures(summary: &ImportSummary) -> bool {
    summary.backups.iter().any(|counts| counts.failed > 0)
}
