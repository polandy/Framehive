// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The `import` module of Framehive: business logic, use cases and ViewModels
//! (architecture §4.1). Its views live in `import-ui`. See `README.md`.

#![forbid(unsafe_code)]

mod backup;
mod configuration;
mod conflicts;
mod destinations;
mod dry_run;
mod free_space;
mod job;
mod job_code;
mod job_detection;
mod metadata_values;
mod plan;
mod profile;
mod profile_file_type;
mod readiness;
mod recent_job_codes;
mod report;
mod reserved_names;
mod roles;
mod run;
mod scan;
mod sequence;
mod source_guard;
mod view_model;

use kernel::{ModuleId, ModuleIdError};

pub use backup::{
    BackupCounts, BackupDestinationError, BackupDestinationProblem, BackupError, BackupOutcome,
    BackupReport, check_against_video_destination, check_backup_destinations,
};
pub use configuration::{
    CONFIGURATION, CONFIGURATION_FILE_NAME, CONFIGURATION_SCHEMA_ID, Configuration,
    DEFAULT_MINIMUM_VERIFIED_LOCATIONS, configuration_json_schema,
};
pub use conflicts::{
    ConflictError, ConflictOutcome, ConflictPolicy, TargetRequest, TargetResolver,
};
pub use destinations::{
    DestinationNotCreated, DestinationNotWritable, VideoDestinationError, VideoDestinationProblem,
    check_video_destination,
};
pub use dry_run::DryRunMemory;
pub use free_space::{
    FreeSpaceCheck, FreeSpaceUnknown, NotEnoughSpace, SharedFileSystem, SpaceShortage,
};
pub use job::{
    ImportJob, ImportJobEnd, ImportJobReports, ImportJobSettings, ImportPorts, OwnSource,
};
pub use job_code::{
    JobCode, JobCodeError, MAX_JOB_CODE_CHARACTERS, MissingJobCode, require_job_code,
    require_video_job_code,
};
pub use job_detection::{
    DEFAULT_JOB_GAP_MINUTES, MAX_JOB_GAP_MINUTES, detect_job_indices, detect_jobs,
};
pub use metadata_values::{ImportMetadata, Keyword, KeywordError, MetadataKeys};
pub use plan::{AssetFile, ImportPlan, PlannedFile};
pub use profile::ImportProfile;
pub use profile_file_type::{
    DEFAULT_NAME_TEMPLATE, IMPORT_PROFILE, IMPORT_PROFILE_SCHEMA_ID, IMPORT_PROFILE_V1,
    IMPORT_PROFILE_V1_SCHEMA_ID, IMPORT_PROFILE_V2, IMPORT_PROFILE_V2_SCHEMA_ID, IMPORT_PROFILE_V3,
    IMPORT_PROFILE_V3_SCHEMA_ID, import_profile_json_schema, import_profile_v1_json_schema,
    import_profile_v2_json_schema, import_profile_v3_json_schema,
};
pub use readiness::{CAMERA_FORMAT_READINESS_NOTE, FormatBlocker, FormatReadiness, FormatVerdict};
pub use recent_job_codes::{MAX_RECENT_JOB_CODES, RecentJobCodes};
pub use report::{
    CarriedSidecar, ExistingValue, ExistingValueResult, FileError, FileOutcome, FileReport,
    ImportSummary, NoProgress, ProgressSink, RunError, SidecarField,
};
pub use reserved_names::ReservedTargetNames;
pub use run::{FilePlan, ImportRun, ImportSettings, JobGroup, PlannedRun, RunFile};
pub use scan::{
    FoundFile, LeftOut, LeftOutReason, ScanError, SourceScan, SourceSidecar, scan_camera,
    scan_folder, scan_source,
};
// The field types of `AssetFile`, so a view can build one without its own `domain` dependency.
pub use domain::{AssetFileRole, LocalDateTime};
pub use sequence::{MixedSequenceKinds, SessionSequence};
pub use source_guard::{DEFAULT_SOURCE_STALL_LIMIT, SourceGuard};
pub use view_model::{
    BackupAnswer, DestinationProgress, GapChoice, GroupView, JobCodeChoice, JobCodeChoiceError,
    JobProgress, JobRequest, ListedFiles, LogLine, OverviewEntry, OverviewModel, PREVIEW_JOB_CODE,
    PlanRow, PlanSummary, QueuedJob, RejectedTemplate, SourceRelease, StartError, TEMPLATE_PRESETS,
    TemplateChoice, WaitReason, pair_assets, preset_text, start_group_jobs,
};

/// Stable, unique id of this module (architecture §4.2).
pub const MODULE_ID: &str = "import";

/// Returns [`MODULE_ID`] as a validated [`ModuleId`].
///
/// # Errors
///
/// Returns a [`ModuleIdError`] if [`MODULE_ID`] is not a valid module id; the
/// conformance test rules that out.
pub fn module_id() -> Result<ModuleId, ModuleIdError> {
    ModuleId::new(MODULE_ID)
}
