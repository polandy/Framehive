// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The template step and the job code prompt of the guided import (CLI-002).

use crate::{report, shown};
use devices::Device;
use import::{
    FilePlan, JobCode, JobCodeChoice, JobCodeChoiceError, PREVIEW_JOB_CODE, PlannedRun,
    RejectedTemplate, SourceScan, TEMPLATE_PRESETS, TemplateChoice,
};
use naming::NameTemplate;

use super::dialog::{Dialog, Stop};
use super::groups::JobGroups;
use super::source::Source;

/// How many files the preview of a template shows.
const PREVIEW_FILES: usize = 5;

impl Dialog<'_> {
    /// Whether the remembered template has `{job}`.
    pub(super) fn uses_job_code(&self) -> bool {
        self.template_choice().uses_job_code()
    }

    fn template_choice(&self) -> TemplateChoice {
        TemplateChoice::new(self.state.template.clone())
    }

    /// Asks for a template until the person accepts one in the preview, and remembers
    /// it (CLI-002, "Template step").
    pub(super) fn template_step(
        &mut self,
        source: &Source,
        scan: &SourceScan,
        (job_code, groups): (Option<&JobCode>, Option<&JobGroups>),
    ) -> Result<(), Stop> {
        loop {
            let template = self.ask_template(source.device())?;
            if self.preview(source, scan, &template, (job_code, groups))? {
                self.state.template = Some(template);
                self.remember();
                return Ok(());
            }
        }
    }

    /// Shows the presets and returns the first answer that parses.
    fn ask_template(&mut self, card: &Device) -> Result<NameTemplate, Stop> {
        loop {
            self.say("How should the photos be named?");
            for (index, (label, template)) in TEMPLATE_PRESETS.iter().enumerate() {
                self.say(&format!("  {}  {label:<21}{template}", index + 1));
            }
            let choice = self.template_choice();
            let default = choice.default_preset();
            let prompt = format!(
                "Choose 1–{} or type a template [{default}]: ",
                TEMPLATE_PRESETS.len()
            );
            let answer = self.prompt(&prompt, Some(card))?;
            match choice.parse(&answer) {
                Ok(template) => return Ok(template),
                Err(rejected) => self.show_template_error(&rejected),
            }
        }
    }

    /// Prints the template with a caret under the column of the error.
    fn show_template_error(&mut self, rejected: &RejectedTemplate) {
        self.say(&format!("  {}", rejected.text));
        let indent = " ".repeat(rejected.error.column.saturating_sub(1));
        self.say(&format!("  {indent}^ {}", rejected.error.kind));
    }

    /// Previews `template` with the first files of the card or camera and asks whether
    /// to use it.
    fn preview(
        &mut self,
        source: &Source,
        scan: &SourceScan,
        template: &NameTemplate,
        (job_code, groups): (Option<&JobCode>, Option<&JobGroups>),
    ) -> Result<bool, Stop> {
        let card = source.device();
        let preview_job_code = template
            .uses_job_code()
            .then(|| JobCode::parse(PREVIEW_JOB_CODE).ok())
            .flatten();
        let destination = match (self.ports.resolve_folder)(&self.destination()) {
            Ok(destination) => destination,
            Err(error) => {
                self.say(&format!("The template cannot be previewed: {error}"));
                return self.ask_yes("Use this template? [Y/n]: ", Some(card));
            }
        };
        let settings_for = |job_code| import::ImportSettings {
            source: source.root(),
            destination: &destination,
            backup_destinations: &[],
            video_destination: None,
            video_backup_destinations: &[],
            template,
            video_template: None,
            job_code,
            metadata: import::ImportMetadata::none(),
            mode: naming::CompatibilityMode::On,
            policy: import::ConflictPolicy::AddSuffix,
            dry_run: true,
        };
        let ports = self.ports;
        let run = source.run(&ports);
        let previewed = if let Some(groups) = groups {
            let first_files = groups.groups.iter().zip(&groups.codes).take(PREVIEW_FILES);
            first_files
                .map(|(group, code)| {
                    let settings = settings_for(code.as_ref().or(preview_job_code.as_ref()));
                    run.preview_first(&settings, &group.scan, 1)
                })
                .collect::<Result<Vec<_>, _>>()
                .map(|plans| (plans, true))
        } else {
            let settings = settings_for(job_code.or(preview_job_code.as_ref()));
            run.preview_first(&settings, scan, PREVIEW_FILES)
                .map(|plan| (vec![plan], false))
        };
        match previewed {
            Ok((plans, per_group)) => self.show_preview(card, &plans, per_group),
            Err(error) => self.say(&format!("The template cannot be previewed: {error}")),
        }
        self.ask_yes("Use this template? [Y/n]: ", Some(card))
    }

    /// Shows the previewed files of `plans`: the first files of the card, or with
    /// `per_group` the first file of each job group (CLI-031).
    fn show_preview(&mut self, card: &Device, plans: &[PlannedRun], per_group: bool) {
        let files: Vec<_> = plans.iter().flat_map(PlannedRun::files).collect();
        if per_group {
            self.say(&format!(
                "Preview with the first file of each of the first {} job groups of {}:",
                files.len(),
                card.name()
            ));
        } else {
            self.say(&format!(
                "Preview with the first {} files of {}:",
                files.len(),
                card.name()
            ));
        }
        for file in files {
            let source = shown::path(&file.found.path);
            let mark = if file.imported_before {
                "  (imported before)"
            } else {
                ""
            };
            let dated = report::dated_note(file.no_capture_time.as_ref());
            let line = match &file.planned {
                Ok(FilePlan::Named(planned)) => match &planned.target {
                    Ok(target) => format!("  {source} -> {target}{dated}{mark}"),
                    Err(error) => format!("  {source} -> cannot be named: {error}"),
                },
                // A preview names every file, so this is not reached.
                Ok(FilePlan::ImportedBefore { target }) => {
                    format!("  {source} -> {target}  (imported before)")
                }
                Err(error) => format!("  {source} -> cannot be named: {error}"),
            };
            self.say(&shown::on_one_line(&line));
        }
    }

    /// Asks for the job code of a card (CLI-002, "Job code").
    pub(super) fn ask_job_code(&mut self, card: &Device) -> Result<JobCode, Stop> {
        let choice = JobCodeChoice::new(&self.state.job_codes);
        let recent = choice.recent();
        let prompt = if recent.is_empty() {
            "Job code: ".to_owned()
        } else {
            self.say("Job code:");
            for (index, job_code) in recent.iter().enumerate() {
                self.say(&format!("  {}  {}", index + 1, job_code.as_str()));
            }
            let choices = if recent.len() == 1 {
                "1".to_owned()
            } else {
                format!("1–{}", recent.len())
            };
            format!("Choose {choices} or type a job code [1]: ")
        };
        loop {
            let answer = self.prompt(&prompt, Some(card))?;
            match choice.choose(&answer) {
                Ok(job_code) => return Ok(job_code),
                Err(JobCodeChoiceError::Missing) => {
                    self.say("A job code is needed, because the template has {job}.");
                }
                Err(JobCodeChoiceError::Invalid(error)) => {
                    self.say(&format!("Invalid job code: {error}."));
                }
            }
        }
    }
}
