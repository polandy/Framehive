// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! One card or camera of the guided import: the loop of the plan summary, the import and
//! its report (CLI-003, CLI-006, CLI-014). Opening, reading, ejecting and releasing are
//! in `device.rs`, the summary itself in `summary.rs`.

use std::path::PathBuf;

use devices::Device;
use files::ReadOnlyFileSystem;
use import::{
    ConflictPolicy, ImportMetadata, ImportSettings, JobCode, PlanSummary, PlannedRun, RunError,
    SourceScan,
};
use naming::{CompatibilityMode, NameTemplate, SequenceError};

use super::dialog::{Dialog, Interrupted, Stop};
use super::error_lines::{plan_error_line, start_error_line};
use super::groups::JobGroups;
use super::progress::{ImportContext, LazyProgress};
use super::source::Source;
use super::summary::Action;
use crate::JOB_ENDED_UNEXPECTEDLY;

mod steps;

/// Whether every file of `plan` was imported before.
fn nothing_new(plan: &PlannedRun) -> bool {
    PlanSummary::of(plan).nothing_new()
}

/// What the dialog has chosen for an import, owned so the dialog stays free to ask.
struct Chosen {
    destination: PathBuf,
    backups: Vec<PathBuf>,
    template: NameTemplate,
    metadata: ImportMetadata,
}

impl Chosen {
    /// The settings of a guided import: compatibility mode on, `add_suffix` (CLI-003).
    fn settings<'s>(
        &'s self,
        source: &'s Source,
        job_code: Option<&'s JobCode>,
    ) -> ImportSettings<'s> {
        ImportSettings {
            source: source.root(),
            destination: &self.destination,
            backup_destinations: &self.backups,
            video_destination: None,
            video_backup_destinations: &[],
            template: &self.template,
            video_template: None,
            job_code,
            metadata: &self.metadata,
            mode: CompatibilityMode::On,
            policy: ConflictPolicy::AddSuffix,
            dry_run: false,
        }
    }
}

