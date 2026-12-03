// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! A card file name with control characters cannot forge a line of the guided import
//! (CLI-024.5), against the binary on a pseudo-terminal.

use crate::support::guided_card::{Machine, text};

/// spec: CLI-024.5
#[test]
fn the_preview_prints_a_crafted_name_escaped() {
    let machine = Machine::new();
    machine.remember(&text(&machine.library()), None, &[]);
    machine.add_raw("DSCF0001.RAF");
    machine.add_raw("A\u{1b}[2J\nB0001.RAF");

    let run = machine.run(&["3", "n"]);

    assert!(
        run.output
            .contains("DCIM/100_FUJI/A\\u001b[2J\\nB0001.RAF -> "),
        "{}",
        run.output
    );
    assert!(!run.output.contains("A\u{1b}[2J"), "{}", run.output);
}
