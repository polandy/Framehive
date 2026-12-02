// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The guided import (CLI-002, CLI-003, CLI-014): `framehive` without a subcommand waits for
//! a memory card or camera, shows what it will do, imports it on Enter and ejects or
//! releases it (ADR 0024).

mod card;
mod device;
mod dialog;
mod error_lines;
mod events;
mod format;
mod progress;
mod question;
mod report;
mod source;
mod state;
mod summary;
mod template;
#[cfg(test)]
mod tests;

use std::ffi::{OsStr, OsString};
use std::io::{self, IsTerminal};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use adapter_blake3::Blake3Hasher;
use adapter_clock::SystemClock;
use adapter_gphoto2::Gphoto2Cameras;
use adapter_mounts::MountsDeviceSource;
use adapter_sequence_counters::FileSequenceCounters;
use adapter_sqlite::SqliteImportHistory;
use adapter_timer::StdTimer;
use adapter_xmp::QuickXml;
use devices::DeviceSource;
use files::{Cameras, FileSystem};
use import::{
    DEFAULT_MINIMUM_VERIFIED_LOCATIONS, ImportMetadata, ImportPorts, ImportRun,
    ReservedTargetNames, SessionSequence,
};

use crate::configuration_file::process_configuration;
use crate::import_command::{import_file_system, import_free_space};
use crate::paths::{PathError, canonical_folder};
use crate::{NOT_STARTED, report_error};
use dialog::Dialog;
use events::StdinEvents;
pub(crate) use format::{size_text, space_text};
use state::state_file;
pub(crate) use state::{create_folders, state_folder};

/// How often the cards and cameras are polled while the dialog waits for a line
/// (CLI-002, CLI-014).
pub(crate) const POLL_INTERVAL: Duration = Duration::from_secs(1);

/// The ports the dialog works through.
#[derive(Clone, Copy)]
pub(crate) struct Ports<'a> {
    /// The ports of the imports, shared with the import jobs (IMPORT-015): the files of
    /// the cards, the library and the state file, the checksums, the time, the sequence
    /// counters, the session counter, the import history and the free space.
    pub(crate) import: &'a ImportPorts,
    /// The memory cards.
    pub(crate) devices: &'a dyn DeviceSource,
    /// The cameras and phones connected over PTP or MTP (CLI-014).
    pub(crate) cameras: &'a dyn Cameras,
    /// Resolves a destination to the canonical absolute path that identifies it in the
    /// import history (IMPORT-009).
    pub(crate) resolve_folder: fn(&Path) -> Result<PathBuf, PathError>,
}

impl<'a> Ports<'a> {
    /// An import run through these ports.
    pub(crate) fn import_run(&self) -> ImportRun<'a> {
        self.import.import_run()
    }

    /// The files of the cards, the library and the state file.
    pub(crate) fn file_system(&self) -> &'a dyn FileSystem {
        &*self.import.file_system
    }
}

/// The folders the dialog resolves answers and the state file against.
#[derive(Debug, Clone)]
pub(crate) struct Environment {
    /// The home folder: `~/` in answers and the default destination.
    pub(crate) home: PathBuf,
    /// The folder relative destinations are taken against.
    pub(crate) current_folder: PathBuf,
    /// The file the answers are remembered in (ADR 0025).
    pub(crate) state_file: PathBuf,
    /// The folder of the state files, which holds the sequence counters (ADR 0029) and
    /// the import history (ADR 0031).
    pub(crate) state_folder: PathBuf,
    /// The `metadata` of `config.yaml` (IMPORT-019).
    pub(crate) metadata: ImportMetadata,
    /// The locations every file must be verified in before the verdict is `OK`
    /// (`config.yaml`, IMPORT-008).
    pub(crate) minimum_verified_locations: usize,
    /// Whether the verdict is drawn in color.
    pub(crate) color: bool,
}

/// The environment variable that names the mount table to read (ADR 0050).
const MOUNTINFO_VARIABLE: &str = "FRAMEHIVE_MOUNTINFO";

/// The environment variable that names the folders whose mounts are cards (ADR 0050).
const MEDIA_FOLDERS_VARIABLE: &str = "FRAMEHIVE_MEDIA_FOLDERS";

/// The memory cards of this system, or on Linux those of the mount table and media
/// folders named in [`MOUNTINFO_VARIABLE`] and [`MEDIA_FOLDERS_VARIABLE`] (ADR 0050).
///
/// # Errors
///
/// Returns the message of a usage error when only one of the two is set.
fn memory_cards() -> Result<MountsDeviceSource, String> {
    if cfg!(target_os = "macos") {
        return Ok(MountsDeviceSource::new());
    }
    memory_cards_from(
        std::env::var_os(MOUNTINFO_VARIABLE),
        std::env::var_os(MEDIA_FOLDERS_VARIABLE),
    )
}

