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
    lines.extend(blocker_lines(&readiness.blockers));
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

/// The most blocker lines one block shows.
const BLOCKER_LINE_LIMIT: usize = 10;

/// The indented lines of the blockers: blockers in one folder with the same cause are
/// one line with their count, and a list longer than [`BLOCKER_LINE_LIMIT`] ends with
/// `… and <n> more` (CLI-029).
fn blocker_lines(blockers: &[FormatBlocker]) -> Vec<String> {
    let mut groups: Vec<(String, usize, &FormatBlocker)> = Vec::new();
    for blocker in blockers {
        let key = blocker_group_key(blocker);
        match groups.iter_mut().find(|(existing, ..)| *existing == key) {
            Some((_, count, _)) => *count += 1,
            None => groups.push((key, 1, blocker)),
        }
    }
    let mut lines: Vec<String> = groups
        .iter()
        .map(|(_, count, blocker)| match count {
            1 => format_blocker_line(blocker),
            count => grouped_blocker_line(blocker, *count),
        })
        .collect();
    if lines.len() > BLOCKER_LINE_LIMIT {
        let more = lines.len() - BLOCKER_LINE_LIMIT;
        lines.truncate(BLOCKER_LINE_LIMIT);
        lines.push(format!("  … and {more} more"));
    }
    lines
}

/// What blockers must share to be one line: the folder and the cause.
fn blocker_group_key(blocker: &FormatBlocker) -> String {
    match blocker {
        FormatBlocker::NotSaved {
            path,
            verified_at,
            required_at,
        } => format!("saved {:?} {verified_at} {required_at}", path.parent()),
        FormatBlocker::LeftOut { path, reason } => format!("left {:?} {reason}", path.parent()),
    }
}

/// `<n> files in <folder>: <cause>`, for blockers in one folder with one cause.
fn grouped_blocker_line(blocker: &FormatBlocker, count: usize) -> String {
    let folder = |path: &std::path::Path| match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => shown::path(parent),
        _ => ".".to_owned(),
    };
    match blocker {
        FormatBlocker::NotSaved {
            path,
            verified_at,
            required_at,
        } => format!(
            "  {count} files in {}: verified in {verified_at} of {}",
            folder(path),
            locations(*required_at)
        ),
        FormatBlocker::LeftOut { path, reason } => {
            format!("  {count} files in {}: left out: {reason}", folder(path))
        }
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
mod tests;
