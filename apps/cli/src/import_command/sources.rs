// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The jobs of several sources in one `framehive import` (CLI-015): each job's reports
//! are followed on a thread of its own, and every report reaches the shared output in
//! one piece, so the lines of parallel jobs interleave only line by line.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::ScopedJoinHandle;

use domain::{Clock, Timestamp};
use import::{
    BackupOutcome, FileOutcome, FileReport, ImportJobReports, ImportSummary, PlannedRun,
    ProgressSink, SourceScan,
};

use super::folders::Folders;
use super::free_space::unknown_free_space_message;
use super::live_progress::LiveProgress;
use super::run::{NotStarted, start_error};
use crate::guided::{elapsed, terminal_columns};
use crate::report::ReportPrinter;
use crate::{write_error, write_warning};

/// Standard output and standard error, shared by the threads that follow the jobs.
pub(super) struct Streams<'a> {
    output: Mutex<&'a mut (dyn Write + Send)>,
    errors: Mutex<&'a mut (dyn Write + Send)>,
    /// The one progress line of a terminal, and when the run started (CLI-029).
    live: Option<(Mutex<LiveProgress>, Arc<dyn Clock + Send + Sync>, Timestamp)>,
}

impl<'a> Streams<'a> {
    /// Shares `output` and `errors`.
    pub(super) fn new(
        output: &'a mut (dyn Write + Send),
        errors: &'a mut (dyn Write + Send),
        live: Option<Arc<dyn Clock + Send + Sync>>,
    ) -> Self {
        Streams {
            output: Mutex::new(output),
            errors: Mutex::new(errors),
            live: live.map(|clock| {
                let started = clock.now();
                (
                    Mutex::new(LiveProgress::new(terminal_columns())),
                    clock,
                    started,
                )
            }),
        }
    }

    /// Whether one progress line is drawn.
    pub(super) fn is_live(&self) -> bool {
        self.live.is_some()
    }

    /// Adds the files of a planned source to the progress line; returns their sizes.
    pub(super) fn plan(&self, plan: &PlannedRun) -> Vec<u64> {
        let sizes: Vec<u64> = plan.files().iter().map(|file| file.found.size).collect();
        if let Some((live, ..)) = &self.live {
            let mut live = live.lock().unwrap_or_else(PoisonError::into_inner);
            live.plan(sizes.len(), sizes.iter().sum());
        }
        sizes
    }

    /// Counts a finished file of `size` bytes and redraws the progress line.
    fn file_done(&self, size: u64) {
        if let Some((live, clock, started)) = &self.live {
            let mut live = live.lock().unwrap_or_else(PoisonError::into_inner);
            live.finish_file(size, elapsed(*started, clock.now()));
            let mut output = self.output.lock().unwrap_or_else(PoisonError::into_inner);
            live.draw(&mut **output);
        }
    }

    /// Writes `lines` to the output in one piece.
    pub(super) fn print(&self, lines: &[u8]) {
        if lines.is_empty() {
            return;
        }
        let mut output = self.output.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((live, ..)) = &self.live {
            let mut live = live.lock().unwrap_or_else(PoisonError::into_inner);
            live.print(&mut **output, lines);
            return;
        }
        // A closed standard output must not stop the import; the exit code still tells the result.
        let _ = output.write_all(lines);
        let _ = output.flush();
    }

    /// Writes each error of `result` to standard error at once, after `named_source`
    /// when there are several sources, and returns `result` (CLI-015).
    pub(super) fn reported<T>(
        &self,
        result: Result<T, NotStarted>,
        named_source: Option<&Path>,
    ) -> Result<T, NotStarted> {
        if let Err(not_started) = &result {
            let mut errors = self.errors();
            for message in &not_started.messages {
                match named_source {
                    Some(source) => {
                        write_error(&mut **errors, &format!("{}: {message}", source.display()));
                    }
                    None => write_error(&mut **errors, message),
                }
            }
        }
        result
    }

    /// Waits for the thread that follows a job and returns its result; a thread that
    /// panicked is reported as an import that ended unexpectedly (CLI-015.11).
    ///
    /// # Errors
    ///
    /// Returns the thread's own error, or the unexpected stop of a panicked thread.
    pub(super) fn joined<T>(
        &self,
        thread: ScopedJoinHandle<'_, Result<T, NotStarted>>,
        named_source: Option<&Path>,
    ) -> Result<T, NotStarted> {
        thread.join().unwrap_or_else(|_| {
            let ended = Err(NotStarted::ended_unexpectedly());
            self.reported(ended, named_source)
        })
    }

