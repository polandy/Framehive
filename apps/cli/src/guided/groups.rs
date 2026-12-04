// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The job groups of a card or camera in the guided import: the summary lines, the job
//! code prompts and the import of each group as its own job (CLI-031).

use devices::Device;
use domain::LocalDateTime;
use import::{ImportRun, JobCode, JobCodeChoice, JobCodeChoiceError, JobGroup, SourceScan};

use super::dialog::{Dialog, Stop};
use super::source::Source;

/// The job groups of a source with the job code of each; a source with fewer than two
/// groups has none (CLI-031, "One group is no group").
#[derive(Debug, Clone)]
pub(super) struct JobGroups {
    pub(super) groups: Vec<JobGroup>,
    /// The job code of each group, in the order of `groups`.
    pub(super) codes: Vec<Option<JobCode>>,
}

impl JobGroups {
    /// The groups of `scan` by `job_gap_minutes`, each with `code`; `None` for a source
    /// with one group or with detection off.
    pub(super) fn detect(
        run: &ImportRun<'_>,
        source: &Source,
        scan: &SourceScan,
        job_gap_minutes: u32,
        code: Option<&JobCode>,
    ) -> Option<Self> {
        if job_gap_minutes == 0 {
            return None;
        }
        let groups = run.job_groups(source.root(), scan, job_gap_minutes);
        (groups.len() > 1).then(|| JobGroups {
            codes: vec![code.cloned(); groups.len()],
            groups,
        })
    }

    /// Uses `codes` for the groups when there is one for each.
    pub(super) fn with_codes(mut self, codes: &[Option<JobCode>]) -> Self {
        if codes.len() == self.codes.len() {
            self.codes = codes.to_vec();
        }
        self
    }

    /// Whether a group has no job code.
    pub(super) fn lacks_code(&self) -> bool {
        self.codes.iter().any(Option::is_none)
    }

    /// The line of group `index` (counted from 0) in the plan summary.
    fn line(&self, index: usize, width: usize) -> String {
        let group = &self.groups[index];
        let code = self.codes[index].as_ref().map_or("(none)", JobCode::as_str);
        format!(
            "  group {}  {}   {:>width$} files   job code  {code}",
            index + 1,
            span_text(group),
            group.scan.files.len(),
        )
    }

    /// The lines of the plan summary, one per group.
    pub(super) fn lines(&self) -> Vec<String> {
        let width = self
            .groups
            .iter()
            .map(|group| group.scan.files.len().to_string().len())
            .max()
            .unwrap_or(1);
        (0..self.groups.len())
            .map(|index| self.line(index, width))
            .collect()
    }

    /// The line before the import of group `index` (counted from 0).
    pub(super) fn heading(&self, card: &Device, index: usize) -> String {
        let code = self.codes[index]
            .as_ref()
            .map(|code| format!(" ({})", code.as_str()))
            .unwrap_or_default();
        format!(
            "{}, group {} of {}{code}:",
            card.name(),
            index + 1,
            self.groups.len()
        )
    }
}

/// `2026-10-17 09:00 – 10:10`, with the date of the end when it is another day.
fn span_text(group: &JobGroup) -> String {
    let (Some(first), Some(last)) = (group.first, group.last) else {
        return "unknown".to_owned();
    };
    let same_day =
        (first.year(), first.month(), first.day()) == (last.year(), last.month(), last.day());
    let end = if same_day {
        clock_text(last)
    } else {
        format!("{} {}", date_text(last), clock_text(last))
    };
    format!("{} {} – {end}", date_text(first), clock_text(first))
}

/// The time of a group in the prompt: `2026-10-17 09:00`, or `unknown`.
fn time_text(time: Option<LocalDateTime>) -> String {
    time.map_or_else(
        || "unknown".to_owned(),
        |time| format!("{} {}", date_text(time), clock_text(time)),
    )
}

fn date_text(time: LocalDateTime) -> String {
    format!("{:04}-{:02}-{:02}", time.year(), time.month(), time.day())
}

fn clock_text(time: LocalDateTime) -> String {
    format!("{:02}:{:02}", time.hour(), time.minute())
}

impl Dialog<'_> {
    /// Asks for the job code of each group, one prompt per group (CLI-031, "Guided
    /// import: summary"). An empty answer takes the most recent job code for the first
    /// group and the previous group's code for the later ones, or none; a number picks
    /// a recent job code. With `required`, a group needs a code, because the template
    /// has `{job}`.
    pub(super) fn ask_group_codes(
        &mut self,
        card: &Device,
        groups: &mut JobGroups,
        required: bool,
    ) -> Result<(), Stop> {
        let choice = JobCodeChoice::new(&self.state.job_codes);
        let recent = choice.recent().to_vec();
        if !recent.is_empty() {
            self.say("Recent job codes:");
            for (index, job_code) in recent.iter().enumerate() {
                self.say(&format!("  {}  {}", index + 1, job_code.as_str()));
            }
        }
        let mut default = recent.first().cloned();
        for index in 0..groups.groups.len() {
            let group = &groups.groups[index];
            let prompt = format!(
                "Job code for group {} ({} – {}, {} files) [{}]: ",
                index + 1,
                time_text(group.first),
                time_text(group.last),
                group.scan.files.len(),
                default.as_ref().map_or("none", JobCode::as_str)
            );
            let code = self.ask_group_code(card, &choice, default.as_ref(), required, &prompt)?;
            default.clone_from(&code);
            groups.codes[index] = code;
        }
        Ok(())
    }

    /// Asks for one group's job code until the answer is valid.
    fn ask_group_code(
        &mut self,
        card: &Device,
        choice: &JobCodeChoice,
        default: Option<&JobCode>,
        required: bool,
        prompt: &str,
    ) -> Result<Option<JobCode>, Stop> {
        loop {
            let answer = self.prompt(prompt, Some(card))?;
            if answer.is_empty() {
                match default {
                    Some(code) => return Ok(Some(code.clone())),
                    None if !required => return Ok(None),
                    None => {
                        self.say("A job code is needed, because the template has {job}.");
                        continue;
                    }
                }
            }
            match choice.choose(&answer) {
                Ok(code) => return Ok(Some(code)),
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
