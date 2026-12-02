// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! A source file name with control characters cannot forge a line of the report of
//! `framehive import` (CLI-024.5).

#![allow(clippy::unwrap_used, reason = "test helpers may panic on bad fixtures")]

mod support;

use metadata::testing::raf;
use support::{Folders, photo, stdout};

const CRAFTED: &str = "DCIM/a\u{1b}[2J\ncopied  forged\u{85}.RAF";
const ESCAPED: &str = "DCIM/a\\u001b[2J\\ncopied  forged\\u0085.RAF";

fn lines_name_only_the_escaped_file(text: &str) {
    assert!(text.contains(ESCAPED), "{text}");
    assert!(
        !text.contains('\u{1b}') && !text.contains('\u{85}'),
        "{text}"
    );
    assert!(
        !text.lines().any(|line| line.starts_with("copied  forged")),
        "{text}"
    );
}

/// spec: CLI-024.5
#[test]
fn a_dry_run_prints_the_name_escaped() {
    let folders = Folders::new();
    folders.add(CRAFTED, &raf(&photo()));

    let output = folders.import(&["--dry-run"]);

    lines_name_only_the_escaped_file(&stdout(&output));
}

/// spec: CLI-024.5
#[test]
fn an_import_prints_the_name_escaped() {
    let folders = Folders::new();
    folders.add(CRAFTED, &raf(&photo()));

    let output = folders.import(&[]);

    lines_name_only_the_escaped_file(&stdout(&output));
}

/// spec: CLI-024.5
#[test]
fn a_duplicate_prints_both_names_escaped() {
    let folders = Folders::new();
    folders.add(CRAFTED, &raf(&photo()));
    folders.add("DCIM/b\u{1b}c.RAF", &raf(&photo()));

    let output = folders.import(&["--dry-run"]);

    let text = stdout(&output);
    assert!(text.contains("DCIM/b\\u001bc.RAF"), "{text}");
    assert!(!text.contains('\u{1b}'), "{text}");
}
