// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! `cargo xtask mutants-report [<outcomes.json>]`: summarises the surviving mutants of a
//! cargo-mutants run per module as a Markdown report (ADR 0053).
//!
//! The run itself is `cargo mutants` in the nightly workflow; this command only reads
//! its `mutants.out/outcomes.json`, so it is deterministic and tested.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use crate::json::{self, Json};

/// Where `cargo mutants` writes its outcomes.
const DEFAULT_OUTCOMES: &str = "mutants.out/outcomes.json";

/// Surviving mutants listed per module before the list is cut off.
const LISTED_PER_MODULE: usize = 10;

/// The mutants of one module, by outcome.
#[derive(Debug, Default, PartialEq)]
struct Tally {
    caught: usize,
    missed: usize,
    timeout: usize,
    unviable: usize,
    survivors: Vec<String>,
}

impl Tally {
    /// Share of the tested mutants that the tests caught; `None` if none was tested.
    fn score(&self) -> Option<usize> {
        let tested = self.caught + self.missed;
        (tested > 0).then(|| (self.caught * 100 + tested / 2) / tested)
    }
}

/// Prints the report for the outcomes file, `mutants.out/outcomes.json` by default.
pub(crate) fn run(root: &Path, outcomes: Option<&str>) -> Result<(), String> {
    let path = root.join(outcomes.unwrap_or(DEFAULT_OUTCOMES));
    let text = fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    println!("{}", report(&text)?);
    Ok(())
}

fn report(outcomes: &str) -> Result<String, String> {
    let modules = tally(&json::parse(outcomes)?);
    if modules.is_empty() {
        return Err("no mutants in the outcomes".to_owned());
    }
    let mut lines = vec![
        "## Mutation testing".to_owned(),
        String::new(),
        "| Module | Caught | Missed | Timeout | Unviable | Score |".to_owned(),
        "|---|---|---|---|---|---|".to_owned(),
    ];
    for (module, tally) in &modules {
        let score = tally.score().map_or("n/a".to_owned(), |s| format!("{s} %"));
        lines.push(format!(
            "| {module} | {} | {} | {} | {} | {score} |",
            tally.caught, tally.missed, tally.timeout, tally.unviable
        ));
    }
    for (module, tally) in modules.iter().filter(|(_, t)| t.missed > 0) {
        lines.push(format!("\n### Surviving mutants in {module}\n"));
        lines.extend(
            tally
                .survivors
                .iter()
                .take(LISTED_PER_MODULE)
                .map(|s| format!("- `{s}`")),
        );
        if tally.survivors.len() > LISTED_PER_MODULE {
            lines.push(format!(
                "- … and {} more",
                tally.survivors.len() - LISTED_PER_MODULE
            ));
        }
    }
    Ok(lines.join("\n"))
}

fn tally(outcomes: &Json) -> BTreeMap<String, Tally> {
    let mut modules: BTreeMap<String, Tally> = BTreeMap::new();
    for outcome in outcomes.get("outcomes").items() {
        let mutant = outcome.get("scenario").get("Mutant");
        let Some(file) = mutant.get("file").as_str() else {
            continue; // the baseline run has no mutant
        };
        let tally = modules.entry(module_of(file)).or_default();
        match outcome.get("summary").as_str() {
            Some("CaughtMutant") => tally.caught += 1,
            Some("MissedMutant") => {
                tally.missed += 1;
                tally.survivors.push(describe(file, mutant));
            }
            Some("Timeout") => tally.timeout += 1,
            Some("Unviable") => tally.unviable += 1,
            _ => {}
        }
    }
    modules
}

/// The module a source file belongs to: its crate folder, such as `crates/services/import`.
fn module_of(file: &str) -> String {
    let parts: Vec<&str> = file.split('/').collect();
    let depth = match parts.first() {
        Some(&"crates") => 3,
        Some(&"apps") => 2,
        _ => 1,
    };
    parts[..depth.min(parts.len().saturating_sub(1)).max(1)].join("/")
}

fn describe(file: &str, mutant: &Json) -> String {
    let line = mutant.get("span").get("start").get("line");
    let line = match line {
        Json::Number(number) => format!(":{number}"),
        _ => String::new(),
    };
    format!(
        "{file}{line}: {}",
        mutant.get("name").as_str().unwrap_or("?")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn outcome(file: &str, name: &str, summary: &str) -> String {
        format!(
            r#"{{"scenario":{{"Mutant":{{"file":"{file}","name":"{name}","span":{{"start":{{"line":7}}}}}}}},"summary":"{summary}"}}"#
        )
    }

    fn outcomes(entries: &[String]) -> String {
        let baseline = r#"{"scenario":"Baseline","summary":"Success"}"#;
        format!(r#"{{"outcomes":[{baseline},{}]}}"#, entries.join(","))
    }

    #[test]
    fn module_is_the_crate_folder() {
        assert_eq!(
            module_of("crates/services/import/src/lib.rs"),
            "crates/services/import"
        );
        assert_eq!(module_of("apps/cli/src/main.rs"), "apps/cli");
        assert_eq!(module_of("xtask/src/main.rs"), "xtask");
    }

    #[test]
    fn counts_each_outcome_per_module_and_skips_the_baseline() {
        let text = outcomes(&[
            outcome(
                "crates/a/b/src/x.rs",
                "replace f -> bool with true",
                "CaughtMutant",
            ),
            outcome(
                "crates/a/b/src/x.rs",
                "replace g -> bool with false",
                "MissedMutant",
            ),
            outcome("crates/a/b/src/y.rs", "delete !", "Unviable"),
            outcome("xtask/src/z.rs", "replace h with ()", "Timeout"),
        ]);
        let modules = tally(&json::parse(&text).unwrap());
        let module = &modules["crates/a/b"];
        assert_eq!((module.caught, module.missed, module.unviable), (1, 1, 1));
        assert_eq!(
            module.survivors,
            ["crates/a/b/src/x.rs:7: replace g -> bool with false"]
        );
        assert_eq!(modules["xtask"].timeout, 1);
        assert_eq!(modules.len(), 2);
    }

    #[test]
    fn score_ignores_unviable_and_timeout() {
        let tally = Tally {
            caught: 3,
            missed: 1,
            timeout: 5,
            unviable: 9,
            survivors: vec![],
        };
        assert_eq!(tally.score(), Some(75));
        assert_eq!(Tally::default().score(), None);
    }

    #[test]
    fn report_lists_survivors_only_for_modules_that_have_some() {
        let text = outcomes(&[
            outcome("crates/a/b/src/x.rs", "m1", "MissedMutant"),
            outcome("crates/a/c/src/x.rs", "m2", "CaughtMutant"),
        ]);
        let report = report(&text).unwrap();
        assert!(report.contains("| crates/a/b | 0 | 1 | 0 | 0 | 0 % |"));
        assert!(report.contains("| crates/a/c | 1 | 0 | 0 | 0 | 100 % |"));
        assert!(report.contains("### Surviving mutants in crates/a/b"));
        assert!(!report.contains("### Surviving mutants in crates/a/c"));
    }

    #[test]
    fn report_cuts_a_long_survivor_list() {
        let entries: Vec<String> = (0..12)
            .map(|n| outcome("crates/a/b/src/x.rs", &format!("m{n}"), "MissedMutant"))
            .collect();
        assert!(
            report(&outcomes(&entries))
                .unwrap()
                .contains("- … and 2 more")
        );
    }

    #[test]
    fn report_refuses_outcomes_without_mutants() {
        assert!(report(&outcomes(&[])).is_err());
    }
}
