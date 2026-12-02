// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! `cargo xtask ci`: runs every check in the same order as CI and stops at the first
//! failure.
//!
//! The run is quiet: one line per passing step, and the full output only for the step
//! that fails. A long log costs reading time, and tokens when an agent reads it.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Output};

/// An external command run by `ci`.
struct Step {
    title: &'static str,
    program: &'static str,
    arguments: &'static [&'static str],
}

const CARGO: &str = "cargo";

const STEPS: [Step; 24] = [
    Step {
        title: "format",
        program: CARGO,
        arguments: &["fmt", "--all", "--check"],
    },
    Step {
        title: "lint",
        program: CARGO,
        arguments: &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--locked",
            "--",
            "-D",
            "warnings",
        ],
    },
    Step {
        title: "files",
        program: CARGO,
        arguments: &["xtask", "check-files"],
    },
    Step {
        title: "ADR overview",
        program: CARGO,
        arguments: &["xtask", "adr-overview"],
    },
    Step {
        title: "test isolation",
        program: CARGO,
        arguments: &["xtask", "check-test-isolation"],
    },
    Step {
        title: "test data lock",
        program: CARGO,
        arguments: &["xtask", "testdata", "check"],
    },
    Step {
        title: "architecture",
        program: CARGO,
        arguments: &["xtask", "check-architecture"],
    },
    Step {
        title: "dependencies",
        program: CARGO,
        arguments: &["xtask", "check-dependencies"],
    },
    Step {
        title: "schemas",
        program: CARGO,
        arguments: &["xtask", "check-schemas"],
    },
    Step {
        title: "public API",
        program: CARGO,
        arguments: &["xtask", "check-public-api"],
    },
    Step {
        title: "specifications",
        program: CARGO,
        arguments: &["xtask", "check-specs"],
    },
    Step {
        title: "spec trailers",
        program: CARGO,
        arguments: &["xtask", "check-spec-trailers"],
    },
    // Not a check: writes target/spec-report.md, which CI keeps as an artifact.
    Step {
        title: "spec report",
        program: CARGO,
        arguments: &["xtask", "spec-report"],
    },
    // Not a check: fetches the testdata.lock files the tests need (ADR 0017).
    Step {
        title: "test data",
        program: CARGO,
        arguments: &["xtask", "testdata", "fetch"],
    },
    Step {
        title: "tests",
        program: CARGO,
        arguments: &[
            "nextest",
            "run",
            "--workspace",
            "--locked",
            "--profile",
            "ci",
        ],
    },
    // Builds framehive-cli again with its test seam, which the release never has (ADR 0048).
    Step {
        title: "lint fault injection",
        program: CARGO,
        arguments: &[
            "clippy",
            "-p",
            "framehive-cli",
            "--all-targets",
            "--features",
            "fault-injection",
            "--locked",
            "--",
            "-D",
            "warnings",
        ],
    },
    Step {
        title: "fault injection",
        program: CARGO,
        arguments: &[
            "nextest",
            "run",
            "-p",
            "framehive-cli",
            "--features",
            "fault-injection",
            "--locked",
            "--profile",
            "ci",
        ],
    },
    Step {
        title: "doc tests",
        program: CARGO,
        arguments: &["test", "--workspace", "--doc", "--locked"],
    },
    Step {
        title: "reproducible release build",
        program: CARGO,
        arguments: &["xtask", "check-reproducible"],
    },
    Step {
        title: "licenses and advisories",
        program: CARGO,
        arguments: &["deny", "check"],
    },
    // Its own workspace and lock file (ADR 0037 §2); cargo-deny finds ../deny.toml.
    Step {
        title: "licenses and advisories of fuzz",
        program: CARGO,
        arguments: &["deny", "--manifest-path", "fuzz/Cargo.toml", "check"],
    },
    Step {
        title: "workflow lint",
        program: "actionlint",
        arguments: &[],
    },
    Step {
        title: "workflow security",
        program: "zizmor",
        arguments: &["--offline", ".github"],
    },
    Step {
        title: "REUSE compliance",
        program: "reuse",
        arguments: &["lint"],
    },
];

