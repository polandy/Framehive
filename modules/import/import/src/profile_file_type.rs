// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The file type `import-profile`: its keys, versions and JSON Schemas (IMPORT-011,
//! IMPORT-019).

use config::{DefaultValue, FileType, Key};

use crate::metadata_values::METADATA_KEY;

/// The name template of a profile that does not name one (IMPORT-011).
pub const DEFAULT_NAME_TEMPLATE: &str = "{date:%Y}/{date:%Y-%m-%d}/{name}.{ext}";

/// The `$id` of the published JSON Schema, `schemas/import-profile-v4.json`.
pub const IMPORT_PROFILE_SCHEMA_ID: &str =
    "https://polandy.github.io/framehive/schemas/import-profile-v4.json";

/// The `$id` of the JSON Schema of version 3, `schemas/import-profile-v3.json`, which
/// stays published for the profiles that name it.
pub const IMPORT_PROFILE_V3_SCHEMA_ID: &str =
    "https://polandy.github.io/framehive/schemas/import-profile-v3.json";

/// The `$id` of the JSON Schema of version 2, `schemas/import-profile-v2.json`, which
/// stays published for the profiles that name it.
pub const IMPORT_PROFILE_V2_SCHEMA_ID: &str =
    "https://polandy.github.io/framehive/schemas/import-profile-v2.json";

/// The `$id` of the JSON Schema of version 1, `schemas/import-profile-v1.json`, which
/// stays published for the profiles that name it.
pub const IMPORT_PROFILE_V1_SCHEMA_ID: &str =
    "https://polandy.github.io/framehive/schemas/import-profile-v1.json";

/// The version that brought the key `metadata` (IMPORT-019).
pub(crate) const METADATA_VERSION: u32 = 2;

/// The version that brought the key `source_stall_limit_seconds` (IMPORT-022).
pub(crate) const STALL_LIMIT_VERSION: u32 = 3;

/// The key of the stall limit of a source (IMPORT-022).
pub(crate) const STALL_LIMIT_KEY: Key = Key::whole_number(
    "source_stall_limit_seconds",
    "Seconds a source may take to answer one call before its file fails (IMPORT-022)",
)
.with_default(DefaultValue::WholeNumber(30));

/// The version that brought the key `job_gap_minutes` (IMPORT-024).
pub(crate) const JOB_GAP_VERSION: u32 = 4;

/// The key of the job gap (IMPORT-024).
pub(crate) const JOB_GAP_KEY: Key = Key::whole_number(
    "job_gap_minutes",
    "Minutes between two assets that start a new job group; 0 turns job detection off",
)
.with_range(0, 10_080)
.with_default(DefaultValue::WholeNumber(240));

const ADD_SUFFIX: &str = "add_suffix";
pub(crate) const SKIP: &str = "skip";
pub(crate) const FAIL: &str = "fail";

const NAMING_KEYS: &[Key] = &[
    Key::text("template", "Name template (IMPORT-001)")
        .with_default(DefaultValue::Text(DEFAULT_NAME_TEMPLATE)),
    Key::text(
        "video_template",
        "Name template for videos (IMPORT-018); left out, videos use the name template",
    ),
    Key::choice(
        "on_conflict",
        "Conflict policy (IMPORT-003): add_suffix, skip or fail",
        &[ADD_SUFFIX, SKIP, FAIL],
    )
    .with_default(DefaultValue::Text(ADD_SUFFIX)),
];

const BACKUP_KEYS: &[Key] = &[
    Key::list_of_text(
        "destinations",
        "Backup destinations (IMPORT-007), in this order",
    ),
    Key::list_of_text(
        "video_destinations",
        "Backup destinations for videos (IMPORT-013), in this order; \
         left out, videos go to the backup destinations",
    ),
];

const VIDEO_DESTINATION_KEY: Key = Key::text(
    "video_destination",
    "Folder to import videos into (IMPORT-013); left out, videos go to the destination given on the command line",
);
const NAMING_KEY: Key = Key::mapping("naming", "How imported files are named", NAMING_KEYS);
const JOB_CODES_KEY: Key = Key::list_of_text(
    "job_codes",
    "Job codes of the profile (IMPORT-006), the one to use first",
);
const BACKUP_KEY: Key = Key::mapping("backup", "Backup copies of the import", BACKUP_KEYS);

/// The file type `import-profile`, version 4 (IMPORT-011, "Behaviour"); files of
/// versions 1 to 3 are read too, without the keys their version does not know.
pub const IMPORT_PROFILE: FileType = FileType::new(
    "import-profile",
    JOB_GAP_VERSION,
    &[
        VIDEO_DESTINATION_KEY,
        NAMING_KEY,
        JOB_CODES_KEY,
        BACKUP_KEY,
        METADATA_KEY,
        STALL_LIMIT_KEY,
        JOB_GAP_KEY,
    ],
);

/// The file type `import-profile` as version 3 described it, for its JSON Schema.
pub const IMPORT_PROFILE_V3: FileType = FileType::new(
    "import-profile",
    STALL_LIMIT_VERSION,
    &[
        VIDEO_DESTINATION_KEY,
        NAMING_KEY,
        JOB_CODES_KEY,
        BACKUP_KEY,
        METADATA_KEY,
        STALL_LIMIT_KEY,
    ],
);

/// The file type `import-profile` as version 2 described it, for its JSON Schema.
pub const IMPORT_PROFILE_V2: FileType = FileType::new(
    "import-profile",
    METADATA_VERSION,
    &[
        VIDEO_DESTINATION_KEY,
        NAMING_KEY,
        JOB_CODES_KEY,
        BACKUP_KEY,
        METADATA_KEY,
    ],
);

/// The file type `import-profile` as version 1 described it, for its JSON Schema.
pub const IMPORT_PROFILE_V1: FileType = FileType::new(
    "import-profile",
    1,
    &[VIDEO_DESTINATION_KEY, NAMING_KEY, JOB_CODES_KEY, BACKUP_KEY],
);

/// The JSON Schema of [`IMPORT_PROFILE`], as published in
/// `schemas/import-profile-v4.json`.
#[must_use]
pub fn import_profile_json_schema() -> String {
    config::json_schema(&IMPORT_PROFILE, IMPORT_PROFILE_SCHEMA_ID)
}

/// The JSON Schema of [`IMPORT_PROFILE_V3`], as published in
/// `schemas/import-profile-v3.json`.
#[must_use]
pub fn import_profile_v3_json_schema() -> String {
    config::json_schema(&IMPORT_PROFILE_V3, IMPORT_PROFILE_V3_SCHEMA_ID)
}

/// The JSON Schema of [`IMPORT_PROFILE_V2`], as published in
/// `schemas/import-profile-v2.json`.
#[must_use]
pub fn import_profile_v2_json_schema() -> String {
    config::json_schema(&IMPORT_PROFILE_V2, IMPORT_PROFILE_V2_SCHEMA_ID)
}

/// The JSON Schema of [`IMPORT_PROFILE_V1`], as published in
/// `schemas/import-profile-v1.json`.
#[must_use]
pub fn import_profile_v1_json_schema() -> String {
    config::json_schema(&IMPORT_PROFILE_V1, IMPORT_PROFILE_V1_SCHEMA_ID)
}
