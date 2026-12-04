// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The import of `framehive import` once its settings are chosen (CLI-001, CLI-005,
//! CLI-011). It takes the state folder, the free space and the output from its caller,
//! so that tests can give their own.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;

use adapter_fs::StdFileSystem;
use files::{Cameras, FileSystem, FreeSpace, PlainReason};
use import::{
    Configuration, DryRunMemory, ImportPorts, ImportProfile, ImportSettings, ImportSummary,
    JobCode, OwnSource, ProgressSink, RunError,
};
use import_wiring::import_ports;
use jobs::JobQueue;
use naming::CompatibilityMode;

use super::enqueue::{Started, enqueue_unit, report_printer, scan_folders};
use super::folders::{Folders, resolve_sources};
use super::free_space::shortage_message;
use super::locations::Locations;
use super::sources::{Enqueued, Streams};
use super::units::{group_job_code, heading, job_units};
use super::{ChosenSettings, choose_settings};
use crate::arguments::ImportArguments;
use crate::cameras::{OpenedCamera, camera_choice, open_camera};
use crate::{CommandError, JOB_ENDED_UNEXPECTEDLY};

/// What the import takes from the process: the tests give their own.
pub(super) struct Surroundings<'a> {
    /// `config.yaml`, whose `metadata` the profile overrides key by key (IMPORT-019).
    pub(super) configuration: &'a Configuration,
    /// The state folder of CLI-004, with the sequence counters and the import history.
    pub(super) state_folder: &'a Path,
    /// The free space of the destinations (IMPORT-012).
    pub(super) free_space: Arc<dyn FreeSpace + Send + Sync>,
    /// The connected cameras, for a `camera:` source (CLI-013).
    pub(super) cameras: &'a dyn Cameras,
    /// Standard output, for the report.
    pub(super) output: &'a mut (dyn Write + Send),
    /// Standard error, for the warnings and the errors of a run that started.
    pub(super) errors: &'a mut (dyn Write + Send),
    /// Whether the verdict of the format readiness is drawn in color.
    pub(super) color: bool,
    /// Whether one progress line replaces the lines of the files that went well (CLI-029).
    pub(super) live_progress: bool,
}

/// The import did not start: the messages for standard error, one per line, without
/// `error: `, and a hint that shows what to write instead, without `hint: `.
#[derive(Debug)]
pub(super) struct NotStarted {
    pub(super) messages: Vec<String>,
    pub(super) hint: Option<String>,
    /// The job ended without an end report: files may be half copied (CLI-015.11).
    pub(super) ended_unexpectedly: bool,
}

impl NotStarted {
    /// The job of a source ended without an end report.
    pub(super) fn ended_unexpectedly() -> Self {
        NotStarted {
            ended_unexpectedly: true,
            ..NotStarted::from(JOB_ENDED_UNEXPECTEDLY.to_owned())
        }
    }

    /// One message and the hint that follows it.
    pub(super) fn with_hint(message: String, hint: String) -> Self {
        NotStarted {
            messages: vec![message],
            hint: Some(hint),
            ended_unexpectedly: false,
        }
    }
}

impl From<CommandError> for NotStarted {
    fn from(error: CommandError) -> Self {
        NotStarted {
            messages: vec![error.message],
            hint: error.hint.map(str::to_owned),
            ended_unexpectedly: false,
        }
    }
}

impl From<String> for NotStarted {
    fn from(message: String) -> Self {
        NotStarted {
            messages: vec![message],
            hint: None,
            ended_unexpectedly: false,
        }
    }
}

/// For a `camera:` source, the opened camera. It is opened only once the folders of
/// every source are known to be fine.
///
/// # Errors
///
/// Returns the message when the camera cannot be opened.
fn open_source_camera(
    source: &Path,
    cameras: &dyn Cameras,
) -> Result<Option<OpenedCamera>, NotStarted> {
    let camera = camera_choice(source)
        .map(|choice| open_camera(cameras, &choice))
        .transpose()?;
    Ok(camera)
}

