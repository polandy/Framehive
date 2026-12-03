// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The reasons from the operating system in the errors of the import (CLI-019).

use std::io;
use std::path::PathBuf;

use import::{FileError, FreeSpaceUnknown, LeftOutReason};

/// EISDIR, which is 21 on Linux and macOS.
fn is_a_directory() -> io::Error {
    io::Error::from_raw_os_error(21)
}

/// spec: CLI-019.4
#[test]
fn the_errors_of_the_import_have_no_error_number() {
    let unknown = FreeSpaceUnknown {
        destination: PathBuf::from("library"),
        error: is_a_directory(),
    };
    let unreadable = FileError::CannotBeRead {
        error: is_a_directory(),
    };

    let texts = [unknown.to_string(), unreadable.to_string()];

    assert_eq!(
        texts,
        [
            "cannot tell the free space at library: is a directory",
            "cannot be read: is a directory",
        ]
    );
    assert_eq!(
        LeftOutReason::CannotBeRead("is a directory".to_owned()).to_string(),
        "cannot be read: is a directory"
    );
}
