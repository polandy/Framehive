// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The plan summary of the guided import: what it shows, what keeps Enter from
//! starting the import, and the choices (CLI-003, CLI-006).

use std::path::{Path, PathBuf};

use crate::shown;
use crate::warning_text::{same_disk, unknown_free_space};
use devices::Device;
use domain::LocalDateTime;
use import::{
    BackupDestinationProblem, FreeSpaceCheck, ImportMetadata, ImportRun, ImportSettings,
    PlanSummary, PlannedRun, SpaceShortage, check_backup_destinations,
};

use super::dialog::{Dialog, Stop};
use super::format::{size_text, space_text};
use super::groups::JobGroups;

/// The line under a summary whose destination lies inside the card.
const ON_CARD: &str = "The destination is on the card; type d to choose another.";

/// What the person chose at the plan summary.
pub(super) enum Action {
    Import,
    List,
    JobCode,
    GroupCodes,
    Template,
    Destination,
    Backup,
}

impl Dialog<'_> {
    /// Prints the plan summary (CLI-003, "Plan summary").
    pub(super) fn show_summary(
        &mut self,
        card: &Device,
        plan: &PlannedRun,
        (settings, groups): (&ImportSettings<'_>, Option<&JobGroups>),
        same_disk: &[PathBuf],
    ) {
        let files = plan.files();
        let bytes = files.iter().map(|file| file.found.size).sum();
        let captured = captured_text(plan)
            .map(|dates| format!(", captured {dates}"))
            .unwrap_or_default();
        self.say(&format!(
            "{}: {}, {}{captured}",
            card.name(),
            counts_text(plan),
            size_text(bytes)
        ));
        for line in groups.map(JobGroups::lines).unwrap_or_default() {
            self.say(&line);
        }
        self.say(&format!(
            "  to        {}",
            shown::path(settings.destination)
        ));
        if settings.backup_destinations.is_empty() {
            self.say("  backup    none (single copy)");
        }
        for backup in settings.backup_destinations {
            let mark = if same_disk.contains(backup) {
                "  (same disk)"
            } else {
                ""
            };
            self.say(&format!("  backup    {}{mark}", shown::path(backup)));
        }
        self.say(&format!("  named     {}", settings.template.as_str()));
        // The group lines carry the job codes of a card with several groups.
        if groups.is_none()
            && settings.template.uses_job_code()
            && let Some(job_code) = settings.job_code
        {
            self.say(&format!("  job code  {}", job_code.as_str()));
        }
        for line in metadata_lines(settings.metadata) {
            self.say(&line);
        }
    }

    /// The free space of the destinations of `plan`, and a warning for each backup on
    /// the disk of another destination that the dialog has not warned about yet
    /// (CLI-029).
    pub(super) fn check_space(
        &mut self,
        run: &ImportRun<'_>,
        settings: &ImportSettings<'_>,
        plan: &PlannedRun,
    ) -> FreeSpaceCheck {
        let space = run.check_free_space(settings, plan);
        let home = Some(self.environment.home.clone());
        for shared in &space.shared {
            if !self.same_disk_warned.contains(&shared.backup_destination) {
                self.same_disk_warned
                    .push(shared.backup_destination.clone());
                self.warn(&same_disk(&shared.backup_destination, home.as_deref()));
            }
        }
        space
    }

    /// The lines that keep the import from starting, and a warning for each
    /// destination whose free space is unknown (CLI-003, CLI-006, CLI-011), returned
    /// with those destinations. A `camera` has no destination on the card.
    pub(super) fn blockers(
        &mut self,
        settings: &ImportSettings<'_>,
        space: FreeSpaceCheck,
        camera: bool,
    ) -> (Vec<String>, Vec<PathBuf>) {
        // No destination can lie on a camera (CLI-014).
        let card = (!camera).then_some(settings.source);
        let mut lines = blockers(settings, card);
        lines.extend(space_blockers(&space.shortages));
        let home = Some(self.environment.home.clone());
        for unknown in &space.unknown {
            self.warn(&unknown_free_space(
                unknown,
                &unknown.destination,
                home.as_deref(),
            ));
        }
        let warned = space
            .unknown
            .into_iter()
            .map(|unknown| unknown.destination)
            .collect();
        (lines, warned)
    }

    /// Asks what to do at the plan summary.
    pub(super) fn summary_action(
        &mut self,
        card: &Device,
        (uses_job_code, grouped): (bool, bool),
        blockers: &[String],
    ) -> Result<Action, Stop> {
        let (prompt, hint) = match (uses_job_code, grouped) {
            (false, false) => (
                "[Enter] import  [l] list  [t] template  [d] destination  [b] backup  [q] quit: ",
                "Type l, t, d, b or q, or press Enter to import.",
            ),
            (true, false) => (
                "[Enter] import  [l] list  [j] job code  [t] template  [d] destination  [b] backup  [q] quit: ",
                "Type l, j, t, d, b or q, or press Enter to import.",
            ),
            (false, true) => (
                "[Enter] import  [l] list  [g] group job codes  [t] template  [d] destination  [b] backup  [q] quit: ",
                "Type l, g, t, d, b or q, or press Enter to import.",
            ),
            (true, true) => (
                "[Enter] import  [l] list  [j] job code  [g] group job codes  [t] template  [d] destination  [b] backup  [q] quit: ",
                "Type l, j, g, t, d, b or q, or press Enter to import.",
            ),
        };
        loop {
            match self.prompt(prompt, Some(card))?.as_str() {
                "" if !blockers.is_empty() => {
                    for blocker in blockers {
                        self.say(blocker);
                    }
                }
                "" => return Ok(Action::Import),
                "l" => return Ok(Action::List),
                "j" if uses_job_code => return Ok(Action::JobCode),
                "g" if grouped => return Ok(Action::GroupCodes),
                "t" => return Ok(Action::Template),
                "d" => return Ok(Action::Destination),
                "b" => return Ok(Action::Backup),
                _ => self.say(hint),
            }
        }
    }
}

