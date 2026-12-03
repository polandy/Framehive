// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! `framehive library` notes for folders without assets and assets without a RAW
//! (CLI-028).

#![allow(clippy::unwrap_used, reason = "test helpers may panic on bad fixtures")]

mod support;

use std::fs;

use support::{Folders, lines, stderr, stdout};

fn library(folders: &Folders, arguments: &[&str]) -> std::process::Output {
    folders.framehive(&[&["library"], arguments].concat())
}

/// spec: CLI-028.2
#[test]
fn a_folder_with_only_subfolders_says_so() {
    let folders = Folders::new();
    fs::create_dir(folders.source().join("one")).unwrap();
    fs::create_dir(folders.source().join("two")).unwrap();

    let output = library(
        &folders,
        &["remove-raws", &folders.source().display().to_string()],
    );

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        lines(&output).contains(
            &"No assets in this folder itself; 2 subfolders were not looked at.".to_owned()
        ),
        "{}",
        stdout(&output)
    );
}

/// spec: CLI-028.3
#[test]
fn keep_raw_on_a_jpeg_without_a_raw_warns() {
    let folders = Folders::new();
    folders.add("A.JPG", b"jpeg");

    let output = library(
        &folders,
        &[
            "keep-raw",
            &folders.source().join("A.JPG").display().to_string(),
        ],
    );

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        format!("Keep RAW on: {}/A\n", folders.source().display())
    );
    assert_eq!(
        stderr(&output),
        format!(
            "warning: {}/A has no RAW; the mark has no effect yet\n",
            folders.source().display()
        )
    );
}
