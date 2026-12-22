// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Job groups in the guided import (CLI-031): the summary lines, the prompts, the
//! preview and the import of each group as its own job.

use std::path::Path;

use super::support::{Harness, OCTOBER_17, OCTOBER_19, PICTURES, PRESET_1, Step};

const BY_JOB: &str = "{job}/{name}.{ext}";

/// A harness with the card `EOS_DIGITAL` with `DSCF0001.RAF` from 17 October and
/// `DSCF0002.RAF` from 19 October, which are two job groups at the gap of 240 minutes.
fn two_groups(template: Option<&str>, job_codes: &[&str]) -> Harness {
    let mut harness = Harness::new();
    harness.minimum_verified_locations = 1;
    harness.job_gap_minutes = 240;
    harness.remember(Some(PICTURES), template, job_codes);
    harness.insert("EOS_DIGITAL");
    harness.add_file(
        "EOS_DIGITAL",
        "DCIM/100_FUJI/DSCF0001.RAF",
        b"first",
        OCTOBER_17,
    );
    harness.add_file(
        "EOS_DIGITAL",
        "DCIM/100_FUJI/DSCF0002.RAF",
        b"second",
        OCTOBER_19,
    );
    harness
}

/// spec: CLI-031.12
#[test]
fn the_summary_lists_the_groups_and_g_asks_for_each_job_code() {
    let harness = two_groups(Some(PRESET_1), &[]);

    let transcript = harness.run(vec![
        Step::Line("g"),
        Step::Line("Wedding"),
        Step::Line(""),
        Step::Line(""),
        Step::Line("n"),
    ]);

    let output = &transcript.output;
    assert!(
        output.contains(
            "EOS_DIGITAL: 2 files, 0.0 MB, captured 2026-10-17 to 2026-10-19\n\
         \x20 group 1  2026-10-17 14:05 – 14:05   1 files   job code  (none)\n\
         \x20 group 2  2026-10-19 10:00 – 10:00   1 files   job code  (none)\n\
         \x20 to        /home/ada/Pictures\n"
        ),
        "{output}"
    );
    assert!(
        output.contains("[l] list  [g] group job codes  [t] template"),
        "{output}"
    );
    assert!(
        output.contains(
            "Job code for group 1 (2026-10-17 14:05 – 2026-10-17 14:05, 1 files) [none]: Wedding\n\
         Job code for group 2 (2026-10-19 10:00 – 2026-10-19 10:00, 1 files) [Wedding]: \n"
        ),
        "{output}"
    );
    assert!(
        output.contains("EOS_DIGITAL, group 1 of 2 (Wedding):\n"),
        "{output}"
    );
    assert!(
        output.contains("EOS_DIGITAL, group 2 of 2 (Wedding):\n"),
        "{output}"
    );
    for path in [
        "2026/2026-10-17/DSCF0001.RAF",
        "2026/2026-10-19/DSCF0002.RAF",
    ] {
        assert!(
            harness
                .memory
                .content(&Path::new(PICTURES).join(path))
                .is_some(),
            "{path}"
        );
    }
}

/// spec: CLI-031.12
#[test]
fn each_group_is_its_own_import_job_with_its_own_report() {
    let harness = two_groups(Some(BY_JOB), &["Harbour"]);

    let transcript = harness.run(vec![
        Step::Line("Wedding"),
        Step::Line("Portraits"),
        Step::Line(""),
        Step::Line("n"),
    ]);

    let output = &transcript.output;
    let first = output
        .find("EOS_DIGITAL, group 1 of 2 (Wedding):")
        .expect(output);
    let second = output
        .find("EOS_DIGITAL, group 2 of 2 (Portraits):")
        .expect(output);
    assert!(first < second, "{output}");
    assert_eq!(
        output.matches("1 copied, 0 already imported").count(),
        2,
        "{output}"
    );
    assert!(
        harness
            .memory
            .content(&Path::new(PICTURES).join("Wedding/DSCF0001.RAF"))
            .is_some()
    );
    assert!(
        harness
            .memory
            .content(&Path::new(PICTURES).join("Portraits/DSCF0002.RAF"))
            .is_some()
    );
    let state = harness.state_text();
    assert!(
        state.contains("Wedding") && state.contains("Portraits"),
        "{state}"
    );
}

