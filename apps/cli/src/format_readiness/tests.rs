// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use import::LeftOutReason;

use super::*;

fn readiness(stopped: bool, blockers: Vec<FormatBlocker>) -> FormatReadiness {
    FormatReadiness {
        required_locations: 2,
        required_locations_differ: false,
        left_out_not_saved: 1,
        fewest_required_locations: 2,
        unchecked: Vec::new(),
        imported_before: 0,
        stopped,
        dry_run: false,
        blockers,
    }
}

/// spec: CLI-029.4
#[test]
fn identical_causes_in_one_folder_are_one_line_and_the_list_is_capped() {
    let blockers: Vec<_> = (0..12)
        .map(|number| FormatBlocker::NotSaved {
            path: PathBuf::from(format!("DCIM/a/{number}.jpg")),
            verified_at: 0,
            required_at: 2,
        })
        .chain((0..11).map(|number| FormatBlocker::LeftOut {
            path: PathBuf::from(format!("DCIM/dir{number}/x.jpg")),
            reason: LeftOutReason::UnsupportedType,
        }))
        .collect();

    let lines = blocker_lines(&blockers);

    assert_eq!(
        lines[0],
        "  12 files in DCIM/a: verified in 0 of 2 locations"
    );
    assert_eq!(lines.len(), 11);
    assert_eq!(lines[10], "  … and 2 more");
}

fn view(noun: &str) -> ReadinessView<'_> {
    ReadinessView {
        noun,
        minimum_locations: 2,
        color: false,
        note: None,
    }
}

fn lines(readiness: &FormatReadiness, noun: &str) -> Vec<String> {
    format_readiness_block(readiness, &view(noun)).lines
}

/// spec: CLI-007.3
#[test]
fn the_format_readiness_lists_each_blocker_and_counts_what_the_scan_left_out() {
    let blockers = vec![
        FormatBlocker::NotSaved {
            path: PathBuf::from("DCIM/100CANON/IMG_0002.CR2"),
            verified_at: 1,
            required_at: 2,
        },
        FormatBlocker::LeftOut {
            path: PathBuf::from("DCIM/101CANON"),
            reason: LeftOutReason::SidecarNeedsGrouping,
        },
    ];

    assert_eq!(
        lines(&readiness(false, blockers), "card"),
        [
            "",
            "STOP: Do not format the card: not every file is verified in 2 locations.",
            "  DCIM/100CANON/IMG_0002.CR2: verified in 1 of 2 locations",
            "  DCIM/101CANON: left out: sidecar, needs grouping",
            "Not saved: 1 left out by the scan.",
            "",
        ]
    );
}

#[test]
fn a_stopped_run_is_not_ready_to_be_formatted() {
    let blockers = vec![FormatBlocker::NotSaved {
        path: PathBuf::from("DSCF0001.RAF"),
        verified_at: 1,
        required_at: 2,
    }];

    assert_eq!(
        lines(&readiness(true, blockers), "source"),
        [
            "",
            "STOP: Do not format the source: the import was stopped.",
            "  DSCF0001.RAF: verified in 1 of 2 locations",
            "Not saved: 1 left out by the scan.",
            "",
        ]
    );
}

/// spec: CLI-007.16
#[test]
fn files_imported_before_are_counted_as_not_re_checked_in_the_library() {
    let mut ready = readiness(false, Vec::new());
    ready.left_out_not_saved = 0;
    ready.imported_before = 12;

    assert_eq!(
        lines(&ready, "source"),
        [
            "",
            "OK: The source can be formatted: every file is verified in 2 locations.",
            "12 imported before (not re-checked in the library).",
            "",
        ]
    );
}

/// spec: CLI-007.7
#[test]
fn a_dry_run_has_no_format_readiness() {
    let mut dry_run = readiness(false, Vec::new());
    dry_run.dry_run = true;

    assert!(lines(&dry_run, "source").is_empty());
}

/// spec: CLI-007.12
#[test]
fn a_ready_verdict_is_its_own_block_with_the_prefix_ok() {
    let block = format_readiness_block(&readiness(false, Vec::new()), &view("card"));

    assert_eq!(
        block.lines,
        [
            "",
            "OK: The card can be formatted: every file is verified in 2 locations.",
            "Not saved: 1 left out by the scan.",
            "",
        ]
    );
    assert!(block.can_be_formatted);
}

/// spec: CLI-007.13
#[test]
fn a_terminal_gets_a_bold_green_ok_and_a_bold_red_stop() {
    let colored = ReadinessView {
        color: true,
        ..view("card")
    };

    let ok = format_readiness_block(&readiness(false, Vec::new()), &colored);
    let stop = format_readiness_block(&readiness(true, Vec::new()), &colored);

    assert!(ok.lines[1].starts_with("\x1b[1;32mOK: "), "{:?}", ok.lines);
    assert!(
        stop.lines[1].starts_with("\x1b[1;31mSTOP: "),
        "{:?}",
        stop.lines
    );
    assert!(stop.lines[1].ends_with("\x1b[0m"));
}

/// spec: CLI-007.14
#[test]
fn one_location_is_no_backup() {
    let mut single = readiness(false, Vec::new());
    single.required_locations = 1;
    single.fewest_required_locations = 1;

    let block = format_readiness_block(&single, &view("card"));

    assert_eq!(
        block.lines[1],
        "STOP: Verified in 1 location only. There is no backup; formatting leaves a single copy."
    );
    assert!(!block.can_be_formatted);
}

/// spec: CLI-007.14
#[test]
fn fewer_locations_than_the_minimum_say_how_many() {
    let mut few = readiness(false, Vec::new());
    few.fewest_required_locations = 2;
    let three = ReadinessView {
        minimum_locations: 3,
        ..view("card")
    };

    assert_eq!(
        format_readiness_block(&few, &three).lines[1],
        "STOP: Verified in 2 locations only, fewer than the 3 required. \
         Formatting leaves too few copies."
    );
}

/// spec: CLI-007.15
#[test]
fn files_the_scan_left_out_are_named_instead_of_claiming_every_file() {
    let mut unchecked = readiness(false, Vec::new());
    unchecked.left_out_not_saved = 2;
    unchecked.unchecked = vec![LeftOut {
        path: PathBuf::from("LINK.RAF"),
        reason: LeftOutReason::SymbolicLink,
    }];

    assert_eq!(
        lines(&unchecked, "card"),
        [
            "",
            "STOP: Do not format the card: the scan left out files that may be photos or videos.",
            "  LINK.RAF: left out: symbolic link",
            "Not saved: 1 left out by the scan.",
            "",
        ]
    );
}

/// spec: IMPORT-013.3
#[test]
fn each_file_names_its_own_locations_when_the_files_differ() {
    let blockers = vec![
        FormatBlocker::NotSaved {
            path: PathBuf::from("DSCF0001.RAF"),
            verified_at: 1,
            required_at: 2,
        },
        FormatBlocker::NotSaved {
            path: PathBuf::from("clip.MOV"),
            verified_at: 2,
            required_at: 3,
        },
    ];
    let mut differing = readiness(false, blockers);
    differing.required_locations = 3;
    differing.required_locations_differ = true;
    differing.left_out_not_saved = 0;

    assert_eq!(
        lines(&differing, "source"),
        [
            "",
            "STOP: Do not format the source: not every file is verified in all its locations.",
            "  DSCF0001.RAF: verified in 1 of 2 locations",
            "  clip.MOV: verified in 2 of 3 locations",
            "",
        ]
    );
}
