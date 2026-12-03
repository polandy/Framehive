// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The messages of the warnings about a destination: two short lines, the statement and
//! then the indented folder with the home folder written as `~` (CLI-029).

use std::path::Path;

use files::PlainReason;
use import::FreeSpaceUnknown;

use crate::shown;

/// `cannot tell the free space: <reason>`, then the destination.
pub(crate) fn unknown_free_space(
    unknown: &FreeSpaceUnknown,
    shown_as: &Path,
    home: Option<&Path>,
) -> String {
    format!(
        "cannot tell the free space: {}\n  {}",
        PlainReason(&unknown.error),
        shown::path_in_home(shown_as, home)
    )
}

/// The statement about a backup on the disk of another destination, then the backup.
pub(crate) fn same_disk(backup: &Path, home: Option<&Path>) -> String {
    format!(
        "backup on the same disk as another destination; it does not protect against losing that disk\n  {}",
        shown::path_in_home(backup, home)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// spec: CLI-029.1
    #[test]
    fn a_warning_is_a_statement_and_the_indented_folder() {
        let home = Some(Path::new("/home/ada"));

        assert_eq!(
            same_disk(Path::new("/home/ada/Backup"), home),
            "backup on the same disk as another destination; it does not protect against losing that disk\n  ~/Backup"
        );
    }
}
