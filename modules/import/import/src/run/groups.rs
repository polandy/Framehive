// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The job groups of a scanned source (IMPORT-024): the scan split at long pauses.

use std::path::Path;

use domain::LocalDateTime;
use naming::{FileTimes, asset_date};

use super::ImportRun;
use crate::job_detection::detect_job_indices;
use crate::plan::AssetFile;
use crate::scan::SourceScan;

/// One job group of a source: the part of the scan taken close together in time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobGroup {
    /// The files of the group in scan order; the first group also holds the files that
    /// have no time and the files left out.
    pub scan: SourceScan,
    /// The earliest time of the group, as `{date:…}` dates it; `None` without a dated file.
    pub first: Option<LocalDateTime>,
    /// The latest time of the group; `None` without a dated file.
    pub last: Option<LocalDateTime>,
}

impl ImportRun<'_> {
    /// Splits `scan` into job groups by the job gap `job_gap_minutes` (IMPORT-024). A
    /// file whose time cannot be read counts as one without a time. A scan without files
    /// gives no group.
    #[must_use]
    pub fn job_groups(
        &self,
        source: &Path,
        scan: &SourceScan,
        job_gap_minutes: u32,
    ) -> Vec<JobGroup> {
        let assets: Vec<Vec<AssetFile>> = scan
            .files
            .iter()
            .map(|file| {
                self.date(source, file)
                    .map(|dated| vec![dated.asset_file])
                    .unwrap_or_default()
            })
            .collect();
        let mut groups: Vec<JobGroup> = detect_job_indices(&assets, job_gap_minutes)
            .into_iter()
            .map(|mut indices| {
                indices.sort_unstable();
                let times: Vec<LocalDateTime> = indices
                    .iter()
                    .filter_map(|&index| asset_time(&assets[index]))
                    .collect();
                JobGroup {
                    scan: SourceScan {
                        files: indices
                            .iter()
                            .map(|&index| scan.files[index].clone())
                            .collect(),
                        left_out: Vec::new(),
                    },
                    first: times.iter().min().copied(),
                    last: times.iter().max().copied(),
                }
            })
            .collect();
        if let Some(first) = groups.first_mut() {
            first.scan.left_out.clone_from(&scan.left_out);
        }
        groups
    }
}

fn asset_time(files: &[AssetFile]) -> Option<LocalDateTime> {
    let times: Vec<FileTimes> = files
        .iter()
        .map(|file| FileTimes {
            role: file.role,
            capture_time: file.capture_time,
            modification_time: file.modification_time,
        })
        .collect();
    asset_date(&times).map(|date| date.time)
}
