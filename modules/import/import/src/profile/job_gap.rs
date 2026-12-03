// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The job gap of a profile, `job_gap_minutes` (IMPORT-024).

use config::{ConfigError, ConfigFile};

use crate::job_detection::{DEFAULT_JOB_GAP_MINUTES, MAX_JOB_GAP_MINUTES};
use crate::profile_file_type::{JOB_GAP_KEY, JOB_GAP_VERSION};

/// The job gap, which profiles before version 4 do not know (IMPORT-024).
pub(super) fn job_gap_minutes(config: &ConfigFile) -> Result<u32, ConfigError> {
    let Some(minutes) = config.values().whole_number(JOB_GAP_KEY.name()) else {
        return Ok(DEFAULT_JOB_GAP_MINUTES);
    };
    let name = JOB_GAP_KEY.name();
    if config.schema_version() < JOB_GAP_VERSION {
        return Err(config.error_at(
            minutes.position,
            format!("{name} needs schema_version {JOB_GAP_VERSION}"),
        ));
    }
    match u32::try_from(minutes.value) {
        Ok(whole) if whole <= MAX_JOB_GAP_MINUTES => Ok(whole),
        _ => Err(config.error_at(
            minutes.position,
            format!("{name} must be a whole number from 0 to {MAX_JOB_GAP_MINUTES}"),
        )),
    }
}