/// The settings of the run from the checked `folders`, the `chosen` settings and the
/// paths of the backup and video backup destinations.
pub(super) fn import_settings<'a>(
    folders: &'a Folders,
    chosen: &'a ChosenSettings,
    (backup_paths, video_backup_paths): (&'a [PathBuf], &'a [PathBuf]),
    (job_code, dry_run): (Option<&'a JobCode>, bool),
) -> ImportSettings<'a> {
    ImportSettings {
        source: &folders.source,
        destination: &folders.destination.path,
        backup_destinations: backup_paths,
        video_destination: folders.video_destination_path(),
        video_backup_destinations: video_backup_paths,
        template: &chosen.template,
        video_template: chosen.video_template.as_ref(),
        job_code,
        metadata: &chosen.metadata,
        mode: CompatibilityMode::On,
        policy: chosen.policy,
        dry_run,
    }
}

/// The arguments, one source as given, the settings chosen for every source, and the
/// checked folders of that source.
type Given<'a> = (
    &'a ImportArguments,
    &'a Path,
    &'a ChosenSettings,
    &'a Folders,
);

/// What became of each source, in the order given (CLI-015).
pub(super) type SourceResults = Vec<Result<ImportSummary, NotStarted>>;

/// Chooses the settings and checks every source (CLI-016), then plans and enqueues the
/// job of each source in the order given, and prints each job's report, and the errors
/// of a source that cannot start, as they come (CLI-001, CLI-015).
///
/// # Errors
///
/// Returns the messages of the errors that kept every source from starting; they are
/// not printed yet.
pub(super) fn import_with(
    arguments: &ImportArguments,
    locations: &Locations,
    profile: Option<ImportProfile>,
    surroundings: Surroundings<'_>,
) -> Result<SourceResults, NotStarted> {
    let base = &surroundings.configuration.metadata;
    let mut chosen = choose_settings(arguments, locations, profile, base)?;
    chosen.minimum_verified_locations = surroundings.configuration.minimum_verified_locations;
    chosen.color = surroundings.color;
    let sources = &locations.sources;
    let checked = resolve_sources(sources, &chosen)?;
    let mut ports = import_ports(
        import_file_system(),
        surroundings.state_folder,
        surroundings.free_space,
    );
    // A dry run counts numbers and target names across the sources in memory (IMPORT-016).
    let dry_run_memory = arguments.dry_run.then(|| {
        let memory = Arc::new(DryRunMemory::new(Arc::clone(&ports.counters)));
        ports.counters = Arc::clone(&memory) as _;
        memory
    });
    let live = surroundings.live_progress.then(|| Arc::clone(&ports.clock));
    let streams = Streams::new(surroundings.output, surroundings.errors, live);
    let streams = &streams;
    let several = sources.len() > 1;
    let (mut queue, _updates) = JobQueue::start();
    // Each opened camera is released once every job ended (CLI-013).
    let mut opened = Vec::new();
    let results = thread::scope(|scope| {
        let following: Vec<_> = sources
            .iter()
            .zip(&checked)
            .map(|(source, folders)| {
                let given = (arguments, source.as_path(), &chosen, folders);
                let named = several.then_some(source.as_path());
                // A source that cannot start is reported at once; the others go on.
                let (enqueued, camera) = streams.reported(
                    enqueue_source(
                        given,
                        (&ports, dry_run_memory.as_ref()),
                        (surroundings.cameras, several),
                        &mut queue,
                        streams,
                    ),
                    named,
                )?;
                opened.extend(camera);
                let enqueued: Vec<_> = enqueued
                    .into_iter()
                    .map(|enqueued| streams.reported(enqueued, named))
                    .collect();
                // The jobs of one source run in order, so one thread follows them in order.
                Ok(scope.spawn(move || Ok(follow_all(enqueued, named, streams))))
            })
            .collect();
        following
            .into_iter()
            .zip(sources)
            .flat_map(|(following, source)| {
                let ended = following
                    .and_then(|thread| streams.joined(thread, several.then_some(source.as_path())));
                ended.unwrap_or_else(|not_started| vec![Err(not_started)])
            })
            .collect()
    });
    Ok(results)
}

/// Follows the enqueued jobs one after the other and returns what became of each.
fn follow_all(
    enqueued: Vec<Result<Enqueued<'_>, NotStarted>>,
    named: Option<&Path>,
    streams: &Streams<'_>,
) -> SourceResults {
    enqueued
        .into_iter()
        .map(|enqueued| enqueued.and_then(|job| streams.reported(job.follow(streams), named)))
        .collect()
}

