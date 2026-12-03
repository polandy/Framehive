// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Files a failed copy could not remove are reported (IMPORT-004), against
//! `MemoryFileSystem`.

#![allow(clippy::unwrap_used, reason = "test helpers may panic on bad fixtures")]

mod run_support;

use std::path::Path;

use files::testing::Fault;
use run_support::{import, source_with};

const TARGET: &str = "/library/2026-10-17/a.jpg";
const PART: &str = "/library/2026-10-17/a.jpg.part";

/// spec: IMPORT-004.16
#[test]
fn a_part_file_that_cannot_be_removed_is_reported() {
    let file_system = source_with(&["a.jpg"]);
    file_system.inject_fault(Path::new(TARGET), Fault::RenameFails);
    file_system.inject_fault(Path::new(PART), Fault::RemoveFails);

    let summary = import(&file_system);

    assert_eq!(summary.left_behind, [Path::new(PART)]);
}

/// spec: IMPORT-004.16
#[test]
fn a_clean_failure_leaves_nothing_behind() {
    let file_system = source_with(&["a.jpg"]);
    file_system.inject_fault(Path::new(TARGET), Fault::RenameFails);

    let summary = import(&file_system);

    assert!(summary.left_behind.is_empty());
}
