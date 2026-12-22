// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::{BTreeMap, BTreeSet};

use domain::LocalDateTime;
use naming::{FileTimes, asset_date};

use super::pairing::{pair_assets, split_name};
use crate::{AssetFile, JobCode, JobCodeError, detect_jobs};

/// The gaps the timeline slider offers (IMPORT-025, "Groups").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GapChoice {
    /// 15 minutes.
    Minutes15,
    /// 30 minutes.
    Minutes30,
    /// 1 hour.
    Hours1,
    /// 2 hours.
    Hours2,
    /// 6 hours.
    Hours6,
    /// 24 hours.
    Hours24,
}

impl GapChoice {
    /// Every choice, shortest first: the stops of the slider.
    pub const ALL: [GapChoice; 6] = [
        GapChoice::Minutes15,
        GapChoice::Minutes30,
        GapChoice::Hours1,
        GapChoice::Hours2,
        GapChoice::Hours6,
        GapChoice::Hours24,
    ];

    /// The gap in minutes.
    #[must_use]
    pub fn minutes(self) -> u32 {
        match self {
            GapChoice::Minutes15 => 15,
            GapChoice::Minutes30 => 30,
            GapChoice::Hours1 => 60,
            GapChoice::Hours2 => 120,
            GapChoice::Hours6 => 360,
            GapChoice::Hours24 => 1_440,
        }
    }

    /// The gap as the slider labels it, e.g. `30 min` or `2 h`.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            GapChoice::Minutes15 => "15 min",
            GapChoice::Minutes30 => "30 min",
            GapChoice::Hours1 => "1 h",
            GapChoice::Hours2 => "2 h",
            GapChoice::Hours6 => "6 h",
            GapChoice::Hours24 => "24 h",
        }
    }

    /// The choice closest to the profile's `job_gap_minutes`, where the screen starts.
    #[must_use]
    pub fn nearest(job_gap_minutes: u32) -> Self {
        Self::ALL
            .into_iter()
            .min_by_key(|choice| choice.minutes().abs_diff(job_gap_minutes))
            .unwrap_or(GapChoice::Hours6)
    }
}

/// Which files the overview lists (IMPORT-025, "Overview").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListedFiles {
    /// Only the files that are not imported yet.
    New,
    /// Every file.
    All,
}

/// One entry of the overview: an asset, so a RAW+JPEG pair is one entry (IMPORT-025.7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverviewEntry {
    /// Names the entry: the file name of its first file, the RAW one if any.
    pub key: String,
    /// The files of the asset.
    pub files: Vec<AssetFile>,
    /// Whether the import history knows the asset.
    pub imported: bool,
    /// Whether the entry is selected.
    pub selected: bool,
    /// The capture time of the asset.
    pub captured: Option<LocalDateTime>,
}

impl OverviewEntry {
    /// The entry's name as the tile shows it: the stem and the extensions, e.g.
    /// `DSCF0001.RAF+JPG`.
    #[must_use]
    pub fn title(&self) -> String {
        let first = self
            .files
            .first()
            .map_or("", |file| file.file_name.as_str());
        let extensions: Vec<&str> = self
            .files
            .iter()
            .map(|file| split_name(&file.file_name).1)
            .collect();
        format!("{}.{}", split_name(first).0, extensions.join("+"))
    }
}

/// One job group as the overview shows it (IMPORT-025, "Groups").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupView {
    /// The day of the group's first asset, `YYYY-MM-DD`.
    pub day: String,
    /// The time range, `HH:MM–HH:MM`.
    pub range: String,
    /// The files of the group, imported or not.
    pub file_count: usize,
    /// The source the group belongs to.
    pub source: String,
    /// The job code as typed; empty for none.
    pub job_code: String,
    /// The entries the current filter lists.
    pub entries: Vec<OverviewEntry>,
    /// The entries of the group that are selected, listed or not.
    pub selected_entries: usize,
}

/// One import job the start asks for: a group with selected files (IMPORT-025.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobRequest {
    /// The job code of the group, if it has one.
    pub job_code: Option<JobCode>,
    /// The selected assets of the group, in capture order.
    pub assets: Vec<Vec<AssetFile>>,
}

/// Why the start asks for no job (IMPORT-025.5).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("the job code of the group of {day} {range}: {error}")]
pub struct StartError {
    /// The day of the group.
    pub day: String,
    /// The time range of the group.
    pub range: String,
    /// The rule of IMPORT-006 the job code breaks.
    pub error: JobCodeError,
}

/// The interaction state of the import overview: the files of one source, their groups,
/// the selection and the job codes. It decides nothing the CLI would not (ADR 0055).
#[derive(Debug, Clone)]
pub struct OverviewModel {
    source: String,
    assets: Vec<Vec<AssetFile>>,
    imported: BTreeSet<String>,
    selected: BTreeSet<String>,
    job_codes: BTreeMap<String, String>,
    gap: GapChoice,
    listed: ListedFiles,
    newest_first: bool,
}

impl OverviewModel {
    /// Lists `files` of `source`, paired into assets (IMPORT-025.7). `is_imported` says
    /// whether the import history knows a file name. Nothing is selected.
    #[must_use]
    pub fn new(
        source: &str,
        files: Vec<AssetFile>,
        is_imported: impl Fn(&str) -> bool,
        gap: GapChoice,
    ) -> Self {
        let assets = pair_assets(files);
        let imported = assets
            .iter()
            .filter(|asset| asset.iter().all(|file| is_imported(&file.file_name)))
            .map(|asset| key_of(asset))
            .collect();
        Self {
            source: source.to_owned(),
            assets,
            imported,
            selected: BTreeSet::new(),
            job_codes: BTreeMap::new(),
            gap,
            listed: ListedFiles::New,
            newest_first: false,
        }
    }

