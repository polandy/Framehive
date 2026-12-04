// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Job detection: the assets of one source split into job groups at long pauses
//! (IMPORT-024).

use domain::LocalDateTime;
use naming::{FileTimes, asset_date};

use crate::AssetFile;

/// The most minutes of a job gap, one week (IMPORT-024).
pub const MAX_JOB_GAP_MINUTES: u32 = 10_080;

/// The job gap of a profile that does not name one, four hours (IMPORT-024).
pub const DEFAULT_JOB_GAP_MINUTES: u32 = 240;

const SECONDS_PER_MINUTE: u64 = 60;
const SECONDS_PER_DAY: u64 = 86_400;

/// Splits `assets` into job groups: a new group starts where the time from the previous
/// asset, in capture time order, is greater than `job_gap_minutes`. A gap of `0` turns
/// detection off.
///
/// An asset is never split. Assets of equal time keep their order in `assets`. An asset
/// without files has no time and goes into the first group.
#[must_use]
pub fn detect_jobs(assets: &[Vec<AssetFile>], job_gap_minutes: u32) -> Vec<Vec<Vec<AssetFile>>> {
    let mut dated: Vec<(u64, &Vec<AssetFile>)> = Vec::new();
    let mut undated: Vec<&Vec<AssetFile>> = Vec::new();
    for files in assets {
        match asset_seconds(files) {
            Some(seconds) => dated.push((seconds, files)),
            None => undated.push(files),
        }
    }
    // A stable sort keeps the scan order of equal times.
    dated.sort_by_key(|(seconds, _)| *seconds);
    let gap = u64::from(job_gap_minutes) * SECONDS_PER_MINUTE;
    let mut groups: Vec<Vec<Vec<AssetFile>>> = Vec::new();
    let mut previous: Option<u64> = None;
    for (seconds, files) in dated {
        let starts_group = match previous {
            None => true,
            Some(before) => gap > 0 && seconds - before > gap,
        };
        if starts_group {
            groups.push(Vec::new());
        }
        previous = Some(seconds);
        if let Some(group) = groups.last_mut() {
            group.push(files.clone());
        }
    }
    if !undated.is_empty() {
        if groups.is_empty() {
            groups.push(Vec::new());
        }
        if let Some(first) = groups.first_mut() {
            first.extend(undated.into_iter().cloned());
        }
    }
    groups
}

/// The time of an asset in seconds, as `{date:…}` dates it, or `None` without files.
fn asset_seconds(files: &[AssetFile]) -> Option<u64> {
    let times: Vec<FileTimes> = files
        .iter()
        .map(|file| FileTimes {
            role: file.role,
            capture_time: file.capture_time,
            modification_time: file.modification_time,
        })
        .collect();
    asset_date(&times).map(|date| seconds_since_year_one(date.time))
}

/// Wall-clock seconds from 0001-01-01 00:00:00; only differences are used.
fn seconds_since_year_one(time: LocalDateTime) -> u64 {
    let years_before = u64::from(time.year()) - 1;
    let leap_days = years_before / 4 - years_before / 100 + years_before / 400;
    let days = years_before * 365 + leap_days + u64::from(time.day_of_year()) - 1;
    days * SECONDS_PER_DAY
        + u64::from(time.hour()) * 3_600
        + u64::from(time.minute()) * 60
        + u64::from(time.second())
}
