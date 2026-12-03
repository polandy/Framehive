// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The import of `framehive import` once its settings are chosen (CLI-001, CLI-005,
//! CLI-011). It takes the state folder, the free space and the output from its caller,
//! so that tests can give their own.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use adapter_fs::StdFileSystem;
use files::{Cameras, FileSystem, FreeSpace, PlainReason};
use import::{
    CAMERA_FORMAT_READINESS_NOTE, Configuration, DryRunMemory, ImportJob, ImportJobReports,
    ImportJobSettings, ImportPorts, ImportProfile, ImportSettings, ImportSummary, OwnSource,
    PlannedRun, ProgressSink, RunError, SourceGuard, SourceScan, scan_source,
};
use import_wiring::import_ports;
use jobs::JobQueue;
use naming::CompatibilityMode;

use super::folders::{Folders, backup_names, resolve_sources};
use super::free_space::{check_free_space, shortage_message};
use super::locations::Locations;
use super::sources::{Enqueued, Streams};
use super::{ChosenSettings, choose_settings};
use crate::arguments::ImportArguments;
use crate::cameras::{OpenedCamera, camera_choice, open_camera};
use crate::report::ReportPrinter;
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
fn import_settings<'a>(
    folders: &'a Folders,
    chosen: &'a ChosenSettings,
    (backup_paths, video_backup_paths): (&'a [PathBuf], &'a [PathBuf]),
    dry_run: bool,
) -> ImportSettings<'a> {
    ImportSettings {
        source: &folders.source,
        destination: &folders.destination.path,
        backup_destinations: backup_paths,
        video_destination: folders.video_destination_path(),
        video_backup_destinations: video_backup_paths,
        template: &chosen.template,
        video_template: chosen.video_template.as_ref(),
        job_code: chosen.job_code.as_ref(),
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
                        surroundings.cameras,
                        &mut queue,
                        streams,
                    ),
                    named,
                )?;
                opened.extend(camera);
                Ok(scope.spawn(move || streams.reported(enqueued.follow(named, streams), named)))
            })
            .collect();
        following
            .into_iter()
            .zip(sources)
            .map(|(following, source)| {
                following
                    .and_then(|thread| streams.joined(thread, several.then_some(source.as_path())))
            })
            .collect()
    });
    Ok(results)
}

/// Opens the camera of one source, checks its free space, prepares its destinations,
/// plans its import and enqueues its job, in a dry run with the dry-run memory.
///
/// # Errors
///
/// Returns the messages of the errors that kept the source from starting.
fn enqueue_source<'f>(
    (arguments, source, chosen, folders): Given<'f>,
    (ports, dry_run_memory): (&ImportPorts, Option<&Arc<DryRunMemory>>),
    cameras: &dyn Cameras,
    queue: &mut JobQueue,
    streams: &Streams<'_>,
) -> Result<(Enqueued<'f>, Option<OpenedCamera>), NotStarted> {
    let camera = open_source_camera(source, cameras)?;
    let backup_paths = folders.backup_paths();
    let video_backup_paths = folders.video_backup_paths();
    let settings = import_settings(
        folders,
        chosen,
        (&backup_paths, &video_backup_paths),
        arguments.dry_run,
    );
    let own = camera
        .as_ref()
        .map(|camera| Box::new(camera.file_system.clone()) as OwnSource);
    let guard = ports
        .guard_source(own, chosen.source_stall_limit)
        .map_err(|error| error.to_string())?;
    let mut run = ports.import_run().reading_source_through(&guard);
    let mut printer = ReportPrinter::new(Vec::new(), arguments.dry_run)
        .with_backup_names(backup_names(folders))
        .with_format_verdict(chosen.minimum_verified_locations, chosen.color);
    if streams.is_live() {
        printer = printer.collapsing_failures();
    }
    if let Some(camera) = &camera {
        run = run.with_source(&guard).with_source_name(&camera.name);
        printer = printer.with_format_readiness_note(CAMERA_FORMAT_READINESS_NOTE);
    }
    let scan = scan_folders(&guard, camera.as_ref(), folders)?;
    printer.scan_finished(&scan);
    streams.print(&printer.take_written());
    let plan = run
        .plan(&settings, &scan)
        .map_err(|error| error.to_string())?;
    let space = check_free_space(&run, &settings, folders, &plan, &mut **streams.errors());
    let warned = match space {
        Ok(warned) => warned,
        Err(shortages) => {
            if arguments.dry_run {
                // A dry run still lists what it would do (CLI-011.3).
                run.execute(&settings, plan, &mut printer);
                streams.print(&printer.take_written());
            }
            return Err(shortages);
        }
    };
    let sizes = streams.plan(&plan);
    let reports = enqueue_job(
        (ports, dry_run_memory),
        (&settings, chosen.source_stall_limit),
        plan,
        camera.as_ref(),
        queue,
    )
    .map_err(|error| start_error(error, folders))?;
    let enqueued = Enqueued {
        reports,
        printer,
        sizes,
        folders,
        warned,
    };
    Ok((enqueued, camera))
}

/// Scans the source folder through `source`, which reads the camera when the source
/// is one.
///
/// # Errors
///
/// Returns the message of the error that kept the scan from finishing.
fn scan_folders(
    source: &SourceGuard,
    camera: Option<&OpenedCamera>,
    folders: &Folders,
) -> Result<SourceScan, String> {
    match camera {
        Some(camera) => camera.scan_through(source, &folders.source),
        None => scan_source(source, &folders.source, &folders.destination.path)
            .map_err(|error| error.to_string()),
    }
}

/// Enqueues the job of `plan` with the stall limit `limit`, reading from `camera` when
/// the source is one, in a dry run with the dry-run memory.
fn enqueue_job(
    (ports, dry_run_memory): (&ImportPorts, Option<&Arc<DryRunMemory>>),
    (settings, limit): (&ImportSettings<'_>, Duration),
    plan: PlannedRun,
    camera: Option<&OpenedCamera>,
    queue: &mut JobQueue,
) -> Result<ImportJobReports, RunError> {
    let job_settings = ImportJobSettings::of(settings).with_source_stall_limit(limit);
    let (job, reports) = ImportJob::new(ports.clone(), job_settings);
    let mut job = job.with_plan(plan);
    if let Some(memory) = dry_run_memory {
        job = job.with_dry_run_memory(Arc::clone(memory));
    }
    if let Some(camera) = camera {
        job = job.with_source(Box::new(camera.file_system.clone()), camera.name.clone());
    }
    job.enqueue(queue)?;
    Ok(reports)
}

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
