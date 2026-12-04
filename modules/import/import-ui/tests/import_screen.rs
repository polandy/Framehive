// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The import screen on Slint's testing backend: properties are set and callbacks
//! invoked, never pixels compared (ADR 0055 §4). The behaviour itself is tested in the
//! `import` crate; these tests cover the binding (IMPORT-025).

#![allow(clippy::unwrap_used, reason = "test helpers may panic on bad fixtures")]

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use import::{
    AssetFile, DestinationProgress, GapChoice, JobProgress, JobRequest, OverviewModel,
    SourceRelease,
};
use import::{AssetFileRole, LocalDateTime};
use import_ui::{ImportScreen, ImportWindow};
use slint::{Model, SharedString};

fn file(name: &str, role: AssetFileRole, hour: u8, minute: u8) -> AssetFile {
    let time = LocalDateTime::new(2026, 12, 1, hour, minute, 0).unwrap();
    AssetFile {
        file_name: name.to_owned(),
        role,
        capture_time: Some(time.into()),
        modification_time: time,
        camera_model: None,
    }
}

fn four_files() -> Vec<AssetFile> {
    let jpeg = |name, hour, minute| file(name, AssetFileRole::Rendered, hour, minute);
    vec![
        jpeg("a.JPG", 9, 0),
        jpeg("b.JPG", 9, 10),
        jpeg("c.JPG", 9, 50),
        jpeg("d.JPG", 12, 0),
    ]
}

fn screen(files: Vec<AssetFile>, imported: &'static [&'static str]) -> ImportScreen {
    i_slint_backend_testing::init_no_event_loop();
    let model = OverviewModel::new(
        "X-T5",
        files,
        |name| imported.contains(&name),
        GapChoice::Minutes30,
    );
    ImportScreen::new(model).unwrap()
}

fn group_sizes(window: &ImportWindow) -> Vec<usize> {
    window
        .get_groups()
        .iter()
        .map(|group| group.entries.row_count())
        .collect()
}

fn started(screen: &ImportScreen) -> Rc<RefCell<Vec<Vec<JobRequest>>>> {
    let starts = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&starts);
    screen.on_start(move |requests| sink.borrow_mut().push(requests));
    starts
}

/// spec: IMPORT-025.1
#[test]
fn the_gap_regroups_the_files() {
    let screen = screen(four_files(), &[]);
    let window = screen.window();
    assert_eq!(group_sizes(window), [2, 1, 1]);
    let two_hours = GapChoice::ALL
        .iter()
        .position(|gap| *gap == GapChoice::Hours2)
        .unwrap();
    window.invoke_gap_chosen(i32::try_from(two_hours).unwrap());
    assert_eq!(group_sizes(window), [3, 1]);
    assert_eq!(window.get_gap_index(), i32::try_from(two_hours).unwrap());
}

/// spec: IMPORT-025.2
#[test]
fn regrouping_keeps_the_selection() {
    let screen = screen(four_files(), &[]);
    let window = screen.window();
    window.invoke_toggle_entry("b.JPG".into());
    window.invoke_toggle_entry("d.JPG".into());
    window.invoke_gap_chosen(5);
    assert_eq!(group_sizes(window), [4]);
    assert_eq!(window.get_selected_text(), "2 selected");
    let group = window.get_groups().row_data(0).unwrap();
    let selected: Vec<SharedString> = group
        .entries
        .iter()
        .filter(|e| e.selected)
        .map(|e| e.key)
        .collect();
    assert_eq!(selected, ["b.JPG", "d.JPG"]);
}

/// spec: IMPORT-025.3
#[test]
fn the_start_asks_for_one_job_per_group_with_selected_files() {
    let screen = screen(four_files(), &[]);
    let starts = started(&screen);
    screen.window().invoke_toggle_entry("a.JPG".into());
    screen.window().invoke_start();
    let starts = starts.borrow();
    assert_eq!(starts.len(), 1);
    assert_eq!(starts[0].len(), 1);
    assert_eq!(starts[0][0].assets.concat().len(), 1);
}

