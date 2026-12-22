// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Job groups in the guided import (CLI-031) against the binary on a pseudo-terminal.

use crate::support::guided_card::{Machine, text};
use crate::support::{photo_taken_at, picture};

const BY_JOB: &str = "{job}/{name}.{ext}";
const PRESET_1: &str = "{date:%Y}/{date:%Y-%m-%d}/{name}.{ext}";

/// A machine with the card `EOS_DIGITAL`, a remembered library and `template`, and
/// `DSCF0001.JPG` captured on 2026-10-17 and `DSCF0002.JPG` on 2026-10-19: two job
/// groups at the default job gap.
fn two_groups(template: Option<&str>) -> Machine {
    let machine = Machine::new();
    machine.remember(&text(&machine.library()), template, &[]);
    machine.add_to_card("DCIM/100_FUJI/DSCF0001.JPG", &picture("DSCF0001.JPG"));
    let mut second = photo_taken_at("2026:10:19 09:00:00");
    second.extend(b"DSCF0002.JPG");
    machine.add_to_card("DCIM/100_FUJI/DSCF0002.JPG", &second);
    machine
}

/// spec: CLI-031.12
#[test]
fn g_asks_for_the_job_code_of_each_group_and_each_group_is_imported() {
    let machine = two_groups(Some(PRESET_1));

    let run = machine.run(&["g", "Wedding", "", "", "n"]);

    let output = &run.output;
    assert!(
        output.contains("  group 1  2026-10-17 14:05 – 14:05   1 files   job code  (none)\n"),
        "{output}"
    );
    assert!(
        output.contains("[l] list  [g] group job codes  [t] template"),
        "{output}"
    );
    assert!(output.contains("[none]: "), "{output}");
    assert!(output.contains("[Wedding]: "), "{output}");
    assert!(
        output.contains("EOS_DIGITAL, group 1 of 2 (Wedding):\n"),
        "{output}"
    );
    assert!(
        output.contains("EOS_DIGITAL, group 2 of 2 (Wedding):\n"),
        "{output}"
    );
    let library = machine.library();
    assert!(library.join("2026/2026-10-17/DSCF0001.JPG").is_file());
    assert!(library.join("2026/2026-10-19/DSCF0002.JPG").is_file());
}

/// spec: CLI-031.13
#[test]
fn the_template_preview_lists_the_first_file_of_each_group_with_its_job_code() {
    let machine = two_groups(None);

    let run = machine.run(&[BY_JOB, "", "Wedding", "Portraits", "t", BY_JOB, "", "", "n"]);

    let output = &run.output;
    assert!(
        output.contains(
            "Preview with the first file of each of the first 2 job groups of EOS_DIGITAL:\n\
             \x20 DCIM/100_FUJI/DSCF0001.JPG -> Wedding/DSCF0001.JPG\n\
             \x20 DCIM/100_FUJI/DSCF0002.JPG -> Portraits/DSCF0002.JPG\n"
        ),
        "{output}"
    );
    let library = machine.library();
    assert!(library.join("Wedding/DSCF0001.JPG").is_file());
    assert!(library.join("Portraits/DSCF0002.JPG").is_file());
}
