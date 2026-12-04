// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The import screen's application service: groups, selection, jobs and progress
//! (IMPORT-025).

#![allow(clippy::unwrap_used, reason = "test helpers may panic on bad fixtures")]

use std::path::{Path, PathBuf};

use domain::testing::ManualClock;
use domain::{AssetFileRole, LocalDateTime, Timestamp, UtcOffset};
use files::testing::{FnvHasher, MemoryFileSystem};
use history::testing::MemoryImportHistory;
use import::{
    AssetFile, ConflictPolicy, FileOutcome, GapChoice, ImportMetadata, ImportRun, ImportSettings,
    ListedFiles, NoProgress, OverviewModel, PlanRow, SessionSequence, SourceScan, scan_source,
    start_group_jobs,
};
use naming::testing::MemorySequenceCounters;
use naming::{CompatibilityMode, NameTemplate};

const SOURCE: &str = "/media/card";
const DESTINATION: &str = "/library";
/// 2026-10-31 09:00:00 UTC.
const NOW: i64 = 1_793_437_200;

fn time(hour: u8, minute: u8) -> LocalDateTime {
    LocalDateTime::new(2026, 12, 1, hour, minute, 0).unwrap()
}

fn file(name: &str, role: AssetFileRole, hour: u8, minute: u8) -> AssetFile {
    AssetFile {
        file_name: name.to_owned(),
        role,
        capture_time: Some(time(hour, minute).into()),
        modification_time: time(20, 0),
        camera_model: None,
    }
}

fn jpeg(name: &str, hour: u8, minute: u8) -> AssetFile {
    file(name, AssetFileRole::Rendered, hour, minute)
}

/// Files at 09:00, 09:10, 09:50 and 12:00.
fn four_files() -> Vec<AssetFile> {
    vec![
        jpeg("a.JPG", 9, 0),
        jpeg("b.JPG", 9, 10),
        jpeg("c.JPG", 9, 50),
        jpeg("d.JPG", 12, 0),
    ]
}

fn model(files: Vec<AssetFile>, gap: GapChoice) -> OverviewModel {
    OverviewModel::new("X-T5", files, |_| false, gap)
}

fn group_names(model: &OverviewModel) -> Vec<Vec<String>> {
    model
        .groups()
        .iter()
        .map(|group| {
            group
                .entries
                .iter()
                .map(|entry| entry.key.clone())
                .collect()
        })
        .collect()
}

/// spec: IMPORT-025.1
#[test]
fn files_group_by_the_time_gap() {
    let mut model = model(four_files(), GapChoice::Minutes30);
    assert_eq!(
        group_names(&model),
        [vec!["a.JPG", "b.JPG"], vec!["c.JPG"], vec!["d.JPG"]]
    );
    model.set_gap(GapChoice::Hours2);
    assert_eq!(
        group_names(&model),
        [vec!["a.JPG", "b.JPG", "c.JPG"], vec!["d.JPG"]]
    );
    let first = &model.groups()[0];
    assert_eq!(
        (first.day.as_str(), first.range.as_str()),
        ("2026-12-01", "09:00–09:50")
    );
    assert_eq!(first.file_count, 3);
}

/// spec: IMPORT-025.2
#[test]
fn regrouping_keeps_the_selection() {
    let mut model = model(four_files(), GapChoice::Minutes30);
    model.toggle("b.JPG");
    model.toggle("d.JPG");
    model.set_gap(GapChoice::Hours24);
    let selected: Vec<String> = model
        .groups()
        .iter()
        .flat_map(|group| group.entries.iter())
        .filter(|entry| entry.selected)
        .map(|entry| entry.key.clone())
        .collect();
    assert_eq!(selected, ["b.JPG", "d.JPG"]);
    assert_eq!(group_names(&model).concat().len(), 4);
}

