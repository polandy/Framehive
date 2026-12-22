// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::{JobCode, JobCodeError, RecentJobCodes};

/// Why an answer is no job code.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum JobCodeChoiceError {
    /// An empty answer, and no job code was used before to default to.
    #[error("a job code is needed")]
    Missing,
    /// The answer breaks a rule of IMPORT-006.
    #[error(transparent)]
    Invalid(#[from] JobCodeError),
}

/// The choice of a job code: a number picks a recent one, anything else is a new code
/// (CLI-002, "Job code").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobCodeChoice {
    recent: Vec<JobCode>,
}

impl JobCodeChoice {
    /// Offers the job codes used before.
    #[must_use]
    pub fn new(recent: &RecentJobCodes) -> Self {
        Self {
            recent: recent.job_codes().to_vec(),
        }
    }

    /// The job codes offered, the most recent first.
    #[must_use]
    pub fn recent(&self) -> &[JobCode] {
        &self.recent
    }

    /// The job code `answer` stands for: empty is the most recent one, a number in
    /// range picks that one (counted from 1), anything else is parsed as a new code.
    ///
    /// # Errors
    ///
    /// [`JobCodeChoiceError::Missing`] for an empty answer without recent codes, and
    /// [`JobCodeChoiceError::Invalid`] for a new code that breaks IMPORT-006.
    pub fn choose(&self, answer: &str) -> Result<JobCode, JobCodeChoiceError> {
        if self.recent.is_empty() && answer.is_empty() {
            return Err(JobCodeChoiceError::Missing);
        }
        let index = match answer {
            "" => Some(0),
            number => number
                .parse::<usize>()
                .ok()
                .and_then(|number| number.checked_sub(1)),
        };
        if let Some(job_code) = index.and_then(|index| self.recent.get(index)) {
            return Ok(job_code.clone());
        }
        Ok(JobCode::parse(answer)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn choice(codes: &[&str]) -> JobCodeChoice {
        JobCodeChoice::new(&RecentJobCodes::from_stored(codes))
    }

    /// spec: CLI-002.12
    #[test]
    fn empty_and_numbers_pick_a_recent_code() {
        let choice = choice(&["Harbour", "Alps"]);
        assert_eq!(choice.choose("").unwrap().as_str(), "Harbour");
        assert_eq!(choice.choose("2").unwrap().as_str(), "Alps");
    }

    /// spec: CLI-002.13
    #[test]
    fn a_number_out_of_range_is_a_new_code() {
        assert_eq!(choice(&["Harbour"]).choose("7").unwrap().as_str(), "7");
    }

    /// spec: CLI-002.13
    #[test]
    fn an_invalid_new_code_is_refused() {
        assert!(matches!(
            choice(&[]).choose("a/b"),
            Err(JobCodeChoiceError::Invalid(_))
        ));
    }

    /// spec: CLI-002.13
    #[test]
    fn empty_without_recent_codes_is_missing() {
        assert_eq!(choice(&[]).choose(""), Err(JobCodeChoiceError::Missing));
    }
}
