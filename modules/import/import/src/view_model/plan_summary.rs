// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use domain::LocalDateTime;

use crate::{FilePlan, PlannedRun};

/// The counts and dates of a planned run that its summary shows (CLI-003, "Plan summary").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlanSummary {
    /// The files in the plan.
    pub total_files: usize,
    /// The files the import history knows.
    pub imported_before: usize,
    /// The files the scan left out.
    pub left_out: usize,
    /// The first and last capture date of the files that get a name, if any.
    pub captured: Option<(LocalDateTime, LocalDateTime)>,
}

impl PlanSummary {
    /// Summarizes `plan`.
    #[must_use]
    pub fn of(plan: &PlannedRun) -> Self {
        let files = plan.files();
        let imported_before = files
            .iter()
            .filter(|file| matches!(file.planned, Ok(FilePlan::ImportedBefore { .. })))
            .count();
        let dates = files
            .iter()
            .filter_map(|file| file.planned.as_ref().ok()?.named())
            .map(|planned| planned.date);
        let captured = dates.clone().min().zip(dates.max());
        Self {
            total_files: files.len(),
            imported_before,
            left_out: plan.left_out().len(),
            captured,
        }
    }

    /// The files that were not imported before.
    #[must_use]
    pub fn new_files(&self) -> usize {
        self.total_files - self.imported_before
    }

    /// Whether the plan has files and every one was imported before.
    #[must_use]
    pub fn nothing_new(&self) -> bool {
        self.total_files > 0 && self.imported_before == self.total_files
    }
}
