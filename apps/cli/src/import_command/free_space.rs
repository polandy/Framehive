// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The free-space check of `framehive import` before a job starts, and its messages
//! with the folders as given (CLI-011).

use std::io::Write;
use std::path::PathBuf;

use import::{
    FreeSpaceUnknown, ImportRun, ImportSettings, PlannedRun, SharedFileSystem, SpaceShortage,
};
use import_wiring::environment::home_folder;

use super::folders::Folders;
use super::run::NotStarted;
use crate::guided::space_text;
use crate::warning_text::{same_disk, unknown_free_space};
use crate::write_warning;

/// Checks that each file system can hold what the run writes to it, before any folder
/// is created, and warns about each destination whose free space is unknown and each
/// backup on the file system of an earlier destination (CLI-011);
/// returns those destinations.
///
/// # Errors
///
/// Returns one message per file system that is short.
pub(super) fn check_free_space(
    run: &ImportRun<'_>,
    settings: &ImportSettings<'_>,
    folders: &Folders,
    plan: &PlannedRun,
    errors: &mut dyn Write,
) -> Result<Vec<PathBuf>, NotStarted> {
    let check = run.check_free_space(settings, plan);
    for unknown in &check.unknown {
        write_warning(errors, &unknown_free_space_message(unknown, folders));
    }
    for shared in &check.shared {
        write_warning(errors, &shared_file_system_message(shared, folders));
    }
    if check.shortages.is_empty() {
        return Ok(check
            .unknown
            .into_iter()
            .map(|unknown| unknown.destination)
            .collect());
    }
    Err(NotStarted {
        messages: check
            .shortages
            .iter()
            .map(|shortage| shortage_message(shortage, folders))
            .collect(),
        hint: None,
        ended_unexpectedly: false,
    })
}

/// `cannot tell the free space: <reason>`, then the folder as given (CLI-011, CLI-029).
pub(super) fn unknown_free_space_message(unknown: &FreeSpaceUnknown, folders: &Folders) -> String {
    unknown_free_space(
        unknown,
        folders.shown(&unknown.destination),
        home_folder().as_deref(),
    )
}

/// The same-disk statement, then the backup folder as given (CLI-011, CLI-029).
fn shared_file_system_message(shared: &SharedFileSystem, folders: &Folders) -> String {
    same_disk(
        folders.shown(&shared.backup_destination),
        home_folder().as_deref(),
    )
}

/// `not enough space at <folders as given>: needs 12.8 GB, 3.1 GB free` (CLI-011).
pub(super) fn shortage_message(shortage: &SpaceShortage, folders: &Folders) -> String {
    let shown = shortage
        .destinations
        .iter()
        .map(|destination| folders.shown(destination).display().to_string())
        .collect::<Vec<_>>()
        .join(", ");
    format!("not enough space at {shown}: {}", space_text(shortage))
}
