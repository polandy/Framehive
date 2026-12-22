// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use crate::{FilePlan, PlannedRun};

/// One line of the plan the screen shows: a file and where it would go (IMPORT-025.10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanRow {
    /// The file, relative to the source.
    pub source: PathBuf,
    /// The target relative to the destination, or `None` when the file cannot be named.
    pub target: Option<String>,
}

impl PlanRow {
    /// The rows of `plan`, in scan order: the same files and targets a dry run reports.
    #[must_use]
    pub fn of(plan: &PlannedRun) -> Vec<PlanRow> {
        plan.files()
            .iter()
            .map(|file| PlanRow {
                source: file.found.path.clone(),
                target: match &file.planned {
                    Ok(FilePlan::Named(planned)) => planned.target.as_ref().ok().cloned(),
                    Ok(FilePlan::ImportedBefore { target }) => Some(target.clone()),
                    Err(_) => None,
                },
            })
            .collect()
    }
}
