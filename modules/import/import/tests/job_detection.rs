// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Job detection: the assets of one source split into job groups at long pauses
//! (IMPORT-024).

#![allow(clippy::unwrap_used, reason = "test helpers may panic on bad fixtures")]

use domain::{AssetFileRole, LocalDateTime};
use import::{AssetFile, detect_jobs};

fn time(hour: u8, minute: u8) -> LocalDateTime {
    LocalDateTime::new(2026, 12, 1, hour, minute, 0).unwrap()
}

fn file(name: &str, role: AssetFileRole, capture: Option<LocalDateTime>) -> AssetFile {
    AssetFile {
        file_name: name.to_owned(),
        role,
        capture_time: capture.map(Into::into),
        modification_time: LocalDateTime::new(2026, 12, 1, 20, 0, 0).unwrap(),
        camera_model: None,
    }
}

/// One single-file asset named `name`, captured at `hour:minute`.
fn asset(name: &str, hour: u8, minute: u8) -> Vec<AssetFile> {
    vec![file(
        name,
        AssetFileRole::Rendered,
        Some(time(hour, minute)),
    )]
}

/// The first file name of each asset, group by group.
fn names(groups: &[Vec<Vec<AssetFile>>]) -> Vec<Vec<&str>> {
    groups
        .iter()
        .map(|group| {
            group
                .iter()
                .map(|asset| asset[0].file_name.as_str())
                .collect()
        })
        .collect()
}

/// spec: IMPORT-024.1
#[test]
fn a_gap_longer_than_the_job_gap_starts_a_group() {
    let assets = [
        asset("a.jpg", 9, 0),
        asset("b.jpg", 9, 30),
        asset("c.jpg", 10, 0),
        asset("d.jpg", 15, 0),
    ];
    let groups = detect_jobs(&assets, 240);
    assert_eq!(
        names(&groups),
        [vec!["a.jpg", "b.jpg", "c.jpg"], vec!["d.jpg"]]
    );
}

/// spec: IMPORT-024.2
#[test]
fn a_gap_equal_to_the_job_gap_does_not() {
    let assets = [asset("a.jpg", 9, 0), asset("b.jpg", 13, 0)];
    assert_eq!(names(&detect_jobs(&assets, 240)), [vec!["a.jpg", "b.jpg"]]);
    let later = [asset("a.jpg", 9, 0), asset("b.jpg", 13, 1)];
    assert_eq!(names(&detect_jobs(&later, 240)).len(), 2);
}

/// spec: IMPORT-024.3
#[test]
fn a_raw_and_its_jpeg_stay_together() {
    let pair = vec![
        file("DSCF0001.JPG", AssetFileRole::Rendered, Some(time(9, 0))),
        file("DSCF0001.RAF", AssetFileRole::Raw, Some(time(9, 0))),
    ];
    let assets = [pair.clone(), asset("DSCF0002.JPG", 18, 0)];
    let groups = detect_jobs(&assets, 240);
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[0], vec![pair]);
}

/// spec: IMPORT-024.3
#[test]
fn an_asset_is_dated_as_a_whole_even_when_its_files_differ() {
    // The JPEG says 16:00, the RAW file 09:00: the RAW file dates the asset.
    let pair = vec![
        file("a.JPG", AssetFileRole::Rendered, Some(time(16, 0))),
        file("a.RAF", AssetFileRole::Raw, Some(time(9, 0))),
    ];
    let assets = [asset("b.jpg", 10, 0), pair];
    assert_eq!(names(&detect_jobs(&assets, 240)), [vec!["a.JPG", "b.jpg"]]);
}

/// spec: IMPORT-024.4
#[test]
fn capture_time_orders_the_assets_not_the_scan() {
    let assets = [
        asset("c.jpg", 15, 0),
        asset("a.jpg", 9, 0),
        asset("b.jpg", 9, 30),
    ];
    assert_eq!(
        names(&detect_jobs(&assets, 240)),
        [vec!["a.jpg", "b.jpg"], vec!["c.jpg"]]
    );
}

/// spec: IMPORT-024.5
#[test]
fn modification_time_stands_in_for_a_missing_capture_time() {
    let undated = vec![file("u.jpg", AssetFileRole::Rendered, None)];
    let assets = [undated, asset("a.jpg", 9, 0), asset("b.jpg", 9, 10)];
    assert_eq!(
        names(&detect_jobs(&assets, 240)),
        [vec!["a.jpg", "b.jpg"], vec!["u.jpg"]]
    );
}

/// spec: IMPORT-024.6
#[test]
fn a_job_gap_of_zero_turns_detection_off() {
    let later_day = vec![file(
        "z.jpg",
        AssetFileRole::Rendered,
        Some(LocalDateTime::new(2026, 12, 9, 9, 0, 0).unwrap()),
    )];
    let assets = [later_day, asset("a.jpg", 9, 0)];
    assert_eq!(names(&detect_jobs(&assets, 0)), [vec!["a.jpg", "z.jpg"]]);
}

/// spec: IMPORT-024.7
#[test]
fn without_assets_there_is_no_group() {
    assert!(detect_jobs(&[], 240).is_empty());
    assert!(detect_jobs(&[], 0).is_empty());
}

/// spec: IMPORT-024.1
#[test]
fn a_single_asset_is_one_group() {
    let assets = [asset("a.jpg", 9, 0)];
    assert_eq!(names(&detect_jobs(&assets, 240)), [vec!["a.jpg"]]);
}

/// spec: IMPORT-024.8
#[test]
fn equal_times_keep_the_scan_order_on_every_run() {
    let assets = [
        asset("b.jpg", 9, 0),
        asset("a.jpg", 9, 0),
        asset("c.jpg", 9, 0),
    ];
    let first = detect_jobs(&assets, 240);
    assert_eq!(first, detect_jobs(&assets, 240));
    assert_eq!(names(&first), [vec!["b.jpg", "a.jpg", "c.jpg"]]);
}

/// spec: IMPORT-024.1
#[test]
fn every_asset_is_in_exactly_one_group() {
    let assets = [asset("a.jpg", 9, 0), Vec::new(), asset("b.jpg", 20, 0)];
    let groups = detect_jobs(&assets, 60);
    let total: usize = groups.iter().map(Vec::len).sum();
    assert_eq!(total, assets.len());
}

/// spec: IMPORT-024.1
#[test]
fn the_indices_name_the_assets_of_each_group() {
    let assets = [
        asset("late", 20, 0),
        asset("early", 9, 0),
        asset("soon", 9, 30),
    ];

    assert_eq!(
        import::detect_job_indices(&assets, 240),
        [vec![1, 2], vec![0]]
    );
}
