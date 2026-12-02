// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The format readiness at the end of an import report (CLI-007): whether the source
//! can be formatted, and which files and folders keep it.

use crate::shown;
use import::{FormatBlocker, FormatReadiness, FormatVerdict, LeftOut};

const BOLD_GREEN: &str = "\x1b[1;32m";
const BOLD_RED: &str = "\x1b[1;31m";
const RESET: &str = "\x1b[0m";

/// How the format readiness is worded and drawn.
pub(crate) struct ReadinessView<'a> {
    /// What the source is called: `source` for `framehive import`, `card` for the
    /// guided import.
    pub(crate) noun: &'a str,
    /// The locations every file must be verified in before the verdict is `OK`.
    pub(crate) minimum_locations: usize,
    /// Whether the verdict line is bold and green or red.
    pub(crate) color: bool,
    /// A note that ends the block, such as the one of a camera run.
    pub(crate) note: Option<&'a str>,
}

/// The format readiness as one block of lines, and whether it says the source can be
/// formatted.
pub(crate) struct FormatBlock {
    /// The lines, with an empty one before and after; none for a dry run.
    pub(crate) lines: Vec<String>,
    /// Whether the verdict is `OK`.
    pub(crate) can_be_formatted: bool,
}

/// The block of the format readiness (CLI-007): the verdict, then what keeps the
/// source. A dry run has no lines, because it verifies nothing.
pub(crate) fn format_readiness_block(
    readiness: &FormatReadiness,
    view: &ReadinessView<'_>,
) -> FormatBlock {
    let verdict = readiness.verdict(view.minimum_locations);
    if verdict == FormatVerdict::DryRun {
        return FormatBlock {
            lines: Vec::new(),
            can_be_formatted: false,
        };
    }
    let ok = verdict == FormatVerdict::Ready;
    let mut lines = vec![String::new(), verdict_line(readiness, verdict, view)];
    lines.extend(readiness.blockers.iter().map(format_blocker_line));
    lines.extend(readiness.unchecked.iter().map(left_out_line));
    if readiness.imported_before > 0 {
        lines.push(format!(
            "{} imported before (not re-checked in the library).",
            readiness.imported_before
        ));
    }
    let not_saved = readiness.left_out_not_saved - readiness.unchecked.len();
    if not_saved > 0 {
        lines.push(format!("Not saved: {not_saved} left out by the scan."));
    }
    lines.extend(view.note.map(str::to_owned));
    lines.push(String::new());
    FormatBlock {
        lines,
        can_be_formatted: ok,
    }
}

/// The first line of the block, with its `OK` or `STOP` prefix. When the files require
/// different numbers of locations, as photos and videos can (IMPORT-013), no single
/// number is true for every file, so the line names none.
fn verdict_line(
    readiness: &FormatReadiness,
    verdict: FormatVerdict,
    view: &ReadinessView<'_>,
) -> String {
    let noun = view.noun;
    let locations = if readiness.required_locations_differ {
        "all its locations".to_owned()
    } else {
        locations(readiness.required_locations)
    };
    let (ok, text) = match verdict {
        FormatVerdict::Ready => (
            true,
            format!("The {noun} can be formatted: every file is verified in {locations}."),
        ),
        FormatVerdict::Stopped => (
            false,
            format!("Do not format the {noun}: the import was stopped."),
        ),
        FormatVerdict::NotVerified => (
            false,
            format!("Do not format the {noun}: not every file is verified in {locations}."),
        ),
        FormatVerdict::TooFewLocations { locations: 1 } => (
            false,
            "Verified in 1 location only. There is no backup; formatting leaves a single copy."
                .to_owned(),
        ),
        FormatVerdict::TooFewLocations { locations: few } => (
            false,
            format!(
                "Verified in {few} locations only, fewer than the {} required. \
                 Formatting leaves too few copies.",
                view.minimum_locations
            ),
        ),
        FormatVerdict::UncheckedFiles => (
            false,
            format!(
                "Do not format the {noun}: the scan left out files that may be photos or videos."
            ),
        ),
        FormatVerdict::DryRun => (false, String::new()),
    };
    let (prefix, color) = if ok {
        ("OK", BOLD_GREEN)
    } else {
        ("STOP", BOLD_RED)
    };
    if view.color {
        format!("{color}{prefix}: {text}{RESET}")
    } else {
        format!("{prefix}: {text}")
    }
}

/// The indented line of a file or folder that keeps the source from being formatted.
/// A file that is not saved names the locations it requires itself (IMPORT-013).
fn format_blocker_line(blocker: &FormatBlocker) -> String {
    match blocker {
        FormatBlocker::NotSaved {
            path,
            verified_at,
            required_at,
        } => format!(
            "  {}: verified in {verified_at} of {}",
            shown::path(path),
            locations(*required_at)
        ),
        FormatBlocker::LeftOut { path, reason } => {
            format!("  {}: left out: {reason}", shown::path(path))
        }
    }
}

fn left_out_line(left_out: &LeftOut) -> String {
    format!(
        "  {}: left out: {}",
        shown::path(&left_out.path),
        left_out.reason
    )
}

/// `<n> locations`, singular when `n` is 1.
fn locations(count: usize) -> String {
    if count == 1 {
        "1 location".to_owned()
    } else {
        format!("{count} locations")
    }
}

#[cfg(test)]
mod tests {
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
}
