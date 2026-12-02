// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The sidecars in the report of `framehive import` (CLI-017) and in the plan summary
//! of the guided import, against the binary.

#![allow(clippy::unwrap_used, reason = "test helpers may panic on bad fixtures")]

mod support;

use std::fs;

use metadata::testing::raf;
use support::{Folders, has_line, photo, stderr, stdout};

/// A source sidecar with the job code `Porto` and the creator `Camera Owner`.
const CAMERA_SIDECAR: &str = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description rdf:about="" xmlns:photoshop="http://ns.adobe.com/photoshop/1.0/" xmlns:dc="http://purl.org/dc/elements/1.1/" photoshop:TransmissionReference="Porto"><dc:creator><rdf:Seq><rdf:li>Camera Owner</rdf:li></rdf:Seq></dc:creator></rdf:Description></rdf:RDF></x:xmpmeta>"#;

const SOURCE: &str = "DCIM/100/DSCF0001.RAF";
const TARGET: &str = "2026/2026-10-17/DSCF0001.RAF";

/// A source with `DCIM/100/DSCF0001.RAF` and `config.yaml` with the creator
/// `Andy Pollari`.
fn folders_with_a_creator() -> Folders {
    let folders = Folders::new();
    folders.add(SOURCE, &raf(&photo()));
    write_configuration(
        &folders,
        "schema_version: 1\nmetadata:\n  creator: [Andy Pollari]\n",
    );
    folders
}

fn write_configuration(folders: &Folders, text: &str) {
    fs::create_dir_all(folders.configuration_folder()).unwrap();
    fs::write(folders.configuration_folder().join("config.yaml"), text).unwrap();
}

fn run(folders: &Folders, options: &[&str]) -> std::process::Output {
    let mut arguments = vec![
        "import".to_owned(),
        folders.source().display().to_string(),
        "--destination".to_owned(),
        folders.destination().display().to_string(),
    ];
    arguments.extend(options.iter().map(|option| (*option).to_owned()));
    folders.framehive(&arguments.iter().map(String::as_str).collect::<Vec<_>>())
}

/// spec: CLI-017.1
#[test]
fn a_written_sidecar_is_reported() {
    let folders = folders_with_a_creator();

    let output = run(&folders, &[]);

    let text = stdout(&output);
    assert!(
        text.contains(&format!(
            "copied  {SOURCE} -> {TARGET}\n  wrote sidecar  {TARGET}.xmp\n"
        )),
        "{text}"
    );
    assert!(has_line(&output, "1 sidecars written"), "{text}");
    assert!(
        folders
            .destination()
            .join(format!("{TARGET}.xmp"))
            .is_file()
    );
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

/// spec: CLI-017.2
#[test]
fn a_dry_run_lists_the_sidecars_it_would_write() {
    let folders = folders_with_a_creator();

    let output = run(&folders, &["--dry-run"]);

    let text = stdout(&output);
    assert!(
        text.contains(&format!(
            "would copy  {SOURCE} -> {TARGET}\n  would write sidecar  {TARGET}.xmp\n"
        )),
        "{text}"
    );
    assert!(!text.contains("sidecars written"), "{text}");
    assert!(!folders.destination().exists());
}

/// spec: CLI-017.3
#[test]
fn a_carried_along_sidecar_reports_the_replaced_and_kept_values() {
    let folders = folders_with_a_creator();
    folders.add(&format!("{SOURCE}.xmp"), CAMERA_SIDECAR.as_bytes());

    let output = run(&folders, &["--job-code", "Lisbon"]);

    let text = stdout(&output);
    assert!(
        text.contains(&format!(
            "copied  {SOURCE} -> {TARGET}\n\
             \x20 wrote sidecar  {SOURCE}.xmp -> {TARGET}.xmp\n\
             \x20 replaced job code  Porto -> Lisbon\n\
             \x20 kept creator  Camera Owner (not Andy Pollari)\n"
        )),
        "{text}\n{}",
        stderr(&output)
    );
}

/// spec: CLI-017.4
#[test]
fn without_values_the_report_has_no_sidecar_line() {
    let folders = Folders::new();
    folders.add(SOURCE, &raf(&photo()));

    let output = run(&folders, &[]);

    let text = stdout(&output);
    assert!(!text.contains("sidecar"), "{text}");
    assert!(
        text.contains(&format!("copied  {SOURCE} -> {TARGET}\n")),
        "{text}"
    );
}
