// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The template step and the job code prompt of the guided import (CLI-002).

use crate::shown;
use devices::Device;
use import::{
    FilePlan, JobCode, JobCodeChoice, JobCodeChoiceError, PREVIEW_JOB_CODE, PlannedRun,
    RejectedTemplate, SourceScan, TEMPLATE_PRESETS, TemplateChoice,
};
use naming::NameTemplate;

use super::dialog::{Dialog, Stop};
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
        job_code: Option<&JobCode>,
    ) -> Result<(), Stop> {
        loop {
            let template = self.ask_template(source.device())?;
            if self.preview(source, scan, &template, job_code)? {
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
        job_code: Option<&JobCode>,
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
        let settings = import::ImportSettings {
            source: source.root(),
            destination: &destination,
            backup_destinations: &[],
            video_destination: None,
            video_backup_destinations: &[],
            template,
            video_template: None,
            job_code: job_code.or(preview_job_code.as_ref()),
            metadata: import::ImportMetadata::none(),
            mode: naming::CompatibilityMode::On,
            policy: import::ConflictPolicy::AddSuffix,
            dry_run: true,
        };
        let ports = self.ports;
        let run = source.run(&ports);
        match run.preview_first(&settings, scan, PREVIEW_FILES) {
            Ok(plan) => self.show_preview(card, &plan),
            Err(error) => self.say(&format!("The template cannot be previewed: {error}")),
        }
        self.ask_yes("Use this template? [Y/n]: ", Some(card))
    }

    fn show_preview(&mut self, card: &Device, plan: &PlannedRun) {
        self.say(&format!(
            "Preview with the first {} files of {}:",
            plan.files().len(),
            card.name()
        ));
        for file in plan.files() {
            let source = shown::path(&file.found.path);
            let mark = if file.imported_before {
                "  (imported before)"
            } else {
                ""
            };
            let line = match &file.planned {
                Ok(FilePlan::Named(planned)) => match &planned.target {
                    Ok(target) => format!("  {source} -> {target}{mark}"),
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