/// spec: CLI-031.12
#[test]
fn a_group_job_code_is_asked_again_when_invalid_or_missing() {
    let harness = two_groups(Some(BY_JOB), &[]);

    let transcript = harness.run(vec![
        Step::Line(""),
        Step::Line("a/b"),
        Step::Line("Wedding"),
        Step::Line(""),
        Step::Line("q"),
    ]);

    let output = &transcript.output;
    assert!(
        output.contains("A job code is needed, because the template has {job}.\n"),
        "{output}"
    );
    assert!(output.contains("Invalid job code: "), "{output}");
    assert!(
        output.contains("  group 1  2026-10-17 14:05 – 14:05   1 files   job code  Wedding\n"),
        "{output}"
    );
}

/// spec: CLI-031.12
#[test]
fn recent_job_codes_are_suggested_and_picked_by_number() {
    let harness = two_groups(Some(BY_JOB), &["Harbour", "Alps"]);

    let transcript = harness.run(vec![Step::Line("2"), Step::Line(""), Step::Line("q")]);

    let output = &transcript.output;
    assert!(
        output.contains("Recent job codes:\n  1  Harbour\n  2  Alps\n"),
        "{output}"
    );
    assert!(output.contains("[Harbour]: 2\n"), "{output}");
    assert!(output.contains("[Alps]: \n"), "{output}");
}

/// spec: CLI-031.12
#[test]
fn j_sets_the_job_code_of_all_groups() {
    let harness = two_groups(Some(BY_JOB), &[]);

    let transcript = harness.run(vec![
        Step::Line("Wedding"),
        Step::Line("Portraits"),
        Step::Line("j"),
        Step::Line("Trip"),
        Step::Line("q"),
    ]);

    let output = &transcript.output;
    assert!(
        output.contains("[j] job code  [g] group job codes"),
        "{output}"
    );
    assert!(
        output.contains("  group 2  2026-10-19 10:00 – 10:00   1 files   job code  Trip\n"),
        "{output}"
    );
}

/// spec: CLI-031.13
#[test]
fn the_template_preview_shows_the_first_file_of_each_group() {
    let harness = two_groups(None, &[]);

    let transcript = harness.run(vec![
        Step::Line(BY_JOB),
        Step::Line(""),
        Step::Line("Wedding"),
        Step::Line("Portraits"),
        Step::Line("t"),
        Step::Line(BY_JOB),
        Step::Line(""),
        Step::Line("q"),
    ]);

    let output = &transcript.output;
    assert!(
        output.contains(
            "Preview with the first file of each of the first 2 job groups of EOS_DIGITAL:\n\
         \x20 DCIM/100_FUJI/DSCF0001.RAF -> job-code/DSCF0001.RAF (dated by modification time: format not read)\n\
         \x20 DCIM/100_FUJI/DSCF0002.RAF -> job-code/DSCF0002.RAF (dated by modification time: format not read)\n"
        ),
        "{output}"
    );
    assert!(
        output.contains(
            "\x20 DCIM/100_FUJI/DSCF0001.RAF -> Wedding/DSCF0001.RAF (dated by modification time: format not read)\n\
         \x20 DCIM/100_FUJI/DSCF0002.RAF -> Portraits/DSCF0002.RAF (dated by modification time: format not read)\n"
        ),
        "{output}"
    );
}

/// spec: CLI-031.12
#[test]
fn a_card_with_one_group_keeps_the_summary_and_prompts() {
    let mut harness = two_groups(Some(PRESET_1), &[]);
    harness.job_gap_minutes = 10_080;

    let transcript = harness.run(vec![Step::Line("g"), Step::Line("q")]);

    let output = &transcript.output;
    assert!(!output.contains("group"), "{output}");
    assert!(output.contains("[Enter] import  [l] list  [t] template  [d] destination  [b] backup  [q] quit: g\nType l, t, d, b or q"), "{output}");
}
