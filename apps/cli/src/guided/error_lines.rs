// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The lines of the guided import for an import that cannot be planned or started.

use crate::shown;
use devices::Device;
use files::PlainReason;
use history::HistoryError;
use import::RunError;

/// The line for a plan that cannot be made; a history that cannot be used has its own
/// line (CLI-008).
pub(super) fn plan_error_line(card: &Device, error: &RunError) -> String {
    match error {
        RunError::History(error) => history_line(error),
        error => format!("Could not plan {}: {error}", card.name()),
    }
}

/// The line for an import that could not start: the import history cannot be used
/// (CLI-008), a destination cannot be created (CLI-003), or another run error.
pub(super) fn start_error_line(card: &Device, error: &RunError) -> String {
    match error {
        RunError::History(error) => history_line(error),
        RunError::DestinationNotCreated(not_created) => format!(
            "Could not create {}: {}",
            shown::path(&not_created.destination),
            not_created.error
        ),
        RunError::DestinationNotWritable(not_writable) => format!(
            "Could not write to {}: {}",
            shown::path(&not_writable.destination),
            PlainReason(&not_writable.error)
        ),
        error => format!("Could not import {}: {error}", card.name()),
    }
}

/// The line for an import history that cannot be used (CLI-008).
pub(super) fn history_line(error: &HistoryError) -> String {
    format!(
        "The import history {} cannot be used: {}",
        shown::path(&error.file),
        error.reason
    )
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    /// spec: CLI-024.5
    #[test]
    fn a_crafted_history_path_is_escaped() {
        let error = HistoryError {
            file: PathBuf::from("/state/\u{1b}[2J\nhistory"),
            reason: "locked".to_owned(),
        };

        assert_eq!(
            history_line(&error),
            "The import history /state/\\u001b[2J\\nhistory cannot be used: locked"
        );
    }
}