    /// Standard error, for as long as the caller holds it.
    pub(super) fn errors(&self) -> MutexGuard<'_, &'a mut (dyn Write + Send)> {
        self.errors.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A source whose job is enqueued, the printer of its report, its folders, which
/// the errors of a job that does not start name as given, and the destinations whose
/// unknown free space the command already warned about (CLI-011).
pub(super) struct Enqueued<'f> {
    pub(super) reports: ImportJobReports,
    pub(super) printer: ReportPrinter<Vec<u8>>,
    /// The sizes of the planned files, in plan order, for the progress line.
    pub(super) sizes: Vec<u64>,
    pub(super) folders: &'f Folders,
    pub(super) warned: Vec<PathBuf>,
    /// The line before the summary: the source when there are several, or the source
    /// and the job group (CLI-015, CLI-031).
    pub(super) heading: Option<String>,
}

impl Enqueued<'_> {
    /// Prints the job's reports as they come and, when it ends, its summary after its
    /// heading, then a warning for each destination whose free space only the job could not
    /// read (CLI-011.9).
    ///
    /// # Errors
    ///
    /// Returns the message of the run error when the planned run cannot start.
    pub(super) fn follow(self, streams: &Streams<'_>) -> Result<ImportSummary, NotStarted> {
        let mut relay = Relay {
            printer: self.printer,
            streams,
            sizes: self.sizes,
            done: 0,
        };
        let end = self
            .reports
            .follow(&mut relay)
            .ok_or_else(NotStarted::ended_unexpectedly)?;
        // An opened camera comes back with the end report; the caller still holds it.
        let summary = end
            .result
            .map_err(|error| start_error(error, self.folders))?;
        let mut block = self
            .heading
            .map(|heading| format!("{heading}\n").into_bytes())
            .unwrap_or_default();
        relay.printer.print_summary(&summary);
        block.extend(relay.printer.take_written());
        streams.print(&block);
        let unwarned = summary
            .free_space_unknown
            .iter()
            .filter(|unknown| !self.warned.contains(&unknown.destination));
        for unknown in unwarned {
            let message = unknown_free_space_message(unknown, self.folders);
            write_warning(&mut **streams.errors(), &message);
        }
        for path in &summary.left_behind {
            let message = format!("{} is left behind; remove it by hand", path.display());
            write_warning(&mut **streams.errors(), &message);
        }
        if let Some(error) = &summary.history_error {
            write_error(&mut **streams.errors(), &error.to_string());
        }
        Ok(summary)
    }
}

/// Passes each report of one job on to the shared output as soon as it is printed.
struct Relay<'s, 'a> {
    printer: ReportPrinter<Vec<u8>>,
    streams: &'s Streams<'a>,
    sizes: Vec<u64>,
    done: usize,
}

impl Relay<'_, '_> {
    fn pass_on(&mut self) {
        self.streams.print(&self.printer.take_written());
    }
}

impl ProgressSink for Relay<'_, '_> {
    fn scan_finished(&mut self, scan: &SourceScan) {
        self.printer.scan_finished(scan);
        self.pass_on();
    }

    fn file_started(&mut self, path: &Path) {
        self.printer.file_started(path);
        self.pass_on();
    }

    fn file_finished(&mut self, report: &FileReport) {
        self.printer.file_finished(report);
        if self.streams.live.is_some() && went_well(report) {
            // The progress line stands for it; the import log has the file (CLI-029).
            self.printer.take_written();
        }
        self.pass_on();
        let size = self.sizes.get(self.done).copied().unwrap_or(0);
        self.done += 1;
        self.streams.file_done(size);
    }
}

/// Whether a file and each of its backups and its sidecar went without a failure.
fn went_well(report: &FileReport) -> bool {
    !matches!(report.outcome, FileOutcome::Failed(_))
        && report.sidecar_error.is_none()
        && report
            .backups
            .iter()
            .all(|backup| !matches!(backup.outcome, BackupOutcome::Failed(_)))
}
