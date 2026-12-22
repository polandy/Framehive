// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Job groups in `framehive import` (CLI-031): the job gap, the job code of each group
//! and the header line of a group.

use std::collections::BTreeMap;

use domain::LocalDateTime;
use import::{JobCode, JobGroup, MAX_JOB_GAP_MINUTES};

/// The job gap of `--job-gap`, else `profile_gap`, else the default (CLI-031).
///
/// # Errors
///
/// Returns the message for a `--job-gap` that is not a whole number from 0 to 10080.
pub(super) fn job_gap(text: Option<&str>, profile_gap: u32) -> Result<u32, String> {
    let Some(text) = text else {
        return Ok(profile_gap);
    };
    text.bytes()
        .all(|byte| byte.is_ascii_digit())
        .then(|| text.parse::<u32>().ok())
        .flatten()
        .filter(|minutes| *minutes <= MAX_JOB_GAP_MINUTES)
        .ok_or_else(|| format!("--job-gap must be a whole number from 0 to {MAX_JOB_GAP_MINUTES}"))
}

/// The job codes of `--group-job-code`, by group number counted from 1.
#[derive(Debug, Default)]
pub(super) struct GroupCodes(BTreeMap<usize, JobCode>);

impl GroupCodes {
    /// Parses the `<N>=<CODE>` texts of `--group-job-code`.
    ///
    /// # Errors
    ///
    /// Returns the message for a flag without `--split-jobs`, a text that is not
    /// `<N>=<CODE>`, a group named twice, or a job code IMPORT-006 rejects.
    pub(super) fn parse(texts: &[String], split_jobs: bool) -> Result<Self, String> {
        if !texts.is_empty() && !split_jobs {
            return Err("--group-job-code needs --split-jobs".to_owned());
        }
        let mut codes = BTreeMap::new();
        for text in texts {
            let (number, code) = text
                .split_once('=')
                .filter(|(number, _)| {
                    !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit())
                })
                .and_then(|(number, code)| Some((number.parse::<usize>().ok()?, code)))
                .ok_or_else(|| "--group-job-code expects <N>=<CODE>".to_owned())?;
            let code = JobCode::parse(code)
                .map_err(|error| format!("invalid job code {code:?}: {error}"))?;
            if codes.insert(number, code).is_some() {
                return Err(format!("--group-job-code {number} is given twice"));
            }
        }
        Ok(GroupCodes(codes))
    }

    /// Checks that every named group exists among `total` groups.
    ///
    /// # Errors
    ///
    /// Returns the message for a number below 1 or above `total`.
    pub(super) fn check_total(&self, total: usize) -> Result<(), String> {
        match self
            .0
            .keys()
            .find(|number| **number < 1 || **number > total)
        {
            Some(number) => Err(format!(
                "--group-job-code {number}: the source has {total} job groups"
            )),
            None => Ok(()),
        }
    }

    /// The job code of group `number`, if `--group-job-code` names one.
    pub(super) fn get(&self, number: usize) -> Option<&JobCode> {
        self.0.get(&number)
    }
}

/// The header of group `number` of `total` in a dry run (CLI-031).
pub(super) fn header(number: usize, total: usize, group: &JobGroup) -> String {
    let time = |time: Option<LocalDateTime>| {
        time.map_or_else(
            || "unknown".to_owned(),
            |time| {
                format!(
                    "{:04}-{:02}-{:02} {:02}:{:02}",
                    time.year(),
                    time.month(),
                    time.day(),
                    time.hour(),
                    time.minute()
                )
            },
        )
    };
    format!(
        "group {number} of {total}: {} – {}, {} assets",
        time(group.first),
        time(group.last),
        group.scan.files.len()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| (*item).to_owned()).collect()
    }

    #[test]
    fn the_job_gap_is_a_whole_number_in_range() {
        assert_eq!(job_gap(None, 240), Ok(240));
        assert_eq!(job_gap(Some("0"), 240), Ok(0));
        assert_eq!(job_gap(Some("10080"), 240), Ok(10_080));
        for bad in ["10081", "-1", "1.5", "", "abc", "+5"] {
            assert!(job_gap(Some(bad), 240).is_err(), "{bad}");
        }
    }

    #[test]
    fn group_codes_are_checked_in_the_order_of_the_table() {
        assert!(GroupCodes::parse(&texts(&["1=A"]), false).is_err());
        assert!(GroupCodes::parse(&texts(&["A"]), true).is_err());
        assert!(GroupCodes::parse(&texts(&["x=A"]), true).is_err());
        let twice = GroupCodes::parse(&texts(&["1=A", "1=B"]), true).unwrap_err();
        assert_eq!(twice, "--group-job-code 1 is given twice");
        let codes = GroupCodes::parse(&texts(&["2=B"]), true).unwrap();
        assert!(codes.get(2).is_some() && codes.get(1).is_none());
        assert!(codes.check_total(2).is_ok());
        assert!(codes.check_total(1).is_err());
    }
}