/// The lines that keep the import from starting: a destination on the card, and a
/// backup destination that is invalid (CLI-003, CLI-006). `card` is the source the
/// destinations are checked against, none for a camera. The free space is checked
/// apart, in [`space_blockers`].
fn blockers(settings: &ImportSettings<'_>, card: Option<&Path>) -> Vec<String> {
    let mut blockers = Vec::new();
    if card.is_some_and(|card| settings.destination.starts_with(card)) {
        blockers.push(ON_CARD.to_owned());
    }
    if let Err(error) =
        check_backup_destinations(card, settings.destination, settings.backup_destinations)
    {
        let reason = match error.problem {
            BackupDestinationProblem::InsideSource => "it is on the card".to_owned(),
            problem => problem.to_string(),
        };
        blockers.push(format!(
            "The backup folder {} cannot be used: {reason}; type b to change it.",
            shown::path(&error.path)
        ));
    }
    blockers
}

/// The line under a summary for each file system that cannot hold what the import
/// writes to it (CLI-011).
fn space_blockers(shortages: &[SpaceShortage]) -> Vec<String> {
    shortages
        .iter()
        .map(|shortage| {
            let folders = shortage
                .destinations
                .iter()
                .map(|folder| shown::path(folder))
                .collect::<Vec<_>>()
                .join(", ");
            format!(
                "Not enough space at {folders}: {}; type d or b to change a folder.",
                space_text(shortage)
            )
        })
        .collect()
}

/// How many files the plan holds: `3 files`, or with files imported before or left out
/// `12 files (0 new, 12 imported before), 1 left out` (CLI-003).
fn counts_text(plan: &PlannedRun) -> String {
    let summary = PlanSummary::of(plan);
    let history = if summary.imported_before > 0 {
        format!(
            " ({} new, {} imported before)",
            summary.new_files(),
            summary.imported_before
        )
    } else {
        String::new()
    };
    let left_out = if summary.left_out > 0 {
        format!(", {} left out", summary.left_out)
    } else {
        String::new()
    };
    format!("{} files{history}{left_out}", summary.total_files)
}

/// `2026-10-17 to 2026-10-19`, or one date, for the planned files with a date.
fn captured_text(plan: &PlannedRun) -> Option<String> {
    let (first, last) = PlanSummary::of(plan).captured?;
    if (first.year(), first.month(), first.day()) == (last.year(), last.month(), last.day()) {
        Some(date_text(first))
    } else {
        Some(format!("{} to {}", date_text(first), date_text(last)))
    }
}

fn date_text(time: LocalDateTime) -> String {
    format!("{:04}-{:02}-{:02}", time.year(), time.month(), time.day())
}

/// The lines of the summary that show the values the import writes (CLI-017).
fn metadata_lines(metadata: &ImportMetadata) -> Vec<String> {
    let mut lines = Vec::new();
    if !metadata.creator.is_empty() {
        lines.push(format!("  creator   {}", metadata.creator.join("; ")));
    }
    if let Some(copyright) = &metadata.copyright {
        lines.push(format!("  copyright {copyright}"));
    }
    if !metadata.keywords.is_empty() {
        let keywords: Vec<String> = metadata.keywords.iter().map(ToString::to_string).collect();
        lines.push(format!("  keywords  {}", keywords.join(", ")));
    }
    lines
}
