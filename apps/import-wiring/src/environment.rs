// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the apps take from the process: environment variable names, exit codes and the
//! home folder.

use std::ffi::OsStr;
use std::path::PathBuf;

/// The home folder.
pub const HOME: &str = "HOME";
/// The base of the state folder (CLI-004).
pub const XDG_STATE_HOME: &str = "XDG_STATE_HOME";
/// The base of the configuration folder (CLI-010).
pub const XDG_CONFIG_HOME: &str = "XDG_CONFIG_HOME";
/// The base of the home trash (CLI-018).
pub const XDG_DATA_HOME: &str = "XDG_DATA_HOME";
/// When set, the verdict is not drawn in color.
pub const NO_COLOR: &str = "NO_COLOR";
/// The mount table to read instead of `/proc/self/mountinfo` (ADR 0050).
pub const MOUNTINFO: &str = "FRAMEHIVE_MOUNTINFO";
/// The folders whose mounts are cards (ADR 0050).
pub const MEDIA_FOLDERS: &str = "FRAMEHIVE_MEDIA_FOLDERS";
/// The fault a build with the feature `fault-injection` injects (ADR 0048).
pub const FAULT: &str = "FRAMEHIVE_FAULT";
/// The free space script of a build with the feature `fault-injection` (ADR 0048).
pub const FREE_SPACE: &str = "FRAMEHIVE_FREE_SPACE";

/// The exit code when the import ran and a file failed or a folder could not be read
/// (CLI-001).
pub const FILES_FAILED: u8 = 1;
/// The exit code when the import did not start (CLI-001).
pub const NOT_STARTED: u8 = 2;

/// The home folder of this process: `HOME`, when it is an absolute path.
#[must_use]
pub fn home_folder() -> Option<PathBuf> {
    home_folder_from(std::env::var_os(HOME).as_deref())
}

/// The home folder that the value of `HOME` names, when it is an absolute path.
#[must_use]
pub fn home_folder_from(home: Option<&OsStr>) -> Option<PathBuf> {
    home.map(PathBuf::from).filter(|home| home.is_absolute())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_absolute_home_is_the_home_folder() {
        assert_eq!(
            home_folder_from(Some(OsStr::new("/home/anna"))),
            Some(PathBuf::from("/home/anna"))
        );
    }

    #[test]
    fn a_relative_or_missing_home_is_no_home_folder() {
        assert_eq!(home_folder_from(Some(OsStr::new("anna"))), None);
        assert_eq!(home_folder_from(Some(OsStr::new(""))), None);
        assert_eq!(home_folder_from(None), None);
    }
}
