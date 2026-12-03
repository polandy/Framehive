// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Repository automation for Framehive: `cargo xtask <command>`.
//!
//! The checks enforce the rules in `CLAUDE.md` so that quality does not depend on
//! human review. See `xtask/README.md`.

#![forbid(unsafe_code)]
#![allow(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "xtask is a terminal tool, not a library; it reports on stdout and stderr"
)]

mod adr_overview;
mod allowlist;
mod architecture;
mod ci;
mod ci_failures;
mod dependencies;
mod files;
mod fuzz;
mod json;
mod lints;
mod mutants;
mod new_adapter;
mod new_module;
mod public_api;
mod reexports;
mod reproducible;
mod schemas;
mod specs;
mod test_isolation;
mod testdata;
mod workspace;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "usage: cargo xtask <command>

commands:
  ci                   run every check, exactly as CI does
  advisories           only the security advisories of cargo deny, as the nightly run does
  check-architecture   layers, re-exports, unsafe code, lints and crate READMEs, also of fuzz/ (architecture §3)
  check-dependencies   dependencies.yaml allowlist (ADR 0009)
  adr-overview         check the Implemented field of every ADR and print the table (architecture §11)
  check-specs          specifications and their tests (ADR 0010)
  check-spec-trailers  Spec-Unchanged/Spec-Only trailers of the commits since the base (ADR 0010)
  spec-report          write target/spec-report.md: requirement, spec, criteria, tests
  check-files          only text files, no binaries (ADR 0017)
  check-test-isolation the CLI tests run the binary only through the isolating helper (rule 4)
  check-public-api     the public API of kernel and services matches its snapshot (ADR 0038)
  public-api           write the public API snapshots of kernel and services
  check-schemas        the committed JSON Schemas are the generated ones (ADR 0032)
  schemas              write the JSON Schemas of the configuration files to schemas/
  check-reproducible   two release builds from different directories are bit-for-bit equal (ADR 0007)
  build-release        reproducible release build of the framehive command (ADR 0007)
  testdata check       testdata.lock is valid (ADR 0027)
  testdata fetch       download and verify the pinned test data (ADR 0017)
  ci-failures [<pr>]   only the failures of a red CI run (needs gh)
  fuzz [--seconds <n>] fuzz the parsers, in `nix develop .#fuzz` (ADR 0037)
  mutants-report [<outcomes.json>]
                       summarise the surviving mutants of cargo-mutants per module (ADR 0053)
  new-module <id>      generate the two crates of a new module (architecture §4.5)
  new-adapter <port> <name>
                       generate the adapter crate adapter-<name> for a port (architecture §3)";

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let root = repository_root();
    let result = match arguments.first().map(String::as_str) {
        Some("ci") => ci::run(&root),
        Some("advisories") => ci::run_advisories(&root),
        Some("fuzz") => fuzz::run(&root, &arguments[1..]),
        Some("mutants-report") => mutants::run(&root, arguments.get(1).map(String::as_str)),
        Some("ci-failures") => ci_failures::run(&root, arguments.get(1).map(String::as_str)),
        Some("check-architecture") => check_architecture(&root),
        Some("check-dependencies") => check_dependencies(&root),
        Some("adr-overview") => adr_overview(&root),
        Some("check-specs") => check_specs(&root),
        Some("check-spec-trailers") => check_spec_trailers(&root),
        Some("spec-report") => spec_report(&root),
        Some("check-files") => check_files(&root),
        Some("check-test-isolation") => {
            test_isolation::check(&root).and_then(|problems| finish("test isolation", &problems))
        }
        Some("check-public-api") => {
            public_api::check(&root).and_then(|problems| finish("public API", &problems))
        }
        Some("public-api") => public_api::write(&root),
        Some("check-schemas") => finish("schemas", &schemas::check(&root)),
        Some("schemas") => schemas::write(&root),
        Some("check-reproducible") => {
            reproducible::check(&root).and_then(|problems| finish("reproducible", &problems))
        }
        Some("build-release") => reproducible::build_release(&root),
        Some("testdata") => testdata::run(&root, arguments.get(1).map(String::as_str)),
        Some("new-module") => new_module::run(&root, arguments.get(1).map(String::as_str)),
        Some("new-adapter") => new_adapter::run(
            &root,
            arguments.get(1).map(String::as_str),
            arguments.get(2).map(String::as_str),
        ),
        _ => Err(USAGE.to_owned()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

/// xtask lives directly below the repository root.
fn repository_root() -> PathBuf {
    let manifest_directory = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest_directory
        .parent()
        .unwrap_or(manifest_directory)
        .to_path_buf()
}

fn check_architecture(root: &Path) -> Result<(), String> {
    let packages = workspace::load(root)?;
    let mut problems = architecture::check(&packages);
    problems.extend(lints::check(root, &packages)?);
    // The fuzz crate is a workspace of its own with its own lints (ADR 0037 §2).
    let fuzz_packages = workspace::load(&root.join(fuzz::DIRECTORY))?;
    problems.extend(architecture::check(&fuzz_packages));
    finish("architecture", &problems)
}

/// Checks the main workspace and the fuzz crate, which is a workspace of its own
/// (ADR 0037 §2).
fn check_dependencies(root: &Path) -> Result<(), String> {
    let mut packages = workspace::load(root)?;
    packages.extend(workspace::load(&root.join(fuzz::DIRECTORY))?);
    let path = root.join("dependencies.yaml");
    let text = fs::read_to_string(&path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let allowlist =
        allowlist::parse(&text).map_err(|error| format!("dependencies.yaml: {error}"))?;
    finish("dependencies", &dependencies::check(&packages, &allowlist))
}

fn adr_overview(root: &Path) -> Result<(), String> {
    let (adrs, problems) = adr_overview::read_all(root)?;
    if !problems.is_empty() {
        return finish("adr overview", &problems);
    }
    println!("{}", adr_overview::table(&adrs));
    Ok(())
}

fn check_specs(root: &Path) -> Result<(), String> {
    let report = specs::check_repository(root)?;
    for warning in &report.warnings {
        eprintln!("warning: {warning}");
    }
    finish("specs", &report.errors)
}

fn check_spec_trailers(root: &Path) -> Result<(), String> {
    let repository = specs::trailers::git::Repository::at(root);
    let environment = specs::trailers::git::Environment::from_process();
    match specs::trailers::git::run(&repository, &environment)? {
        specs::trailers::git::Outcome::Checked(violations) => finish("spec trailers", &violations),
        specs::trailers::git::Outcome::Skipped(reason) => {
            eprintln!("warning: spec trailers not checked: {reason}");
            Ok(())
        }
    }
}

fn spec_report(root: &Path) -> Result<(), String> {
    let path = specs::write_report(root)?;
    println!("spec report: {}", path.display());
    Ok(())
}

fn check_files(root: &Path) -> Result<(), String> {
    finish("files", &files::check_repository(root)?)
}

fn finish(check: &str, problems: &[String]) -> Result<(), String> {
    if problems.is_empty() {
        println!("{check}: ok");
        return Ok(());
    }
    for problem in problems {
        eprintln!("error: {problem}");
    }
    Err(format!("{check}: {} problem(s)", problems.len()))
}
