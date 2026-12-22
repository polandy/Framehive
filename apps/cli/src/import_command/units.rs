// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The jobs a source is split into: one per job group, or the whole source (CLI-031).

use std::path::Path;

use import::{ImportRun, JobCode, SourceScan};

use super::folders::Folders;
use super::groups::header;
use super::run::NotStarted;
use super::{ChosenSettings, check_job_code};
use crate::arguments::ImportArguments;

/// A part of the scan that is imported as one job: a job group, or the whole source.
pub(super) struct Unit {
    pub(super) scan: SourceScan,
    /// The group's number from 1, the number of groups and the dry-run header; `None`
    /// for a source imported as one job.
    pub(super) group: Option<(usize, usize, String)>,
}

/// Splits `scan` into the jobs to run (CLI-031): one per job group when the groups are
/// shown or split, else the whole source.
///
/// # Errors
///
/// Returns the message for a `--group-job-code` of a group the source has not, or for a
/// group without a job code when a template needs one.
pub(super) fn job_units(
    (arguments, chosen, folders): (&ImportArguments, &ChosenSettings, &Folders),
    run: &ImportRun<'_>,
    scan: SourceScan,
) -> Result<Vec<Unit>, NotStarted> {
    let detect = chosen.job_gap_minutes > 0 && (arguments.dry_run || chosen.split_jobs);
    let groups = if detect {
        run.job_groups(&folders.source, &scan, chosen.job_gap_minutes)
    } else {
        Vec::new()
    };
    let total = groups.len();
    chosen.group_codes.check_total(total.max(1))?;
    if total < 2 {
        let code = group_job_code(chosen, 1);
        check_job_code(&chosen.template, chosen.video_template.as_ref(), code).map_err(
            |error| NotStarted::from(format!("{error}; give one with --job-code <text>")),
        )?;
        return Ok(vec![Unit { scan, group: None }]);
    }
    let units: Vec<Unit> = groups
        .into_iter()
        .enumerate()
        .map(|(index, group)| Unit {
            group: Some((index + 1, total, header(index + 1, total, &group))),
            scan: group.scan,
        })
        .collect();
    for number in 1..=total {
        let code = group_job_code(chosen, number);
        check_job_code(&chosen.template, chosen.video_template.as_ref(), code)
            .map_err(|_| NotStarted::from(format!("group {number} has no job code")))?;
    }
    Ok(units)
}

/// The job code of group `number`: its own, else the one of `--job-code` or the profile.
pub(super) fn group_job_code(chosen: &ChosenSettings, number: usize) -> Option<&JobCode> {
    chosen.group_codes.get(number).or(chosen.job_code.as_ref())
}

/// The line before the summary of the job of `unit`: for a job group, the source as
/// given with the group; for one of several sources, the source (CLI-015, CLI-031).
pub(super) fn heading(
    source: &Path,
    several: bool,
    chosen: &ChosenSettings,
    unit: &Unit,
) -> Option<String> {
    match &unit.group {
        Some((number, total, _)) => {
            let code = group_job_code(chosen, *number)
                .map(|code| format!(" ({})", code.as_str()))
                .unwrap_or_default();
            Some(format!(
                "{}, group {number} of {total}{code}:",
                source.display()
            ))
        }
        None => several.then(|| format!("{}:", source.display())),
    }
}
