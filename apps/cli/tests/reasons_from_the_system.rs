// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The reasons of the operating system in plain words (CLI-019), in runs of the binary.

#![allow(clippy::unwrap_used, reason = "test helpers may panic on bad fixtures")]

mod support;

use std::fs;
use std::os::unix::fs::PermissionsExt;

use support::{Folders, stderr};

/// spec: CLI-019.2
#[test]
fn common_reasons_have_fixed_words() {
    let folders = Folders::new();
    folders.add_raf();
    let file = folders.root.path().join("file");
    fs::write(&file, b"not a folder").unwrap();
    let nested = file.join("library");
    let config = folders.configuration_folder().join("config.yaml");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    fs::write(&config, "schema_version: 1\n").unwrap();
    let missing = folders.source().join("missing");

    let not_a_folder = folders.import_into(&nested, &[]);
    fs::set_permissions(&config, fs::Permissions::from_mode(0o000)).unwrap();
    let denied = folders.framehive(&["import", "source", "--destination", "library"]);
    let absent = folders.framehive(&["library", "remove-raws", &missing.display().to_string()]);

    assert!(
        stderr(&not_a_folder).ends_with(": a part of the path is not a folder\n"),
        "{}",
        stderr(&not_a_folder)
    );
    assert!(
        stderr(&denied).ends_with(": permission denied\n"),
        "{}",
        stderr(&denied)
    );
    assert!(
        stderr(&absent).ends_with(": it does not exist\n"),
        "{}",
        stderr(&absent)
    );
}

/// spec: CLI-019.3
#[test]
fn any_other_reason_loses_its_error_number() {
    let folders = Folders::new();
    folders.add_raf();
    // 17 levels of the longest file name exceed the 4096 bytes of a path.
    let too_long = (0..17).fold(folders.destination(), |path, _| path.join("d".repeat(255)));

    let output = folders.import_into(&too_long, &[]);

    let errors = stderr(&output);
    let error = errors
        .lines()
        .find(|line| line.starts_with("error: "))
        .unwrap();
    assert!(error.ends_with(": file name too long"), "{errors}");
    assert!(!error.contains("os error"), "{errors}");
}

/// spec: CLI-019.4
#[test]
fn the_report_of_the_import_has_no_error_number() {
    let folders = Folders::new();
    folders.add_raf();
    let locked = folders.source().join("locked");
    fs::create_dir(&locked).unwrap();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();

    let output = folders.import_into(&folders.destination(), &[]);

    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
    let errors = stderr(&output);
    let text = format!("{}{errors}", String::from_utf8_lossy(&output.stdout));
    assert!(text.contains("cannot be read: permission denied"), "{text}");
    assert!(!text.contains("os error"), "{text}");
}
