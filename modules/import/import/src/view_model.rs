// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The application service of the import (ADR 0055): the interaction-independent state of
//! the guided import as plain structs, so a terminal or a window only shows it and calls
//! its actions (architecture §4.1). The ViewModels do no I/O; the ports stay injected.

mod backups;
mod job_code_choice;
mod plan_summary;
mod template_choice;

pub use backups::BackupAnswer;
pub use job_code_choice::{JobCodeChoice, JobCodeChoiceError};
pub use plan_summary::PlanSummary;
pub use template_choice::{
    PREVIEW_JOB_CODE, RejectedTemplate, TEMPLATE_PRESETS, TemplateChoice, preset_text,
};
