// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Planning an import run: dating the selected files, looking them up in the import
//! history, and naming the files not imported before (ADR 0020 §1, IMPORT-002).

use domain::LocalDateTime;
use naming::CounterDate;

use super::recognition::Recognized;
use super::rename::{import_plan, rename};
use super::{ImportRun, ImportSettings, PlannedRun, RunFile};
use crate::plan::{AssetFile, PlannedFile};
use crate::report::{FileError, RunError};
use crate::scan::{FoundFile, LeftOut, SourceScan};
use crate::sequence::{Reservation, sequence_range};

/// What the import plan of a [`PlannedRun`] was made from, so that [`ImportRun::start`]
/// can name its files again with the reserved numbers.
#[derive(Debug)]
pub(super) struct PlanInputs {
    /// The dated files that are not imported before, in scan order; each is its own
    /// asset until grouping exists.
    pub(super) assets: Vec<AssetFile>,
    pub(super) import_time: LocalDateTime,
    pub(super) first_sequence_number: u32,
    /// Whether the numbers from `first_sequence_number` on are reserved.
    pub(super) reserved: bool,
}

impl ImportRun<'_> {
    /// Reserves the sequence numbers of `plan`, unless it is a dry run or they are
    /// reserved already, and names its files again if another import took the numbers
    /// the plan showed (IMPORT-002, "Reservation"). An import job reserves when it is
    /// enqueued (IMPORT-015, "Enqueueing"); [`ImportRun::start`] reserves otherwise.
    ///
    /// # Errors
    ///
    /// Returns [`RunError::Sequence`] if the persisted counters cannot be read or
    /// stored, or the numbers do not fit the template; then nothing is reserved.
    pub(crate) fn reserve(
        &self,
        settings: &ImportSettings<'_>,
        plan: PlannedRun,
    ) -> Result<PlannedRun, RunError> {
        if settings.dry_run {
            return Ok(plan);
        }
        self.reserve_numbers(settings, plan)
    }

    /// Reserves the sequence numbers of `plan` as [`ImportRun::reserve`] does, also for
    /// a dry run: an import job does so with the dry-run memory as its counters
    /// (IMPORT-016).
    ///
    /// # Errors
    ///
    /// As [`ImportRun::reserve`].
    pub(crate) fn reserve_numbers(
        &self,
        settings: &ImportSettings<'_>,
        mut plan: PlannedRun,
    ) -> Result<PlannedRun, RunError> {
        if plan.naming.reserved {
            return Ok(plan);
        }
        let first = self.first_sequence_number(settings, &plan.naming, Reservation::Reserve)?;
        if first != plan.naming.first_sequence_number {
            plan.naming.first_sequence_number = first;
            rename(&mut plan, settings);
        }
        plan.naming.reserved = true;
        Ok(plan)
    }

    /// Plans the first `count` files like [`ImportRun::plan_first`], but names every
    /// file, also one imported before, for a preview of a template; such a file has
    /// [`RunFile::imported_before`] set. The plan is not meant to be executed.
    ///
    /// # Errors
    ///
    /// As [`ImportRun::plan_first`].
    pub fn preview_first(
        &self,
        settings: &ImportSettings<'_>,
        scan: &SourceScan,
        count: usize,
    ) -> Result<PlannedRun, RunError> {
        settings.check_templates()?;
        let import_time = self.import_time()?;
        let selected = scan.files[..count.min(scan.files.len())].to_vec();
        self.plan_at(settings, selected, scan.left_out.clone(), import_time, true)
    }

    /// The first sequence number of the import of `naming`, shown or reserved.
    pub(super) fn first_sequence_number(
        &self,
        settings: &ImportSettings<'_>,
        naming: &PlanInputs,
        reservation: Reservation,
    ) -> Result<u32, RunError> {
        let count = u32::try_from(naming.assets.len()).unwrap_or(u32::MAX);
        let today = CounterDate::of(naming.import_time);
        let range = sequence_range(
            self.counters,
            self.session,
            &settings.templates(),
            today,
            count,
            reservation,
        )?;
        Ok(range.map_or(1, |range| range.first))
    }

    /// Dates `files`, looks them up in the import history and makes the import plan
    /// of the files not imported before at `import_time`, with the sequence numbers
    /// the import would get.
    pub(super) fn plan_at(
        &self,
        settings: &ImportSettings<'_>,
        files: Vec<FoundFile>,
        left_out: Vec<LeftOut>,
        import_time: LocalDateTime,
        names_all: bool,
    ) -> Result<PlannedRun, RunError> {
        let mut checked: Vec<Result<Recognized, FileError>> = Vec::with_capacity(files.len());
        for file in &files {
            checked.push(match self.date(settings.source, file) {
                Ok(dated) => self.recognize(settings, file, dated)?,
                Err(error) => Err(error),
            });
        }
        let mut naming = PlanInputs {
            assets: checked
                .iter()
                .flatten()
                .filter(|file| names_all || file.imported_before.is_none())
                .map(|file| file.dated.asset_file.clone())
                .collect(),
            import_time,
            first_sequence_number: 1,
            reserved: false,
        };
        naming.first_sequence_number =
            self.first_sequence_number(settings, &naming, Reservation::Preview)?;
        let plan = import_plan(&naming, settings);
        // The plan has one entry for each file of `naming.assets`, in the same order.
        let mut planned = plan.files().iter();
        let files = files
            .into_iter()
            .zip(checked)
            .map(|(found, checked)| match checked {
                Ok(file) => RunFile {
                    found,
                    no_capture_time: file.dated.no_capture_time,
                    imported_before: file.imported_before.is_some(),
                    planned: match file.imported_before {
                        Some(target) if !names_all => Ok(FilePlan::ImportedBefore { target }),
                        _ => planned
                            .next()
                            .cloned()
                            .map(FilePlan::Named)
                            .ok_or(FileError::NotPlanned),
                    },
                    recognition: Some(file.recognition),
                },
                Err(error) => RunFile {
                    found,
                    no_capture_time: None,
                    imported_before: false,
                    planned: Err(error),
                    recognition: None,
                },
            })
            .collect();
        Ok(PlannedRun {
            free_space_unknown: Vec::new(),
            files,
            left_out,
            naming,
            recorded: None,
        })
    }
}

/// What the plan decided for one file of a [`PlannedRun`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FilePlan {
    /// Named by the import plan; copied, or found at its target, when the run executes.
    Named(PlannedFile),
    /// The import history holds a verified copy at the file's import destination, the
    /// video destination for a video (IMPORT-013): the file is not named, gets no
    /// sequence number and is not copied (IMPORT-009).
    ImportedBefore {
        /// The target of the most recent recorded copy, relative to the import
        /// destination.
        target: String,
    },
}

impl FilePlan {
    /// The file's entry in the import plan, unless it is imported before.
    #[must_use]
    pub fn named(&self) -> Option<&PlannedFile> {
        match self {
            FilePlan::Named(planned) => Some(planned),
            FilePlan::ImportedBefore { .. } => None,
        }
    }
}
