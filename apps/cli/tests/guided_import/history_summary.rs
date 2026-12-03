// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The summary, the template preview and the input of the guided import for files
//! imported before (CLI-008.13, CLI-027) against the binary on a pseudo-terminal.

use crate::support::guided_card::{Machine, text};
use crate::support::terminal::run_on_terminal_with;

const PRESET_1: &str = "{date:%Y}/{date:%Y-%m-%d}/{name}.{ext}";

/// A machine whose card `EOS_DIGITAL` had `DSCF0001.RAF`, imported by a first run.
fn after_the_first_import() -> Machine {
    let machine = Machine::new();
    machine.remember(&text(&machine.library()), Some(PRESET_1), &[]);
    machine.add_raw("DSCF0001.RAF");
    let first = machine.run(&["", "n"]);
    assert_eq!(first.status.code(), Some(0), "{}", first.errors);
    machine
}

/// spec: CLI-008.13
#[test]
fn the_preview_names_a_file_imported_before_under_the_new_template() {
    let machine = after_the_first_import();
    machine.remember(&text(&machine.library()), None, &[]);

    let run = machine.run(&["1"]);

    assert!(
        run.output.contains(
            "  DCIM/100_FUJI/DSCF0001.RAF -> 2026/2026-10-17/DSCF0001.RAF  (imported before)\n"
        ),
        "{}",
        run.output
    );
}

/// spec: CLI-027.1
#[test]
fn the_summary_counts_new_files_and_files_imported_before() {
    let machine = after_the_first_import();
    machine.add_pictures(&["DSCF0002.RAF"]);

    let run = machine.run(&["q"]);

    assert!(
        run.output
            .contains("EOS_DIGITAL: 2 files (1 new, 1 imported before), "),
        "{}",
        run.output
    );
}

/// spec: CLI-027.2
#[test]
fn nothing_new_offers_no_import() {
    let machine = after_the_first_import();

    let run = machine.run(&[]);

    assert!(run.output.contains("Nothing new.\n"), "{}", run.output);
    assert!(!run.output.contains("[Enter] import"), "{}", run.output);
}

/// spec: CLI-027.3
#[test]
fn a_line_that_is_not_text_is_asked_again() {
    let machine = Machine::new();
    machine.remember(&text(&machine.library()), Some(PRESET_1), &[]);
    machine.add_raw("DSCF0001.RAF");

    let run = run_on_terminal_with(machine.command(), |terminal| {
        terminal.wait_for("[q] quit: ");
        terminal.type_bytes(b"\xff\xfe\n");
        terminal.wait_for("That line is not valid text; please type it again.\n");
        terminal.type_line("q");
    });

    assert_eq!(run.status.code(), Some(0), "{}", run.errors);
}