    /// The gap the groups are made with.
    #[must_use]
    pub fn gap(&self) -> GapChoice {
        self.gap
    }

    /// Regroups the files at `gap`; the selection stays (IMPORT-025.2).
    pub fn set_gap(&mut self, gap: GapChoice) {
        self.gap = gap;
    }

    /// Which files the overview lists.
    #[must_use]
    pub fn listed(&self) -> ListedFiles {
        self.listed
    }

    /// Lists only the new files, or all (IMPORT-025.6).
    pub fn set_listed(&mut self, listed: ListedFiles) {
        self.listed = listed;
    }

    /// Sorts the entries of each group newest first, or oldest first again.
    pub fn set_newest_first(&mut self, newest_first: bool) {
        self.newest_first = newest_first;
    }

    /// Selects the entry named `key`, or deselects it.
    pub fn toggle(&mut self, key: &str) {
        if !self.selected.remove(key) && self.assets.iter().any(|asset| key_of(asset) == key) {
            self.selected.insert(key.to_owned());
        }
    }

    /// Selects every listed entry.
    pub fn select_all(&mut self) {
        let listed: Vec<String> = self
            .groups()
            .into_iter()
            .flat_map(|group| group.entries)
            .map(|entry| entry.key)
            .collect();
        self.selected.extend(listed);
    }

    /// Deselects every entry.
    pub fn select_none(&mut self) {
        self.selected.clear();
    }

    /// Sets the job code of group `index` as typed; empty clears it. It is checked when
    /// the import starts.
    pub fn set_job_code(&mut self, index: usize, text: &str) {
        let Some(key) = self.group_keys().get(index).cloned() else {
            return;
        };
        if text.trim().is_empty() {
            self.job_codes.remove(&key);
        } else {
            self.job_codes.insert(key, text.to_owned());
        }
    }

    /// The groups in capture order, with the entries the filter lists.
    #[must_use]
    pub fn groups(&self) -> Vec<GroupView> {
        self.grouped()
            .into_iter()
            .map(|group| self.group_view(&group))
            .collect()
    }

    /// The jobs a start asks for: one per group with selected entries, in the order of
    /// the groups (IMPORT-025.3, .4).
    ///
    /// # Errors
    ///
    /// A [`StartError`] for the first group whose job code breaks IMPORT-006; then no
    /// job starts (IMPORT-025.5).
    pub fn job_requests(&self) -> Result<Vec<JobRequest>, StartError> {
        let mut requests = Vec::new();
        for group in self.grouped() {
            let selected: Vec<Vec<AssetFile>> = group
                .iter()
                .filter(|asset| self.selected.contains(&key_of(asset)))
                .cloned()
                .collect();
            if selected.is_empty() {
                continue;
            }
            let view = self.group_view(&group);
            let job_code = match self.job_codes.get(&key_of(&group[0])) {
                None => None,
                Some(text) => Some(JobCode::parse(text).map_err(|error| StartError {
                    day: view.day.clone(),
                    range: view.range.clone(),
                    error,
                })?),
            };
            requests.push(JobRequest {
                job_code,
                assets: selected,
            });
        }
        Ok(requests)
    }

    fn grouped(&self) -> Vec<Vec<Vec<AssetFile>>> {
        detect_jobs(&self.assets, self.gap.minutes())
            .into_iter()
            .filter(|group| !group.is_empty())
            .collect()
    }

    fn group_keys(&self) -> Vec<String> {
        self.grouped()
            .iter()
            .map(|group| key_of(&group[0]))
            .collect()
    }

    fn entry(&self, asset: &[AssetFile]) -> OverviewEntry {
        let key = key_of(asset);
        OverviewEntry {
            imported: self.imported.contains(&key),
            selected: self.selected.contains(&key),
            captured: capture_time(asset),
            files: asset.to_vec(),
            key,
        }
    }

    fn group_view(&self, group: &[Vec<AssetFile>]) -> GroupView {
        let entries: Vec<OverviewEntry> = group.iter().map(|asset| self.entry(asset)).collect();
        let times: Vec<LocalDateTime> = entries.iter().filter_map(|entry| entry.captured).collect();
        let (first, last) = (times.iter().min(), times.iter().max());
        let mut listed: Vec<OverviewEntry> = entries
            .iter()
            .filter(|entry| self.listed == ListedFiles::All || !entry.imported)
            .cloned()
            .collect();
        if self.newest_first {
            listed.reverse();
        }
        GroupView {
            day: first.map_or_else(String::new, |time| day_text(*time)),
            range: first.zip(last).map_or_else(String::new, |(a, b)| {
                format!("{}–{}", clock_text(*a), clock_text(*b))
            }),
            file_count: group.iter().map(Vec::len).sum(),
            source: self.source.clone(),
            job_code: self
                .job_codes
                .get(&key_of(&group[0]))
                .cloned()
                .unwrap_or_default(),
            selected_entries: entries.iter().filter(|entry| entry.selected).count(),
            entries: listed,
        }
    }
}

fn key_of(asset: &[AssetFile]) -> String {
    asset
        .first()
        .map_or_else(String::new, |file| file.file_name.clone())
}

fn capture_time(asset: &[AssetFile]) -> Option<LocalDateTime> {
    let times: Vec<FileTimes> = asset
        .iter()
        .map(|file| FileTimes {
            role: file.role,
            capture_time: file.capture_time,
            modification_time: file.modification_time,
        })
        .collect();
    asset_date(&times).map(|date| date.time)
}

fn day_text(time: LocalDateTime) -> String {
    format!("{:04}-{:02}-{:02}", time.year(), time.month(), time.day())
}

fn clock_text(time: LocalDateTime) -> String {
    format!("{:02}:{:02}", time.hour(), time.minute())
}