/// spec: IMPORT-025.3
#[test]
fn only_a_group_with_selected_files_is_a_job() {
    let mut model = model(four_files(), GapChoice::Minutes30);
    model.toggle("a.JPG");
    let requests = model.job_requests().unwrap();
    assert_eq!(requests.len(), 1);
    let names: Vec<&str> = requests[0]
        .assets
        .iter()
        .flatten()
        .map(|f| f.file_name.as_str())
        .collect();
    assert_eq!(names, ["a.JPG"]);
    model.select_none();
    assert!(model.job_requests().unwrap().is_empty());
}

/// spec: IMPORT-025.5
#[test]
fn an_invalid_job_code_starts_no_job() {
    let mut model = model(four_files(), GapChoice::Minutes30);
    model.select_all();
    model.set_job_code(0, "a/b");
    let error = model.job_requests().unwrap_err();
    assert!(error.to_string().contains('/'), "{error}");
}

/// spec: IMPORT-025.6
#[test]
fn new_lists_only_new_files() {
    let mut model = OverviewModel::new(
        "X-T5",
        four_files(),
        |name| name == "b.JPG",
        GapChoice::Hours24,
    );
    assert_eq!(model.listed(), ListedFiles::New);
    assert_eq!(group_names(&model).concat(), ["a.JPG", "c.JPG", "d.JPG"]);
    model.set_listed(ListedFiles::All);
    assert_eq!(group_names(&model).concat().len(), 4);
}

/// spec: IMPORT-025.7
#[test]
fn a_raw_and_jpeg_pair_is_one_entry() {
    let files = vec![
        jpeg("DSCF0001.JPG", 9, 0),
        file("DSCF0001.RAF", AssetFileRole::Raw, 9, 0),
    ];
    let mut model = model(files, GapChoice::Hours1);
    let entries = &model.groups()[0].entries;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].title(), "DSCF0001.RAF+JPG");
    model.toggle(&entries[0].key.clone());
    let requests = model.job_requests().unwrap();
    assert_eq!(requests[0].assets.concat().len(), 2);
}

fn source_of(names: &[&str]) -> MemoryFileSystem {
    let file_system = MemoryFileSystem::new();
    file_system.add_folder(Path::new(SOURCE));
    for (index, name) in names.iter().enumerate() {
        let modified = Timestamp::from_unix_seconds(NOW + i64::try_from(index).unwrap());
        file_system.add_file(&Path::new(SOURCE).join(name), name.as_bytes(), modified);
    }
    file_system
}

struct Ports {
    clock: ManualClock,
    counters: MemorySequenceCounters,
    session: SessionSequence,
    history: MemoryImportHistory,
    free_space: files::testing::MemoryFreeSpace,
    xml: metadata::testing::RecordedXml,
}

impl Ports {
    fn new() -> Self {
        Self {
            clock: ManualClock::new(
                Timestamp::from_unix_seconds(NOW),
                UtcOffset::from_seconds(0).unwrap(),
            ),
            counters: MemorySequenceCounters::new(),
            session: SessionSequence::new(),
            history: MemoryImportHistory::new(),
            free_space: files::testing::MemoryFreeSpace::unlimited(),
            xml: metadata::testing::RecordedXml::new(),
        }
    }

    fn run<'a>(&'a self, file_system: &'a MemoryFileSystem) -> ImportRun<'a> {
        ImportRun::new(
            file_system,
            &FnvHasher,
            &self.clock,
            &self.counters,
            &self.session,
            &self.history,
            &self.free_space,
        )
        .with_xml_syntax(&self.xml)
    }
}

fn settings<'a>(
    template: &'a NameTemplate,
    metadata: &'a ImportMetadata,
    dry_run: bool,
) -> ImportSettings<'a> {
    ImportSettings {
        source: Path::new(SOURCE),
        destination: Path::new(DESTINATION),
        backup_destinations: &[],
        video_destination: None,
        video_backup_destinations: &[],
        template,
        video_template: None,
        job_code: None,
        metadata,
        mode: CompatibilityMode::On,
        policy: ConflictPolicy::AddSuffix,
        dry_run,
    }
}

