// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The import log as text to read (CLI-009).

use std::fmt::Write;
use std::path::Path;
use std::time::Duration;

use history::{LoggedRun, RecordedTime, RunLog};

use crate::shown::{self, on_one_line};

/// What a run without an end shows in place of its duration.
const NOT_FINISHED: &str = "not finished";

/// The width of the labels of the header of one run.
const LABEL_WIDTH: usize = 21;

/// One line per run, oldest first, or `No import runs recorded.`.
pub(super) fn run_list(runs: &[LoggedRun], home: Option<&Path>) -> String {
    if runs.is_empty() {
        return "No import runs recorded.\n".to_owned();
    }
    let mut list = String::from("run  started  duration  copies  source -> import destination\n");
    for run in runs {
        // Writing to a String does not fail.
        let _ = writeln!(
            list,
            "{}  {}  {}  {} copies  {} -> {}",
            run.id.number(),
            run.start.started_at,
            duration(run),
            run.copy_count,
            shown::path_in_home(&run.start.source, home),
            shown::path_in_home(&run.start.import_destination, home),
        );
    }
    list
}

/// The header of the run, then one block per destination with one line per copy.
pub(super) fn run_log(log: &RunLog, home: Option<&Path>) -> String {
    let run = &log.run;
    let mut text = format!("run {}\n", run.id.number());
    let header = [
        Some(("started", run.start.started_at.to_string())),
        Some(("duration", duration(run))),
        Some(("source", shown::path_in_home(&run.start.source, home))),
        Some((
            "import destination",
            shown::path_in_home(&run.start.import_destination, home),
        )),
        // Left out when the run has no video destination of its own (CLI-009).
        run.start
            .video_destination
            .as_deref()
            .map(|video_destination| {
                (
                    "video destination",
                    shown::path_in_home(video_destination, home),
                )
            }),
    ];
    for (label, value) in header.into_iter().flatten() {
        // Writing to a String does not fail.
        let _ = writeln!(text, "{label:<LABEL_WIDTH$}{value}");
    }
    if log.copies.is_empty() {
        text.push_str("\nNo copies recorded.\n");
    }
    let mut destination: Option<&Path> = None;
    for copy in &log.copies {
        if destination != Some(copy.destination.as_path()) {
            destination = Some(&copy.destination);
            let _ = write!(text, "\n{}\n", shown::path_in_home(&copy.destination, home));
        }
        let _ = writeln!(
            text,
            "  {} -> {}  {}",
            shown::path(&copy.source_path),
            on_one_line(&copy.target),
            copy.checksum
        );
    }
    text
}

/// How long the run took, or `not finished`.
fn duration(run: &LoggedRun) -> String {
    let Some(finished_at) = run.finished_at else {
        return NOT_FINISHED.to_owned();
    };
    let seconds = unix_seconds(finished_at) - unix_seconds(run.start.started_at);
    duration_text(Duration::from_secs(u64::try_from(seconds).unwrap_or(0)))
}

/// `42 s`, `2 min 5 s`, or `1 h 2 min` from one hour on.
fn duration_text(duration: Duration) -> String {
    let seconds = duration.as_secs();
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 {
        format!("{hours} h {minutes} min")
    } else if minutes > 0 {
        format!("{minutes} min {seconds} s")
    } else {
        format!("{seconds} s")
    }
}

/// Seconds since 1970-01-01T00:00:00Z of a recorded time.
fn unix_seconds(time: RecordedTime) -> i64 {
    let local = time.local;
    let (year, month, day) = (
        i64::from(local.year()),
        i64::from(local.month()),
        i64::from(local.day()),
    );
    // Days from the civil date (proleptic Gregorian), counting a year from March.
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year.rem_euclid(400);
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    let days = era * 146_097 + day_of_era - 719_468;
    let seconds_of_day =
        i64::from(local.hour()) * 3600 + i64::from(local.minute()) * 60 + i64::from(local.second());
    days * 86_400 + seconds_of_day - i64::from(time.offset.seconds())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import_log::fixtures::{log, run};

    #[test]
    fn a_run_lists_its_numbers_times_and_folders() {
        let text = run_list(&[run(None)], None);

        assert_eq!(
            text,
            "run  started  duration  copies  source -> import destination\n\
             3  2026-10-31T11:00:00+02:00  not finished  2 copies  /media/card -> /library\n"
        );
    }

    #[test]
    fn the_log_of_a_run_has_a_header_and_a_block_per_destination() {
        let text = run_log(&log(), None);

        assert_eq!(
            text,
            "run 3\n\
             started              2026-10-31T11:00:00+02:00\n\
             duration             0 s\n\
             source               /media/card\n\
             import destination   /library\n\
             \n\
             /library\n  \
             DCIM/a,\"b\".jpg -> 2026/a,\"b\".jpg  blake3:0101\n\
             \n\
             /backup\n  \
             DCIM/a,\"b\".jpg -> 2026/a,\"b\".jpg  blake3:0101\n"
        );
    }

    /// spec: CLI-029.8
    #[test]
    fn the_duration_is_the_time_between_start_and_end_and_home_is_a_tilde() {
        let mut finished = log();
        finished.run.finished_at = RecordedTime::at(
            domain::Timestamp::from_unix_seconds(1_793_437_200 + 125),
            domain::UtcOffset::from_seconds(7_200).unwrap(),
        );
        finished.run.start.source = "/home/ada/card".into();

        let text = run_log(&finished, Some(Path::new("/home/ada")));

        assert!(text.contains("duration             2 min 5 s\n"));
        assert!(text.contains("source               ~/card\n"));
    }

    #[test]
    fn a_run_without_copies_says_so() {
        let empty = RunLog {
            copies: Vec::new(),
            ..log()
        };

        assert!(run_log(&empty, None).ends_with("/library\n\nNo copies recorded.\n"));
    }
}
