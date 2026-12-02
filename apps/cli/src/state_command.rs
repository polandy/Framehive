// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! `framehive state export` and `framehive state import` (CLI-026): copy the state files
//! to a plain folder and back.

use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{self, ExitCode};

use crate::arguments::{StateArguments, StateDirection};
use crate::import_command::process_state_folder;
use crate::system_reason::PlainReason;
use crate::{FILES_FAILED, NOT_STARTED, report_error};

/// The state files, the only files of the state folder that are copied (CLI-026).
const STATE_FILES: [&str; 3] = [
    "import-history.sqlite",
    "sequence-counters.txt",
    "guided-import.txt",
];

/// The first bytes of every SQLite database file.
const SQLITE_HEADER: &[u8] = b"SQLite format 3\0";

/// Why the command stops: the exit code and the message of CLI-026.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct StateError {
    code: u8,
    message: String,
}

impl StateError {
    fn refused(message: impl Into<String>) -> Self {
        Self {
            code: NOT_STARTED,
            message: message.into(),
        }
    }

    fn failed(path: &Path, error: &io::Error) -> Self {
        Self {
            code: FILES_FAILED,
            message: format!(
                "{} cannot be copied: {}",
                path.display(),
                PlainReason(error)
            ),
        }
    }
}

/// Runs `framehive state export` or `framehive state import` and returns the exit code.
pub(crate) fn run_state(arguments: &StateArguments) -> ExitCode {
    let result = process_state_folder()
        .map_err(StateError::refused)
        .and_then(|state| match arguments.direction {
            StateDirection::Export => export_state(&state, &arguments.folder),
            StateDirection::Import { replace } => {
                import_state(&state, &arguments.folder, replace, process::id())
            }
        });
    match result {
        Ok(line) => {
            // Nothing more can be reported when standard output is gone.
            let _ = writeln!(io::stdout().lock(), "{line}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            report_error(&error.message);
            ExitCode::from(error.code)
        }
    }
}

/// Copies the state files of `state` into `target`, which must hold no file, and returns
/// the line to print.
///
/// # Errors
///
/// Returns the error of CLI-026 for a target that holds files, an open history or a file
/// that cannot be copied.
pub(crate) fn export_state(state: &Path, target: &Path) -> Result<String, StateError> {
    if state.join("import-history.sqlite-wal").exists() {
        return Err(StateError::refused("the import history is in use"));
    }
    if fs::read_dir(target).is_ok_and(|mut entries| entries.next().is_some()) {
        return Err(StateError::refused(format!(
            "{} holds files already",
            target.display()
        )));
    }
    let present = existing_state_files(state);
    fs::create_dir_all(target).map_err(|error| StateError::failed(target, &error))?;
    for name in &present {
        copy_atomically(&state.join(name), &target.join(name), process::id())?;
    }
    Ok(match present.len() {
        0 => format!("nothing to export: {} holds no state file", state.display()),
        count => format!("exported {count} files to {}", target.display()),
    })
}

/// Copies the state files of `source` into `state`, and returns the line to print.
///
/// # Errors
///
/// Returns the error of CLI-026 for a folder that is not an export, state that exists
/// without `replace`, or a file that cannot be copied.
pub(crate) fn import_state(
    state: &Path,
    source: &Path,
    replace: bool,
    process_id: u32,
) -> Result<String, StateError> {
    let present = existing_state_files(source);
    if present.is_empty() {
        return Err(StateError::refused(format!(
            "{} holds no state file",
            source.display()
        )));
    }
    if present.contains(&"import-history.sqlite")
        && !is_sqlite(&source.join("import-history.sqlite"))
    {
        return Err(StateError::refused(format!(
            "{} is not a SQLite database",
            source.join("import-history.sqlite").display()
        )));
    }
    if !replace && !existing_state_files(state).is_empty() {
        return Err(StateError::refused(
            "the state folder holds state already; give --replace to overwrite it",
        ));
    }
    fs::create_dir_all(state).map_err(|error| StateError::failed(state, &error))?;
    for name in &present {
        copy_atomically(&source.join(name), &state.join(name), process_id)?;
    }
    // A replaced history must not meet the side files of the one it replaces.
    for side in ["import-history.sqlite-wal", "import-history.sqlite-shm"] {
        let _ = fs::remove_file(state.join(side));
    }
    Ok(format!(
        "imported {} files from {}",
        present.len(),
        source.display()
    ))
}

fn existing_state_files(folder: &Path) -> Vec<&'static str> {
    STATE_FILES
        .into_iter()
        .filter(|name| folder.join(name).is_file())
        .collect()
}

fn is_sqlite(path: &Path) -> bool {
    let mut header = [0_u8; 16];
    fs::File::open(path)
        .and_then(|mut file| file.read_exact(&mut header))
        .is_ok()
        && header == SQLITE_HEADER
}

/// Writes `to` as `<to>.<process_id>.part` and renames it, so a failure leaves no half file.
fn copy_atomically(from: &Path, to: &Path, process_id: u32) -> Result<(), StateError> {
    let mut part = to.as_os_str().to_owned();
    part.push(format!(".{process_id}.part"));
    let part = PathBuf::from(part);
    let copied = fs::copy(from, &part)
        .and_then(|_| fs::File::open(&part).and_then(|file| file.sync_all()))
        .and_then(|()| fs::rename(&part, to));
    copied.map_err(|error| {
        // The `.part` file is ours; nothing more can be done when it stays.
        let _ = fs::remove_file(&part);
        StateError::failed(to, &error)
    })
}