/// Only the advisory checks of `ci`, for the nightly run: a new advisory appears
/// without any change to the repository (ADR 0018 §7).
const ADVISORY_STEPS: [Step; 2] = [
    Step {
        title: "advisories",
        program: CARGO,
        arguments: &["deny", "check", "advisories"],
    },
    Step {
        title: "advisories of fuzz",
        program: CARGO,
        arguments: &[
            "deny",
            "--manifest-path",
            "fuzz/Cargo.toml",
            "check",
            "advisories",
        ],
    },
];

/// Runs all steps in `root`.
pub(crate) fn run(root: &Path) -> Result<(), String> {
    run_steps(root, &STEPS)
}

/// Runs only the advisory checks in `root`.
pub(crate) fn run_advisories(root: &Path) -> Result<(), String> {
    run_steps(root, &ADVISORY_STEPS)
}

fn run_steps(root: &Path, steps: &[Step]) -> Result<(), String> {
    for step in steps {
        let output = Command::new(program(step))
            .args(step.arguments)
            .current_dir(root)
            .output()
            .map_err(|error| missing_tool(step, &error))?;
        if !output.status.success() {
            print_failure(step, &output);
            return Err(format!(
                "step \"{}\" failed ({})",
                step.title, output.status
            ));
        }
        report_passed(step, &output);
    }
    Ok(())
}

/// Uses the cargo that runs xtask, so the pinned toolchain is used throughout.
fn program(step: &Step) -> String {
    if step.program == CARGO {
        std::env::var("CARGO").unwrap_or_else(|_| CARGO.to_owned())
    } else {
        step.program.to_owned()
    }
}

#[allow(
    clippy::print_stderr,
    reason = "xtask reports progress on the terminal"
)]
fn report_passed(step: &Step, output: &Output) {
    eprintln!("ok   {}", step.title);
    // Our own checks report warnings that do not fail the run; they must stay visible.
    if step.arguments.first() == Some(&"xtask") {
        for warning in String::from_utf8_lossy(&output.stderr)
            .lines()
            .filter(|line| line.starts_with("warning: "))
        {
            eprintln!("     {warning}");
        }
    }
}

/// Prints the failing command and everything it wrote, stdout first.
#[allow(
    clippy::print_stderr,
    reason = "xtask reports progress on the terminal"
)]
fn print_failure(step: &Step, output: &Output) {
    eprintln!(
        "FAIL {}: {} {}",
        step.title,
        step.program,
        step.arguments.join(" ")
    );
    let mut stderr = std::io::stderr().lock();
    // A broken terminal must not hide the real failure, so write errors are ignored.
    let _ = stderr.write_all(&output.stdout);
    let _ = stderr.write_all(&output.stderr);
}

fn missing_tool(step: &Step, error: &std::io::Error) -> String {
    format!(
        "cannot run {} for step \"{}\": {error}\nhint: run inside `nix develop`, which provides \
         every tool CI uses",
        step.program, step.title
    )
}

#[cfg(test)]
mod tests {
    use super::{ADVISORY_STEPS, STEPS};

    #[test]
    fn advisory_steps_check_the_same_manifests_as_the_deny_steps_of_ci() {
        let deny_steps: Vec<_> = STEPS
            .iter()
            .filter(|step| step.arguments.first() == Some(&"deny"))
            .map(|step| step.arguments.to_vec())
            .collect();
        let advisory_steps: Vec<_> = ADVISORY_STEPS
            .iter()
            .map(|step| {
                assert_eq!(step.arguments.last(), Some(&"advisories"));
                step.arguments[..step.arguments.len() - 1].to_vec()
            })
            .collect();
        assert_eq!(advisory_steps, deny_steps);
    }
}
