// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The steps of the plan summary loop: showing and listing the plan, the job codes and the
//! import of each job group (CLI-003, CLI-031).

use std::path::PathBuf;

use devices::Device;
use import::{ImportSettings, JobCode, PlannedRun, SourceScan};

use super::{Chosen, Imported};
use crate::guided::dialog::{Dialog, Stop};
use crate::guided::groups::JobGroups;
use crate::guided::source::Source;
use crate::report::ReportPrinter;

impl Dialog<'_> {
    /// Shows the plan summary and the blockers, and returns the blockers and the warned
    /// backup destinations.
    pub(super) fn present_plan(
        &mut self,
        source: &Source,
        run: &import::ImportRun<'_>,
        (settings, plan): (&ImportSettings<'_>, &PlannedRun),
        groups: Option<&JobGroups>,
    ) -> (Vec<String>, Vec<PathBuf>) {
        let space = self.check_space(run, settings, plan);
        let same_disk: Vec<_> = space
            .shared
            .iter()
            .map(|shared| shared.backup_destination.clone())
            .collect();
        self.show_summary(source.device(), plan, (settings, groups), &same_disk);
        let (blockers, warned) = self.blockers(settings, space, source.is_camera());
        for blocker in &blockers {
            self.say(blocker);
        }
        (blockers, warned)
    }

    /// Lists the files of the plan without copying them.
    pub(super) fn list_plan(
        &mut self,
        run: &import::ImportRun<'_>,
        settings: ImportSettings<'_>,
        plan: PlannedRun,
        scan: &SourceScan,
    ) {
        let listing = ImportSettings {
            dry_run: true,
            ..settings
        };
        let mut printer = ReportPrinter::new(&mut *self.output, true);
        import::ProgressSink::scan_finished(&mut printer, scan);
        let summary = run.execute(&listing, plan, &mut printer);
        printer.print_summary(&summary);
    }

    /// Asks for one job code, which goes to every group when there are groups.
    pub(super) fn set_job_code(
        &mut self,
        card: &Device,
        (job_code, groups): (&mut Option<JobCode>, Option<&mut JobGroups>),
    ) -> Result<(), Stop> {
        let code = self.ask_job_code(card)?;
        match groups {
            Some(groups) => groups.codes.fill(Some(code)),
            None => *job_code = Some(code),
        }
        Ok(())
    }

    /// Runs the template step, and asks for a job code if the new template needs one.
    pub(super) fn retemplate(
        &mut self,
        source: &Source,
        scan: &SourceScan,
        (job_code, groups): (&mut Option<JobCode>, Option<&mut JobGroups>),
    ) -> Result<(), Stop> {
        self.template_step(source, scan, (job_code.as_ref(), groups.as_deref()))?;
        if !self.uses_job_code() {
            return Ok(());
        }
        if let Some(groups) = groups {
            if groups.lacks_code() {
                self.ask_group_codes(source.device(), groups, true)?;
            }
        } else if job_code.is_none() {
            *job_code = Some(self.ask_job_code(source.device())?);
        }
        Ok(())
    }

    /// Imports each job group as its own job, in order, and plans a group only once the
    /// one before it ended, so its names and numbers continue (CLI-031, "Guided import:
    /// run"). A group that does not start after the first ends the run as stopped, so
    /// the card is not offered for ejecting.
    pub(super) fn import_groups(
        &mut self,
        source: &Source,
        chosen: &Chosen,
        groups: &JobGroups,
        warned: &[PathBuf],
    ) -> Imported {
        let card = source.device();
        let mut all_ok = true;
        for (index, group) in groups.groups.iter().enumerate() {
            let settings = chosen.settings(source, groups.codes[index].as_ref());
            let Some(plan) = self.plan(source, &settings, &group.scan) else {
                return Self::group_not_started(index);
            };
            self.say(&groups.heading(card, index));
            let imported = self.import(source, &settings, plan, warned);
            if imported == Imported::Stopped
                && let Some(interrupted) = self.interrupted.as_mut()
            {
                interrupted.group_codes.clone_from(&groups.codes);
            }
            if imported != Imported::Reported {
                return if imported == Imported::NotStarted {
                    Self::group_not_started(index)
                } else {
                    imported
                };
            }
            all_ok &= self.last_report_ok;
        }
        self.last_report_ok = all_ok;
        Imported::Reported
    }

    /// The outcome of a group that did not start: the summary again for the first group,
    /// else the import ended without ejecting.
    fn group_not_started(index: usize) -> Imported {
        if index == 0 {
            Imported::NotStarted
        } else {
            Imported::Stopped
        }
    }
}
