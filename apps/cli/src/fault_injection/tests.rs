// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use adapter_free_space::StatvfsFreeSpace;
use adapter_fs::StdFileSystem;
use files::FreeSpace;
use files::testing::{FileSystemUnderTest, TempDir, check_file_system};

use super::{FaultyFileSystem, FreeSpaceScript, ScriptedFreeSpace, parse_fault};

/// Without a fault, the decorator conforms to the port as the file system it wraps.
/// spec: IMPORT-004.14
#[test]
fn conforms_to_the_file_system_port_without_a_fault() {
    let folder = TempDir::new().unwrap();
    let failures = check_file_system(&FileSystemUnderTest {
        file_system: &FaultyFileSystem::new(StdFileSystem::new(), None),
        root: folder.path(),
        crash: None,
        make_symbolic_link: Some(&|link, target| std::os::unix::fs::symlink(target, link)),
    });
    assert!(failures.is_empty(), "{failures:#?}");
}

/// A fault without a file name is refused, so a typo never runs without the fault.
/// spec: CLI-025.4
#[test]
fn refuses_a_fault_without_a_file_name() {
    assert_eq!(
        parse_fault("flip-bit-after-sync"),
        Err("FRAMEHIVE_FAULT: `flip-bit-after-sync` needs a file name".to_owned())
    );
}

/// The reads of a scripted folder answer in turn, the last repeating; other folders
/// pass through.
/// spec: CLI-025.6
#[test]
fn a_free_space_script_answers_in_turn_and_repeats_the_last() {
    let script = FreeSpaceScript::parse("library=10,unknown;other=5").unwrap();
    let space = ScriptedFreeSpace::new(StatvfsFreeSpace::new(), script);
    let folder = TempDir::new().unwrap();
    let library = folder.path().join("library");

    let first = space.free_space(&library).unwrap().available_bytes;
    let second = space.free_space(&library);
    let third = space.free_space(&library);

    assert_eq!(first, 10);
    assert!(second.is_err());
    assert!(third.is_err());
    assert!(space.free_space(folder.path()).unwrap().available_bytes > 10);
}

/// spec: CLI-025.6
#[test]
fn a_free_space_script_refuses_an_unknown_answer() {
    assert_eq!(
        FreeSpaceScript::parse("library=lots"),
        Err("FRAMEHIVE_FREE_SPACE: `lots` is not a number or `unknown`".to_owned())
    );
}
