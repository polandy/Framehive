// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeSet;

use super::JobRequest;
use crate::{ImportRun, ImportSettings, PlannedRun, RunError, SourceScan};

/// Plans and starts the jobs of `requests` one after the other, in the order of the
/// groups, so each job reserves its sequence numbers before the next is planned and no
/// two groups claim a name (IMPORT-025.4). A job holds exactly the selected files of its
/// group (IMPORT-025.3) and takes its job code from its request.
///
/// # Errors
///
/// The first [`RunError`] of planning or starting a job; the jobs started before it stay
/// started.
pub fn start_group_jobs(
    run: &ImportRun<'_>,
    settings: &ImportSettings<'_>,
    scan: &SourceScan,
    requests: &[JobRequest],
) -> Result<Vec<PlannedRun>, RunError> {
    let mut started = Vec::new();
    for request in requests {
        let names: BTreeSet<&str> = request
            .assets
            .iter()
            .flatten()
            .map(|file| file.file_name.as_str())
            .collect();
        let group_scan = SourceScan {
            files: scan
                .files
                .iter()
                .filter(|file| {
                    file.path
                        .file_name()
                        .and_then(|name| name.to_str())
                        .is_some_and(|name| names.contains(name))
                })
                .cloned()
                .collect(),
            left_out: Vec::new(),
        };
        let group_settings = ImportSettings {
            job_code: request.job_code.as_ref(),
            ..*settings
        };
        let plan = run.plan(&group_settings, &group_scan)?;
        started.push(run.start(&group_settings, plan)?);
    }
    Ok(started)
}
