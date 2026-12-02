// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The free space of the destinations in the guided import (CLI-011), on a
//! pseudo-terminal, against the binary built with the fault-injection point, which
//! scripts the free space of a folder (ADR 0048).

#![cfg(all(target_os = "linux", feature = "fault-injection"))]
#![allow(clippy::unwrap_used, reason = "test helpers may panic on bad fixtures")]

mod support;

use std::fs;

use metadata::testing::raf;
use support::guided_card::{Machine, text};
use support::picture;
use support::terminal::{Transcript, run_on_terminal};

const PRESET_1: &str = "{date:%Y}/{date:%Y-%m-%d}/{name}.{ext}";
const TARGET: &str = "2026/2026-10-17/DSCF0001.RAF";

/// A machine with `DSCF0001.RAF` of 2.5 MB on the card and the library remembered.
fn machine_with_a_large_raf() -> Machine {
    let machine = Machine::new();
    machine.remember(&text(&machine.library()), Some(PRESET_1), &[]);
    let mut content = raf(&picture("DSCF0001.RAF"));
    content.resize(2_500_000, 0);
    machine.add_to_card("DCIM/100_FUJI/DSCF0001.RAF", &content);
    machine
}

fn run_with_free_space(machine: &Machine, script: &str, steps: &[&str]) -> Transcript {
    let mut command = machine.command();
    command.env("FRAMEHIVE_FREE_SPACE", script);
    run_on_terminal(command, steps)
}

fn shortage(machine: &Machine) -> String {
    format!(
        "Not enough space at {}: needs 2.5 MB, 1.0 MB free; type d or b to change a folder.\n",
        text(&machine.library())
    )
}

fn warnings(run: &Transcript, folder: &str) -> usize {
    let start = format!("warning: cannot tell the free space at {folder}: ");
    run.errors
        .lines()
        .filter(|line| line.starts_with(&start))
        .count()
}

/// spec: CLI-011.5
#[test]
fn a_short_destination_keeps_enter_from_starting() {
    let machine = machine_with_a_large_raf();

    let run = run_with_free_space(&machine, "library=1000000", &["", "q"]);

    assert!(run.output.contains(&shortage(&machine)), "{}", run.output);
    assert!(!machine.library().join(TARGET).exists());
    assert!(!machine.library().exists());
}

/// spec: CLI-011.6
#[test]
fn changing_the_destination_checks_again() {
    let machine = machine_with_a_large_raf();
    let archive = machine.root().join("archive");

    let run = run_with_free_space(
        &machine,
        "library=1000000;archive=10000000",
        &["d", &text(&archive), "", "n"],
    );

    let changed = run
        .output
        .find(&format!("  to        {}\n", text(&archive)))
        .unwrap_or_else(|| panic!("{}", run.output));
    assert!(
        !run.output[changed..].contains("Not enough space"),
        "{}",
        run.output
    );
    assert!(archive.join(TARGET).is_file(), "{}", run.output);
}

/// spec: CLI-011.7
#[test]
fn unknown_free_space_warns_and_the_file_is_copied() {
    let machine = machine_with_a_large_raf();

    let run = run_with_free_space(&machine, "library=unknown", &["", "n"]);

    assert_eq!(
        warnings(&run, &text(&machine.library())),
        1,
        "{}",
        run.errors
    );
    assert!(machine.library().join(TARGET).is_file(), "{}", run.output);
}

/// spec: CLI-011.10
#[test]
fn unknown_free_space_found_when_the_job_starts_warns_after_the_import() {
    let machine = machine_with_a_large_raf();

    let run = run_with_free_space(&machine, "library=10000000,unknown", &["", "n"]);

    assert_eq!(
        warnings(&run, &text(&machine.library())),
        1,
        "{}",
        run.errors
    );
    assert!(machine.library().join(TARGET).is_file(), "{}", run.output);
    assert!(fs::metadata(machine.library().join(TARGET)).is_ok());
}
