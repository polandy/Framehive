// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Planning and enqueuing the job of one unit of a source (CLI-001, CLI-005, CLI-031).

use std::sync::Arc;
use std::time::Duration;

use import::{
    CAMERA_FORMAT_READINESS_NOTE, DryRunMemory, ImportJob, ImportJobReports, ImportJobSettings,
    ImportPorts, ImportRun, ImportSettings, JobCode, PlannedRun, RunError, SourceGuard, SourceScan,
    scan_source,
};
use jobs::JobQueue;

use super::ChosenSettings;
use super::folders::{Folders, backup_names};
use super::free_space::check_free_space;
use super::run::{NotStarted, import_settings, start_error};
use super::sources::{Enqueued, Streams};
use super::units::Unit;
use crate::arguments::ImportArguments;
use crate::cameras::OpenedCamera;
use crate::report::ReportPrinter;

/// What the job of one unit is started with.
pub(super) struct Started<'a> {
    pub(super) run: &'a ImportRun<'a>,
    pub(super) camera: Option<&'a OpenedCamera>,
    pub(super) job_code: Option<&'a JobCode>,
    /// The line before the summary of the job (CLI-001, CLI-015, CLI-031).
    pub(super) heading: Option<String>,
}

/// The printer of one job's report.
pub(super) fn report_printer(
    arguments: &ImportArguments,
    chosen: &ChosenSettings,
    folders: &Folders,
    camera: Option<&OpenedCamera>,
    streams: &Streams<'_>,
) -> ReportPrinter<Vec<u8>> {
    let mut printer = ReportPrinter::new(Vec::new(), arguments.dry_run)
        .with_backup_names(backup_names(folders))
        .with_format_verdict(chosen.minimum_verified_locations, chosen.color);
    if streams.is_live() {
        printer = printer.collapsing_failures();
    }
    if camera.is_some() {
        printer = printer.with_format_readiness_note(CAMERA_FORMAT_READINESS_NOTE);
    }
    printer
}

/// Checks the free space of one unit, plans it and enqueues its job.
///
/// # Errors
///
/// Returns the messages of the errors that kept the job from starting.
pub(super) fn enqueue_unit<'f>(
    (arguments, chosen, folders): (&ImportArguments, &ChosenSettings, &'f Folders),
    started: Started<'_>,
    unit: &Unit,
    mut printer: ReportPrinter<Vec<u8>>,
    (ports, dry_run_memory): (&ImportPorts, Option<&Arc<DryRunMemory>>),
    queue: &mut JobQueue,
    streams: &Streams<'_>,
) -> Result<Enqueued<'f>, NotStarted> {
    let backup_paths = folders.backup_paths();
    let video_backup_paths = folders.video_backup_paths();
    let settings = import_settings(
        folders,
        chosen,
        (&backup_paths, &video_backup_paths),
        (started.job_code, arguments.dry_run),
    );
    if arguments.dry_run
        && let Some((_, _, header)) = &unit.group
    {
        printer.group_header(header);
    }
    let plan = started
        .run
        .plan(&settings, &unit.scan)
        .map_err(|error| error.to_string())?;
    let space = check_free_space(
        started.run,
        &settings,
        folders,
        &plan,
        &mut **streams.errors(),
    );
    let warned = match space {
        Ok(warned) => warned,
        Err(shortages) => {
            if arguments.dry_run {
                // A dry run still lists what it would do (CLI-011.3).
                started.run.execute(&settings, plan, &mut printer);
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
        started.camera,
        queue,
    )
    .map_err(|error| start_error(error, folders))?;
    Ok(Enqueued {
        reports,
        printer,
        sizes,
        folders,
        warned,
        heading: started.heading,
    })
}

/// Scans the source folder through `source`, which reads the camera when the source
/// is one.
///
/// # Errors
///
/// Returns the message of the error that kept the scan from finishing.
pub(super) fn scan_folders(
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
pub(super) fn enqueue_job(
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