fn targets(plan: &import::PlannedRun) -> Vec<(String, String)> {
    PlanRow::of(plan)
        .into_iter()
        .map(|row| (row.source.display().to_string(), row.target.unwrap()))
        .collect()
}

/// spec: IMPORT-025.4
#[test]
fn each_group_has_its_own_job_code_and_the_names_follow_the_groups() {
    let file_system = source_of(&["a.JPG", "b.JPG", "c.JPG", "d.JPG"]);
    let ports = Ports::new();
    let template = NameTemplate::parse("{seq_stored:4}.{ext}").unwrap();
    let metadata = ImportMetadata::none();
    let scan = scan_source(&file_system, Path::new(SOURCE), Path::new(DESTINATION)).unwrap();

    let mut model = model(four_files(), GapChoice::Minutes30);
    model.select_all();
    model.set_job_code(0, "Dolomiten");
    let requests = model.job_requests().unwrap();
    assert_eq!(requests.len(), 3);
    assert_eq!(
        requests[0].job_code.as_ref().map(import::JobCode::as_str),
        Some("Dolomiten")
    );
    assert_eq!(requests[1].job_code, None);

    let started = start_group_jobs(
        &ports.run(&file_system),
        &settings(&template, metadata, false),
        &scan,
        &requests,
    )
    .unwrap();

    let all: Vec<(String, String)> = started.iter().flat_map(targets).collect();
    assert_eq!(
        all,
        [
            ("a.JPG".to_owned(), "0001.JPG".to_owned()),
            ("b.JPG".to_owned(), "0002.JPG".to_owned()),
            ("c.JPG".to_owned(), "0003.JPG".to_owned()),
            ("d.JPG".to_owned(), "0004.JPG".to_owned()),
        ]
    );
}

/// spec: IMPORT-025.3
#[test]
fn the_plan_of_a_job_holds_exactly_its_selected_files() {
    let file_system = source_of(&["a.JPG", "b.JPG", "c.JPG", "d.JPG"]);
    let ports = Ports::new();
    let template = NameTemplate::parse("{seq_stored:4}.{ext}").unwrap();
    let metadata = ImportMetadata::none();
    let scan = scan_source(&file_system, Path::new(SOURCE), Path::new(DESTINATION)).unwrap();
    let mut model = model(four_files(), GapChoice::Minutes30);
    model.toggle("b.JPG");
    let requests = model.job_requests().unwrap();

    let started = start_group_jobs(
        &ports.run(&file_system),
        &settings(&template, metadata, false),
        &scan,
        &requests,
    )
    .unwrap();

    assert_eq!(started.len(), 1);
    assert_eq!(
        targets(&started[0]),
        [("b.JPG".to_owned(), "0001.JPG".to_owned())]
    );
}

/// spec: IMPORT-025.10
#[test]
fn the_plan_rows_match_the_dry_run() {
    let file_system = source_of(&["a.JPG", "b.JPG"]);
    let ports = Ports::new();
    let template = NameTemplate::parse("{seq_stored:4}.{ext}").unwrap();
    let metadata = ImportMetadata::none();
    let settings = settings(&template, metadata, true);
    let scan: SourceScan =
        scan_source(&file_system, Path::new(SOURCE), Path::new(DESTINATION)).unwrap();
    let run = ports.run(&file_system);

    let rows = PlanRow::of(&run.plan(&settings, &scan).unwrap());
    let summary = run.run(&settings, &mut NoProgress).unwrap();

    let reported: Vec<(PathBuf, Option<String>)> = summary
        .files
        .iter()
        .map(|report| match &report.outcome {
            FileOutcome::WouldCopy { target } => (report.path.clone(), Some(target.clone())),
            other => panic!("unexpected {other:?}"),
        })
        .collect();
    let shown: Vec<(PathBuf, Option<String>)> = rows
        .into_iter()
        .map(|row| (row.source, row.target))
        .collect();
    assert_eq!(shown, reported);
}
