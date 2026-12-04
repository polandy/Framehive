// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use naming::{NameTemplate, TemplateError};

/// The template presets of the template step: label and template (CLI-002.7).
pub const TEMPLATE_PRESETS: [(&str, &str); 3] = [
    ("By day:", "{date:%Y}/{date:%Y-%m-%d}/{name}.{ext}"),
    (
        "By day and job code:",
        "{date:%Y}/{date:%Y-%m-%d}_{job}/{name}.{ext}",
    ),
    (
        "By month, renamed:",
        "{date:%Y}/{date:%Y-%m}/{date:%Y%m%d}_{number:4}.{ext}",
    ),
];

/// The job code a preview uses before one is chosen.
pub const PREVIEW_JOB_CODE: &str = "job-code";

/// The template text of the preset with `number`, counted from 1; the first preset for
/// a number out of range.
#[must_use]
pub fn preset_text(number: usize) -> &'static str {
    TEMPLATE_PRESETS
        .get(number.saturating_sub(1))
        .map_or(TEMPLATE_PRESETS[0].1, |preset| preset.1)
}

/// A template text that does not parse, with the error to point at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RejectedTemplate {
    /// The text that was tried.
    pub text: String,
    /// What is wrong with it, and where.
    pub error: TemplateError,
}

/// The choice of a name template among the presets and an own text (CLI-002, "Template step").
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TemplateChoice {
    remembered: Option<NameTemplate>,
}

impl TemplateChoice {
    /// Starts from the remembered template, if any.
    #[must_use]
    pub fn new(remembered: Option<NameTemplate>) -> Self {
        Self { remembered }
    }

    /// Whether the remembered template has `{job}`.
    #[must_use]
    pub fn uses_job_code(&self) -> bool {
        self.remembered
            .as_ref()
            .is_some_and(NameTemplate::uses_job_code)
    }

    /// The number, counted from 1, of the preset of the remembered template, or 1.
    #[must_use]
    pub fn default_preset(&self) -> usize {
        self.remembered
            .as_ref()
            .and_then(|template| {
                TEMPLATE_PRESETS
                    .iter()
                    .position(|preset| preset.1 == template.as_str())
            })
            .map_or(1, |index| index + 1)
    }

    /// The template `answer` stands for: empty is the default preset, a preset number is
    /// that preset, anything else is an own template.
    ///
    /// # Errors
    ///
    /// Returns the text and the error when it does not parse.
    pub fn parse(&self, answer: &str) -> Result<NameTemplate, RejectedTemplate> {
        let text = match answer {
            "" => preset_text(self.default_preset()),
            number => number
                .parse::<usize>()
                .ok()
                .and_then(|number| TEMPLATE_PRESETS.get(number.wrapping_sub(1)))
                .map_or(number, |preset| preset.1),
        };
        NameTemplate::parse(text).map_err(|error| RejectedTemplate {
            text: text.to_owned(),
            error,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// spec: CLI-002.7
    #[test]
    fn empty_is_the_first_preset_on_the_first_run() {
        let template = TemplateChoice::default().parse("").unwrap();
        assert_eq!(template.as_str(), TEMPLATE_PRESETS[0].1);
    }

    /// spec: CLI-002.7
    #[test]
    fn a_number_picks_a_preset() {
        let template = TemplateChoice::default().parse("3").unwrap();
        assert_eq!(template.as_str(), TEMPLATE_PRESETS[2].1);
    }

    /// spec: CLI-002.7
    #[test]
    fn empty_is_the_remembered_preset() {
        let remembered = NameTemplate::parse(TEMPLATE_PRESETS[1].1).unwrap();
        let choice = TemplateChoice::new(Some(remembered));
        assert_eq!(choice.default_preset(), 2);
        assert!(choice.uses_job_code());
        assert_eq!(choice.parse("").unwrap().as_str(), TEMPLATE_PRESETS[1].1);
    }

    /// spec: CLI-002.8
    #[test]
    fn an_own_template_with_an_error_is_rejected_with_its_text() {
        let rejected = TemplateChoice::default().parse("{nope}").unwrap_err();
        assert_eq!(rejected.text, "{nope}");
    }

    /// spec: CLI-002.7
    #[test]
    fn a_number_out_of_range_is_tried_as_an_own_template() {
        assert_eq!(TemplateChoice::default().parse("9").unwrap_err().text, "9");
    }
}