/// spec: IMPORT-025.4
#[test]
fn each_group_takes_its_own_job_code() {
    let screen = screen(four_files(), &[]);
    let starts = started(&screen);
    let window = screen.window();
    window.invoke_select_all();
    window.invoke_job_code_edited(0, "Dolomiten".into());
    window.invoke_start();
    let jobs = &starts.borrow()[0];
    assert_eq!(jobs.len(), 3);
    assert_eq!(
        jobs[0].job_code.as_ref().map(import::JobCode::as_str),
        Some("Dolomiten")
    );
    assert!(jobs[1].job_code.is_none());
}

/// spec: IMPORT-025.5
#[test]
fn an_invalid_job_code_shows_the_rule_and_starts_nothing() {
    let screen = screen(four_files(), &[]);
    let starts = started(&screen);
    let window = screen.window();
    window.invoke_select_all();
    window.invoke_job_code_edited(0, "a/b".into());
    window.invoke_start();
    assert!(starts.borrow().is_empty());
    assert!(
        window.get_error_text().contains("must not contain"),
        "{}",
        window.get_error_text()
    );
}

/// spec: IMPORT-025.6
#[test]
fn new_and_all_list_different_files() {
    let screen = screen(four_files(), &["b.JPG"]);
    let window = screen.window();
    assert_eq!(group_sizes(window), [1, 1, 1]);
    window.invoke_listed_chosen(false);
    assert_eq!(group_sizes(window), [2, 1, 1]);
    window.invoke_listed_chosen(true);
    assert_eq!(group_sizes(window), [1, 1, 1]);
}

/// spec: IMPORT-025.7
#[test]
fn a_pair_is_one_tile_and_selecting_it_selects_both_files() {
    let files = vec![
        file("DSCF0001.JPG", AssetFileRole::Rendered, 9, 0),
        file("DSCF0001.RAF", AssetFileRole::Raw, 9, 0),
    ];
    let screen = screen(files, &[]);
    let starts = started(&screen);
    let window = screen.window();
    assert_eq!(group_sizes(window), [1]);
    let key = window
        .get_groups()
        .row_data(0)
        .unwrap()
        .entries
        .row_data(0)
        .unwrap()
        .key;
    window.invoke_toggle_entry(key);
    window.invoke_start();
    assert_eq!(starts.borrow()[0][0].assets.concat().len(), 2);
}

fn progress(planned: usize, verified: usize) -> JobProgress {
    JobProgress {
        profile: "Vacation".to_owned(),
        job_code: Some("Dolomiten".to_owned()),
        planned,
        verified,
        throughput: "612 MB/s".to_owned(),
        remaining: "0:42".to_owned(),
        source: "Fujifilm X-T5".to_owned(),
        destination: DestinationProgress {
            name: "~/Pictures/Archive".to_owned(),
            verified,
        },
        backups: Vec::new(),
        queue: Vec::new(),
        log: Vec::new(),
        waiting: None,
        release: None,
    }
}

/// spec: IMPORT-025.8
#[test]
fn the_progress_shows_the_files_the_job_code_and_the_profile() {
    let screen = screen(four_files(), &[]);
    screen.show_progress(&progress(42, 10));
    let window = screen.window();
    assert!(window.get_show_progress());
    assert_eq!(window.get_files_text(), "10 / 42");
    assert!(window.get_profile_text().contains("Dolomiten"));
    assert!(window.get_profile_text().contains("Vacation"));
}

/// spec: IMPORT-025.9
#[test]
fn the_end_names_the_files_that_keep_the_source() {
    let screen = screen(four_files(), &[]);
    let mut ended = progress(2, 2);
    ended.release = Some(SourceRelease {
        safe_to_format: false,
        not_saved: vec![PathBuf::from("b.JPG")],
    });
    screen.show_progress(&ended);
    let window = screen.window();
    assert!(!window.get_release_safe());
    assert!(!window.get_release_text().contains("can be formatted"));
    assert!(window.get_release_text().contains("b.JPG"));
    ended.release = Some(SourceRelease {
        safe_to_format: true,
        not_saved: Vec::new(),
    });
    screen.show_progress(&ended);
    assert!(window.get_release_safe());
}
