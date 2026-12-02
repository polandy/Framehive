// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The reasons from the operating system in the errors of the import (CLI-019).

use std::io;
use std::path::PathBuf;

use import::{FileError, FreeSpaceUnknown, LeftOutReason};

/// "File name too long" on Linux and macOS.
fn name_too_long() -> io::Error {
    io::Error::from_raw_os_error(36)
}

/// spec: CLI-019.4
#[test]
fn the_errors_of_the_import_have_no_error_number() {
    let unknown = FreeSpaceUnknown {
        destination: PathBuf::from("library"),
        error: name_too_long(),
    };
    let unreadable = FileError::CannotBeRead {
        error: name_too_long(),
    };

    let texts = [unknown.to_string(), unreadable.to_string()];

    assert_eq!(
        texts,
        [
            "cannot tell the free space at library: file name too long",
            "cannot be read: file name too long",
        ]
    );
    assert_eq!(
        LeftOutReason::CannotBeRead("file name too long".to_owned()).to_string(),
        "cannot be read: file name too long"
    );
}
