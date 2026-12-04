// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! `framehive import-log` (CLI-009).

use clap::builder::PossibleValuesParser;
use clap::{Arg, ArgMatches, Command};

use super::{ImportLogArguments, LogFormat, RunSelection};

/// The values of `--format` of `framehive import-log` (CLI-009).
const LOG_FORMATS: [&str; 3] = ["text", "json", "csv"];

pub(super) fn import_log_command() -> Command {
    Command::new("import-log")
        .about("Print the import runs, or which file of one run went where, with its checksum")
        .arg(
            Arg::new("run")
                .value_name("run")
                .value_parser(run_selection)
                .help("Run number, or last; without it, the runs are listed"),
        )
        .arg(
            Arg::new("format")
                .long("format")
                .value_name("format")
                .value_parser(PossibleValuesParser::new(LOG_FORMATS))
                // `--format` applies only to the log of one run (CLI-009).
                .requires("run")
                .help("How to print the log of one run [default: text]"),
        )
}

/// Reads `<run>`: a run number or `last`.
fn run_selection(value: &str) -> Result<RunSelection, String> {
    if value == "last" {
        return Ok(RunSelection::Last);
    }
    value
        .parse::<u64>()
        .ok()
        .and_then(|number| i64::try_from(number).ok())
        .map(RunSelection::Number)
        .ok_or_else(|| "expected a run number or last".to_owned())
}

pub(super) fn import_log_arguments(matches: &ArgMatches) -> ImportLogArguments {
    ImportLogArguments {
        run: matches.get_one::<RunSelection>("run").copied(),
        format: match matches.get_one::<String>("format").map(String::as_str) {
            Some("json") => LogFormat::Json,
            Some("csv") => LogFormat::Csv,
            _ => LogFormat::Text,
        },
    }
}