/// Opens the camera of one source, checks its free space, prepares its destinations,
/// plans its import and enqueues its job, in a dry run with the dry-run memory. A source
/// with job groups to show or split has one job per group, planned and enqueued in
/// order, so that each continues the numbers and names of the one before (CLI-031).
///
/// # Errors
///
/// Returns the messages of the errors that kept the source from starting. A group that
/// cannot start is an error of its own entry.
fn enqueue_source<'f>(
    (arguments, source, chosen, folders): Given<'f>,
    (ports, dry_run_memory): (&ImportPorts, Option<&Arc<DryRunMemory>>),
    (cameras, several): (&dyn Cameras, bool),
    queue: &mut JobQueue,
    streams: &Streams<'_>,
) -> Result<Enqueuing<'f>, NotStarted> {
    let camera = open_source_camera(source, cameras)?;
    let own = camera
        .as_ref()
        .map(|camera| Box::new(camera.file_system.clone()) as OwnSource);
    let guard = ports
        .guard_source(own, chosen.source_stall_limit)
        .map_err(|error| error.to_string())?;
    let mut run = ports.import_run().reading_source_through(&guard);
    if let Some(camera) = &camera {
        run = run.with_source(&guard).with_source_name(&camera.name);
    }
    let scan = scan_folders(&guard, camera.as_ref(), folders)?;
    let mut printer = report_printer(arguments, chosen, folders, camera.as_ref(), streams);
    printer.scan_finished(&scan);
    streams.print(&printer.take_written());
    let units = job_units((arguments, chosen, folders), &run, scan)?;
    let enqueued = units
        .into_iter()
        .map(|unit| {
            let number = unit.group.as_ref().map_or(1, |(number, ..)| *number);
            let heading = heading(source, several, chosen, &unit);
            let printer = report_printer(arguments, chosen, folders, camera.as_ref(), streams);
            let job_code = group_job_code(chosen, number);
            let given = (arguments, chosen, folders);
            let started = Started {
                run: &run,
                camera: camera.as_ref(),
                job_code,
                heading,
            };
            enqueue_unit(
                given,
                started,
                &unit,
                printer,
                (ports, dry_run_memory),
                queue,
                streams,
            )
        })
        .collect();
    Ok((enqueued, camera))
}

/// The jobs of one source, each enqueued or not started, and the camera it opened.
type Enqueuing<'f> = (Vec<Result<Enqueued<'f>, NotStarted>>, Option<OpenedCamera>);

/// The file system of the import and the guided import; a build with the feature
/// `fault-injection` wraps it in the fault-injection point (ADR 0048).
pub(crate) fn import_file_system() -> Arc<dyn FileSystem + Send + Sync> {
    #[cfg(feature = "fault-injection")]
    return Arc::new(crate::fault_injection::FaultyFileSystem::new(
        StdFileSystem::new(),
        crate::fault_injection::configured_fault(),
    ));
    #[cfg(not(feature = "fault-injection"))]
    Arc::new(StdFileSystem::new())
}

/// The free space of the import and the guided import; a build with the feature
/// `fault-injection` lets `FRAMEHIVE_FREE_SPACE` script it (ADR 0048).
pub(crate) fn import_free_space() -> Arc<dyn FreeSpace + Send + Sync> {
    #[cfg(feature = "fault-injection")]
    return Arc::new(crate::fault_injection::ScriptedFreeSpace::new(
        adapter_free_space::StatvfsFreeSpace::new(),
        crate::fault_injection::configured_free_space(),
    ));
    #[cfg(not(feature = "fault-injection"))]
    Arc::new(adapter_free_space::StatvfsFreeSpace::new())
}

/// The messages for the run error of a job that did not start, naming the folders as
/// given (CLI-001, CLI-011, CLI-012). The job creates the missing destinations only
/// after its own free-space check (IMPORT-012).
pub(super) fn start_error(error: RunError, folders: &Folders) -> NotStarted {
    match error {
        RunError::NotEnoughSpace(not_enough) => NotStarted {
            messages: not_enough
                .shortages
                .iter()
                .map(|shortage| shortage_message(shortage, folders))
                .collect(),
            hint: None,
            ended_unexpectedly: false,
        },
        RunError::DestinationNotCreated(not_created) => {
            NotStarted::from(folders.not_created_message(not_created))
        }
        RunError::DestinationNotWritable(not_writable) => NotStarted::from(format!(
            "the destination {} cannot be written to: {}",
            folders.shown(&not_writable.destination).display(),
            PlainReason(&not_writable.error)
        )),
        error => NotStarted::from(error.to_string()),
    }
}