/// The memory cards of the mount table `mountinfo` and the media `folders`, or of this
/// system when neither is given.
///
/// # Errors
///
/// Returns the message of a usage error when only one of the two is given.
fn memory_cards_from(
    mountinfo: Option<OsString>,
    folders: Option<OsString>,
) -> Result<MountsDeviceSource, String> {
    match (mountinfo, folders) {
        (None, None) => Ok(MountsDeviceSource::new()),
        (Some(mountinfo), Some(folders)) => Ok(MountsDeviceSource::linux(
            mountinfo,
            std::env::split_paths(&folders).collect(),
        )),
        _ => Err(format!(
            "{MOUNTINFO_VARIABLE} and {MEDIA_FOLDERS_VARIABLE} are set together or not at all"
        )),
    }
}

/// Runs the guided import on the terminal and returns its exit code (CLI-002, CLI-003).
pub(crate) fn run_guided() -> ExitCode {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        report_error(
            "the guided import needs a terminal; use framehive import <source> <destination> in scripts",
        );
        return ExitCode::from(NOT_STARTED);
    }
    let environment = match environment() {
        Ok(environment) => environment,
        Err(message) => {
            report_error(&message);
            return ExitCode::from(NOT_STARTED);
        }
    };
    let devices = match memory_cards() {
        Ok(devices) => devices,
        Err(message) => {
            report_error(&message);
            return ExitCode::from(NOT_STARTED);
        }
    };
    let cameras = Gphoto2Cameras::new();
    let import = ImportPorts {
        file_system: import_file_system(),
        hasher: Arc::new(Blake3Hasher),
        clock: Arc::new(SystemClock::new()),
        counters: Arc::new(FileSequenceCounters::new(environment.state_folder.clone())),
        session: Arc::new(SessionSequence::new()),
        history: Arc::new(SqliteImportHistory::new(&environment.state_folder)),
        free_space: import_free_space(),
        reserved_names: Arc::new(ReservedTargetNames::new()),
        xml_syntax: Arc::new(QuickXml::new()),
        timer: Arc::new(StdTimer::new()),
    };
    let ports = Ports {
        import: &import,
        devices: &devices,
        cameras: &cameras,
        resolve_folder: canonical_folder,
    };
    let mut events = StdinEvents::start(POLL_INTERVAL);
    let mut output = io::stdout().lock();
    let mut warnings = io::stderr();
    Dialog::start(ports, environment, &mut events, &mut output, &mut warnings).run();
    ExitCode::SUCCESS
}

/// Finds the home folder, the current folder, the state file and `config.yaml` of this
/// process.
///
/// # Errors
///
/// Returns the message when the home folder or the current folder is unknown, or
/// `config.yaml` cannot be read.
fn environment() -> Result<Environment, String> {
    let mut environment = environment_from(
        std::env::home_dir(),
        std::env::current_dir(),
        std::env::var_os("XDG_STATE_HOME").as_deref(),
    )?;
    let configuration = process_configuration()?;
    environment.metadata = configuration.metadata.values();
    environment.minimum_verified_locations = configuration.minimum_verified_locations;
    environment.color = std::env::var_os("NO_COLOR").is_none();
    Ok(environment)
}

/// Builds the environment from what the process reported, so the errors are testable
/// without changing the real home or current folder (CLI-002.15).
///
/// # Errors
///
/// Returns the message when the home folder is missing or relative, or the current
/// folder cannot be read.
pub(crate) fn environment_from(
    home: Option<PathBuf>,
    current_folder: io::Result<PathBuf>,
    xdg_state_home: Option<&OsStr>,
) -> Result<Environment, String> {
    let home = home
        .filter(|home| home.is_absolute())
        .ok_or_else(|| "the home folder is unknown; set HOME".to_owned())?;
    let current_folder =
        current_folder.map_err(|error| format!("the current folder cannot be read: {error}"))?;
    let state_file = state_file(xdg_state_home, &home);
    let state_folder = state_folder(xdg_state_home, &home);
    Ok(Environment {
        home,
        current_folder,
        state_file,
        state_folder,
        metadata: ImportMetadata::default(),
        minimum_verified_locations: DEFAULT_MINIMUM_VERIFIED_LOCATIONS,
        color: false,
    })
}