impl Dialog<'_> {
    /// Opens and reads `device`, asks what the dialog still needs, imports it on Enter,
    /// and offers to eject or release it; with `resumed`, imports it again at once
    /// (CLI-003, "A card pulled during the import"; CLI-014).
    pub(super) fn import_device(
        &mut self,
        device: &Device,
        resumed: Option<Interrupted>,
    ) -> Result<(), Stop> {
        let Some((source, scan)) = self.read_device(device)? else {
            return Ok(());
        };
        if scan.files.is_empty() {
            self.say(&format!(
                "{} has no photos or videos to import.",
                device.name()
            ));
            return Ok(());
        }
        let resuming = resumed.is_some();
        let (mut job_code, group_codes) = resumed.map_or((None, Vec::new()), |interrupted| {
            (interrupted.job_code, interrupted.group_codes)
        });
        let ports = self.ports;
        let mut groups = JobGroups::detect(
            &source.run(&ports),
            &source,
            &scan,
            self.environment.job_gap_minutes,
            job_code.as_ref(),
        )
        .map(|groups| groups.with_codes(&group_codes));
        if self.state.template.is_none() {
            self.template_step(&source, &scan, (job_code.as_ref(), groups.as_ref()))?;
        }
        if !resuming && self.uses_job_code() {
            match groups.as_mut() {
                Some(groups) => self.ask_group_codes(device, groups, true)?,
                None => job_code = Some(self.ask_job_code(device)?),
            }
        }
        let reported = if resuming {
            self.import_at_once(&source, &scan, (job_code.as_ref(), groups))
        } else {
            self.summarise(&source, &scan, (job_code, groups))?
        };
        if reported {
            self.finish_device(source)?;
        }
        Ok(())
    }

    /// Imports the device of an interrupted import again without asking; returns
    /// whether the import was reported.
    fn import_at_once(
        &mut self,
        source: &Source,
        scan: &SourceScan,
        (job_code, groups): (Option<&JobCode>, Option<JobGroups>),
    ) -> bool {
        let Some(chosen) = self.chosen() else {
            return false;
        };
        if let Some(groups) = groups {
            return self.import_groups(source, &chosen, &groups, &[]) == Imported::Reported;
        }
        let settings = chosen.settings(source, job_code);
        let Some(plan) = self.plan(source, &settings, scan) else {
            return false;
        };
        self.import(source, &settings, plan, &[]) == Imported::Reported
    }

    /// Shows the plan summary until the person imports or quits; returns whether an
    /// import was reported.
    fn summarise(
        &mut self,
        source: &Source,
        scan: &SourceScan,
        (mut job_code, mut groups): (Option<JobCode>, Option<JobGroups>),
    ) -> Result<bool, Stop> {
        let ports = self.ports;
        let run = source.run(&ports);
        let card = source.device();
        loop {
            let Some(chosen) = self.chosen() else {
                return Ok(false);
            };
            // The whole card is planned for the summary; each group is planned again when
            // it is imported.
            let plan_code = groups
                .as_ref()
                .map_or_else(|| job_code.clone(), |groups| groups.codes[0].clone());
            let settings = chosen.settings(source, plan_code.as_ref());
            let plan = match run.plan(&settings, scan) {
                Ok(plan) => plan,
                Err(RunError::Sequence(SequenceError::Overflow(overflow))) => {
                    self.say(&format!(
                        "The template cannot number {}: {overflow}",
                        card.name()
                    ));
                    self.retemplate(source, scan, (&mut job_code, groups.as_mut()))?;
                    continue;
                }
                Err(error) => {
                    self.say(&plan_error_line(card, &error));
                    return Ok(false);
                }
            };
            let (blockers, warned) =
                self.present_plan(source, &run, (&settings, &plan), groups.as_ref());
            if nothing_new(&plan) && !self.ask_check_backups(card, &settings)? {
                return Ok(false);
            }
            let keys = (chosen.template.uses_job_code(), groups.is_some());
            match self.summary_action(card, keys, &blockers)? {
                Action::Import => {
                    let imported = match &groups {
                        Some(groups) => self.import_groups(source, &chosen, groups, &warned),
                        None => self.import(source, &settings, plan, &warned),
                    };
                    if imported != Imported::NotStarted {
                        return Ok(imported == Imported::Reported);
                    }
                }
                Action::List => self.list_plan(&run, settings, plan, scan),
                Action::JobCode => self.set_job_code(card, (&mut job_code, groups.as_mut()))?,
                Action::GroupCodes => {
                    if let Some(groups) = groups.as_mut() {
                        let required = chosen.template.uses_job_code();
                        self.ask_group_codes(card, groups, required)?;
                    }
                }
                Action::Template => {
                    self.retemplate(source, scan, (&mut job_code, groups.as_mut()))?;
                }
                Action::Destination => self.ask_destination(&chosen.destination)?,
                Action::Backup => self.ask_backups()?,
            }
        }
    }

    /// With nothing new on the card, asks whether to check the backups anyway; without
    /// backup destinations there is nothing to check and the answer is no (CLI-003).
    fn ask_check_backups(
        &mut self,
        card: &Device,
        settings: &ImportSettings<'_>,
    ) -> Result<bool, Stop> {
        if settings.backup_destinations.is_empty() {
            self.say("Nothing new.");
            return Ok(false);
        }
        self.ask_yes_or_no(
            "Nothing new. Check backups anyway? [y/N]: ",
            Some(card),
            false,
        )
    }

    /// Plans every file of `scan`, or prints why it cannot be planned.
    fn plan(
        &mut self,
        source: &Source,
        settings: &ImportSettings<'_>,
        scan: &SourceScan,
    ) -> Option<PlannedRun> {
        let ports = self.ports;
        let run = source.run(&ports);
        match run.plan(settings, scan) {
            Ok(plan) => Some(plan),
            Err(error) => {
                self.say(&plan_error_line(source.device(), &error));
                None
            }
        }
    }

    /// Imports `plan` with the progress line, then reports with the format readiness
    /// (CLI-007). The job creates the destination and the backup destinations once its
    /// free-space check passes (IMPORT-012); a destination whose free space it cannot
    /// read and that is not in `warned` gets a warning (CLI-011.10).
    fn import(
        &mut self,
        source: &Source,
        settings: &ImportSettings<'_>,
        plan: PlannedRun,
        warned: &[PathBuf],
    ) -> Imported {
        let ports = self.ports;
        let card = source.device();
        if let Some(job_code) = settings.job_code {
            self.state.job_codes.mark_used(job_code.clone());
            self.remember();
        }
        let sizes = plan.files().iter().map(|file| file.found.size).collect();
        let (job, reports) = source.import_job(ports.import, settings);
        // Asking before each file lets the progress see a pulled card or camera (CLI-003, CLI-014).
        let job = job.with_plan(plan).asking_before_each_file();
        if let Err(error) = job.enqueue(&mut self.jobs) {
            self.say(&start_error_line(card, &error));
            return Imported::NotStarted;
        }
        let context = ImportContext {
            output: &mut *self.output,
            watch: &mut self.watch,
            devices: ports.devices,
            cameras: ports.cameras,
            clock: &*ports.import.clock,
        };
        let camera = source
            .opened_camera()
            .map(|camera| &camera.file_system as &dyn ReadOnlyFileSystem);
        let mut progress = LazyProgress::new(context, card, camera, sizes);
        let result = match reports.follow(&mut progress) {
            Some(end) => end.result.map_err(|error| start_error_line(card, &error)),
            None => Err(format!(
                "Could not import {}: {JOB_ENDED_UNEXPECTEDLY}",
                card.name()
            )),
        };
        let summary = match result {
            Ok(summary) => summary,
            Err(line) => {
                drop(progress);
                self.say(&line);
                return Imported::NotStarted;
            }
        };
        let changes = progress.finish();
        self.show_changes(&changes);
        for unknown in &summary.free_space_unknown {
            if !warned.contains(&unknown.destination) {
                let home = Some(self.environment.home.clone());
                self.warn(&crate::warning_text::unknown_free_space(
                    unknown,
                    &unknown.destination,
                    home.as_deref(),
                ));
            }
        }
        if summary.stopped {
            self.interrupted_by_removal(source, settings.job_code);
            return Imported::Stopped;
        }
        self.report(&summary, source);
        Imported::Reported
    }

    /// Says that the device went during its import and remembers the import, to run it
    /// again when the device is back (CLI-003, CLI-014). A camera that stopped
    /// answering may still be listed; it is reported as removed now, and not again.
    fn interrupted_by_removal(&mut self, source: &Source, job_code: Option<&JobCode>) {
        let card = source.device();
        let line = if source.is_camera() {
            if self.watch.devices().contains(card) {
                self.say(&format!("[REMOVED] {}", card.name()));
                self.forget_unanswered(card);
            }
            format!(
                "{} was disconnected during the import. Connect it again to go on.",
                card.name()
            )
        } else {
            format!(
                "{} was removed during the import. Insert it again to go on.",
                card.name()
            )
        };
        self.say(&line);
        self.interrupted = Some(Interrupted {
            name: card.name().to_owned(),
            camera: source.is_camera(),
            job_code: job_code.cloned(),
            group_codes: Vec::new(),
        });
    }

    /// The folders, the template and the metadata of the next import; `None` after the
    /// folders could not be resolved or without a template.
    fn chosen(&mut self) -> Option<Chosen> {
        let (destination, backups) = self.resolved_folders()?;
        Some(Chosen {
            destination,
            backups,
            template: self.state.template.clone()?,
            metadata: self.environment.metadata.clone(),
        })
    }

    /// The destination and the backup destinations as the canonical absolute paths that
    /// identify them in the import history (IMPORT-009), or `None` after saying why one
    /// cannot be resolved.
    pub(super) fn resolved_folders(&mut self) -> Option<(PathBuf, Vec<PathBuf>)> {
        let folders: Vec<PathBuf> = std::iter::once(self.destination())
            .chain(self.state.backups.iter().cloned())
            .collect();
        let mut resolved = Vec::with_capacity(folders.len());
        for folder in &folders {
            match (self.ports.resolve_folder)(folder) {
                Ok(path) => resolved.push(path),
                Err(error) => {
                    self.say(&format!("Could not use {}: {error}", folder.display()));
                    return None;
                }
            }
        }
        let backups = resolved.split_off(1);
        resolved.pop().map(|destination| (destination, backups))
    }

    /// The remembered destination, or `<home>/Pictures` before one is chosen.
    pub(super) fn destination(&self) -> PathBuf {
        self.state
            .destination
            .clone()
            .unwrap_or_else(|| self.environment.home.join("Pictures"))
    }
}

/// How an import that was asked for ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Imported {
    /// It did not start; the plan summary is shown again.
    NotStarted,
    /// The device went during the import.
    Stopped,
    /// It ran and was reported.
    Reported,
}
