// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! `framehive`, the command line of Framehive (CLI-001, CLI-002, CLI-003, CLI-009, CLI-010, CLI-013, CLI-018, CLI-021, CLI-026). See `README.md`.

#![forbid(unsafe_code)]

mod arguments;
mod backup_lines;
mod cameras;
mod config_init;
mod configuration_file;
mod diagnostics;
#[cfg(feature = "fault-injection")]
mod fault_injection;
mod format_readiness;
mod guided;
mod import_command;
mod import_log;
mod library_command;
mod paths;
mod profiles;
mod report;
mod shown;
mod state_command;
mod system_reason;
#[cfg(test)]
mod testing;

use std::io::{self, Write};
use std::process::ExitCode;

use arguments::Invocation;

/// The exit code when the import ran and a file failed or a folder could not be read
/// (CLI-001).
const FILES_FAILED: u8 = 1;
/// The exit code when the import did not start (CLI-001).
const NOT_STARTED: u8 = 2;

/// Why an import job ended without an end report (IMPORT-015): only a fault in the
/// import itself can cause it, as the job queue reports a panicking job.
const JOB_ENDED_UNEXPECTEDLY: &str = "the import stopped unexpectedly";

fn main() -> ExitCode {
    #[cfg(feature = "fault-injection")]
    if let Err(message) = fault_injection::read_fault_from_environment() {
        report_error(&message);
        return ExitCode::from(NOT_STARTED);
    }
    match arguments::parse(std::env::args_os()) {
        Ok(command_line) => {
            diagnostics::start(command_line.verbose);
            run(&command_line.invocation)
        }
        Err(error) => exit_for_argument_error(&error),
    }
}

fn run(invocation: &Invocation) -> ExitCode {
    match invocation {
        Invocation::Guided => guided::run_guided(),
        Invocation::Import(arguments) => import_command::run_import(arguments),
        Invocation::ImportLog(arguments) => import_log::run_import_log(*arguments),
        Invocation::ConfigInit => config_init::run_config_init(),
        Invocation::Cameras => cameras::run_cameras(),
        Invocation::KeepRaw(arguments) => library_command::run_keep_raw(arguments),
        Invocation::RemoveRaws(arguments) => library_command::run_remove_raws(arguments),
        Invocation::State(arguments) => state_command::run_state(arguments),
    }
}

/// Prints help and version to standard output and argument errors, with a pointer to
/// `--help`, to standard error, and exits with 0 or 2 as clap decides.
fn exit_for_argument_error(error: &clap::Error) -> ExitCode {
    // Nothing more can be reported when the terminal is gone.
    let _ = error.print();
    u8::try_from(error.exit_code()).map_or(ExitCode::from(NOT_STARTED), ExitCode::from)
}

/// An error that stops a command: its message, and the hint that may follow it
/// (CLI-001).
#[derive(Debug, PartialEq, Eq)]
struct CommandError {
    /// The message, without `error: `.
    message: String,
    /// The hint, without `hint: `.
    hint: Option<&'static str>,
}

impl From<String> for CommandError {
    fn from(message: String) -> Self {
        CommandError {
            message,
            hint: None,
        }
    }
}

/// Reports `error` and its hint to standard error (CLI-001).
fn report_command_error(error: &CommandError) {
    report_error(&error.message);
    if let Some(hint) = error.hint {
        report_hint(hint);
    }
}

/// Writes a warning that does not stop the command to standard error (CLI-001).
fn report_warning(message: &str) {
    write_warning(&mut io::stderr().lock(), message);
}

/// Writes a warning that does not stop the command to `errors`, which stands for
/// standard error.
fn write_warning(errors: &mut dyn Write, message: &str) {
    // Nothing more can be reported when standard error is gone.
    let _ = writeln!(errors, "warning: {message}");
}

/// Writes an error that stops the command to standard error (CLI-001).
fn report_error(message: &str) {
    write_error(&mut io::stderr().lock(), message);
}

/// Writes a hint that shows what to write instead to standard error, after the error it
/// belongs to (CLI-001).
fn report_hint(message: &str) {
    write_hint(&mut io::stderr().lock(), message);
}

/// Writes a hint to `errors`, which stands for standard error.
fn write_hint(errors: &mut dyn Write, message: &str) {
    // Nothing more can be reported when standard error is gone.
    let _ = writeln!(errors, "hint: {message}");
}

/// Writes an error to `errors`, which stands for standard error.
fn write_error(errors: &mut dyn Write, message: &str) {
    // Nothing more can be reported when standard error is gone.
    let _ = writeln!(errors, "error: {message}");
}
