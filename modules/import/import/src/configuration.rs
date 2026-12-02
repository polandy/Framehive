// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! `config.yaml` in the configuration folder, the file type `configuration`
//! (IMPORT-019, ADR 0040 §2). For now it holds only the `metadata` the import writes,
//! so the import module owns its description.

use config::{ConfigError, ConfigFile, DefaultValue, FileType, Key, YamlParser};

use crate::metadata_values::{METADATA_KEY, MetadataKeys};

/// The name of the file in the configuration folder.
pub const CONFIGURATION_FILE_NAME: &str = "config.yaml";

/// The `$id` of the published JSON Schema, `schemas/configuration-v1.json`.
pub const CONFIGURATION_SCHEMA_ID: &str =
    "https://polandy.github.io/framehive/schemas/configuration-v1.json";

/// The locations every file must be verified in before the format verdict is OK, when
/// `config.yaml` does not say (IMPORT-008).
pub const DEFAULT_MINIMUM_VERIFIED_LOCATIONS: usize = 2;

/// The fewest and the most locations `minimum_verified_locations` may name.
const MINIMUM_VERIFIED_LOCATIONS_RANGE: std::ops::RangeInclusive<i64> = 1..=10;

const MINIMUM_VERIFIED_LOCATIONS_KEY: Key = Key::whole_number(
    "minimum_verified_locations",
    "Locations every file must be verified in before the format verdict is OK (IMPORT-008)",
)
.with_default(DefaultValue::WholeNumber(2));

/// The file type `configuration`, version 1.
pub const CONFIGURATION: FileType = FileType::new(
    "configuration",
    1,
    &[METADATA_KEY, MINIMUM_VERIFIED_LOCATIONS_KEY],
);

/// The JSON Schema of [`CONFIGURATION`], as published in
/// `schemas/configuration-v1.json`.
#[must_use]
pub fn configuration_json_schema() -> String {
    config::json_schema(&CONFIGURATION, CONFIGURATION_SCHEMA_ID)
}

/// The settings of `config.yaml`; a missing file sets nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Configuration {
    /// The `metadata` keys the file sets.
    pub metadata: MetadataKeys,
    /// The locations every file must be verified in before the format verdict is OK.
    pub minimum_verified_locations: usize,
}

impl Default for Configuration {
    fn default() -> Self {
        Configuration {
            metadata: MetadataKeys::default(),
            minimum_verified_locations: DEFAULT_MINIMUM_VERIFIED_LOCATIONS,
        }
    }
}

impl Configuration {
    /// Reads `config.yaml` named `file` from `text`. Reading is pure: `file` is used
    /// only in messages.
    ///
    /// # Errors
    ///
    /// The first error of CORE-006, else the first invalid keyword, at its value.
    pub fn read(parser: &dyn YamlParser, file: &str, text: &str) -> Result<Self, ConfigError> {
        let config = config::read(parser, &CONFIGURATION, file, text)?;
        Ok(Configuration {
            metadata: MetadataKeys::from_config(&config)?,
            minimum_verified_locations: minimum_verified_locations(&config)?,
        })
    }
}

/// The `minimum_verified_locations`, or its default.
fn minimum_verified_locations(config: &ConfigFile) -> Result<usize, ConfigError> {
    let Some(locations) = config
        .values()
        .whole_number(MINIMUM_VERIFIED_LOCATIONS_KEY.name())
    else {
        return Ok(DEFAULT_MINIMUM_VERIFIED_LOCATIONS);
    };
    match usize::try_from(locations.value) {
        Ok(whole) if MINIMUM_VERIFIED_LOCATIONS_RANGE.contains(&locations.value) => Ok(whole),
        _ => Err(config.error_at(
            locations.position,
            format!(
                "expected a whole number of locations from 1 to 10, found {}",
                locations.value
            ),
        )),
    }
}
