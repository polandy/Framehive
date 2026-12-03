// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! `cargo xtask adr-overview`: every ADR says in its header whether code follows it
//! (`Implemented: yes | partly | no`), and this prints the table (architecture §11).

use std::fs;
use std::path::Path;

const IMPLEMENTED: [&str; 3] = ["yes", "partly", "no"];
const STATUSES: [&str; 4] = ["accepted", "proposed", "superseded by ADR", "deprecated"];

/// One ADR as the overview shows it.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Adr {
    pub(crate) number: String,
    pub(crate) title: String,
    pub(crate) status: String,
    pub(crate) implemented: String,
    file_name: String,
    supersedes: String,
}

/// Reads one ADR's header, or says what is wrong with it.
pub(crate) fn parse(file_name: &str, text: &str) -> Result<Adr, String> {
    let title_line = text.lines().next().unwrap_or_default();
    let (number, title) = title_line
        .strip_prefix("# ")
        .and_then(|rest| rest.split_once(" – "))
        .ok_or_else(|| format!("{file_name}: the first line is not `# NNNN – Title`"))?;
    let status = header(text, "Status").ok_or_else(|| format!("{file_name}: no `- Status:`"))?;
    let implemented = header(text, "Implemented")
        .filter(|value| IMPLEMENTED.contains(value))
        .ok_or_else(|| format!("{file_name}: header needs `- Implemented: yes | partly | no`"))?;
    let number_matches_file = file_name
        .strip_prefix(number)
        .is_some_and(|r| r.starts_with('-'));
    if !number_matches_file {
        return Err(format!(
            "{file_name}: the title number {number} differs from the file name"
        ));
    }
    let known_status = STATUSES.iter().any(|known| status.starts_with(known));
    if !known_status {
        return Err(format!(
            "{file_name}: status must start with one of {STATUSES:?}"
        ));
    }
    Ok(Adr {
        file_name: file_name.to_owned(),
        supersedes: header(text, "Supersedes").unwrap_or_default().to_owned(),
        number: number.to_owned(),
        title: title.to_owned(),
        status: status.to_owned(),
        implemented: implemented.to_owned(),
    })
}

/// The value of `- <key>: <value>` among the header lines before the first heading.
fn header<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines()
        .skip(1)
        .take_while(|line| !line.starts_with("## "))
        .find_map(|line| line.strip_prefix(&format!("- {key}: ")))
        .map(str::trim)
}

/// Reads every ADR, returning the table rows and the problems found.
pub(crate) fn read_all(root: &Path) -> Result<(Vec<Adr>, Vec<String>), String> {
    let directory = root.join("docs/dev/adr");
    let mut names: Vec<String> = fs::read_dir(&directory)
        .map_err(|error| format!("cannot read {}: {error}", directory.display()))?
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| {
            name.starts_with('0') && Path::new(name).extension().is_some_and(|e| e == "md")
        })
        .collect();
    names.sort();
    let (mut adrs, mut problems) = (Vec::new(), Vec::new());
    for name in names {
        let text = fs::read_to_string(directory.join(&name))
            .map_err(|error| format!("cannot read {name}: {error}"))?;
        match parse(&name, &text) {
            Ok(adr) => adrs.push(adr),
            Err(problem) => problems.push(problem),
        }
    }
    problems.extend(check_set(&adrs));
    Ok((adrs, problems))
}

/// The four-digit numbers in `text`, e.g. `0036` in "superseded by ADR 0036".
fn numbers_in(text: &str) -> Vec<&str> {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| word.len() == 4 && word.bytes().all(|b| b.is_ascii_digit()))
        .collect()
}

/// Problems across the set: duplicate numbers, dangling or one-sided supersession.
pub(crate) fn check_set(adrs: &[Adr]) -> Vec<String> {
    let mut problems = Vec::new();
    for (index, adr) in adrs.iter().enumerate() {
        if adrs[..index].iter().any(|other| other.number == adr.number) {
            problems.push(format!(
                "{}: number {} is used twice",
                adr.file_name, adr.number
            ));
        }
        let references = numbers_in(&adr.status)
            .into_iter()
            .chain(numbers_in(&adr.supersedes))
            .filter(|number| *number != adr.number);
        for number in references {
            if !adrs.iter().any(|other| other.number == number) {
                problems.push(format!(
                    "{}: refers to ADR {number}, which does not exist",
                    adr.file_name
                ));
            }
        }
        if let Some(rest) = adr.status.strip_prefix("superseded by ADR ") {
            let by = rest
                .split(|c: char| !c.is_ascii_digit())
                .next()
                .unwrap_or_default();
            let named = adrs.iter().any(|o| {
                o.number == by && numbers_in(&o.supersedes).contains(&adr.number.as_str())
            });
            if !named {
                problems.push(format!(
                    "{}: superseded by ADR {by}, whose `- Supersedes:` does not name {}",
                    adr.file_name, adr.number
                ));
            }
        }
    }
    problems
}

/// The overview as a Markdown table.
pub(crate) fn table(adrs: &[Adr]) -> String {
    let mut lines = vec![
        "| No. | Title | Status | Implemented |".to_owned(),
        "|---|---|---|---|".to_owned(),
    ];
    for adr in adrs {
        lines.push(format!(
            "| {} | {} | {} | {} |",
            adr.number, adr.title, adr.status, adr.implemented
        ));
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    const ADR: &str = "# 0013 – Immich\n\n- Status: accepted, not implemented\n- Implemented: no\n- Date: 2026-10-17\n\n## Context\n- Implemented: yes\n";

    #[test]
    fn reads_the_header_and_ignores_the_body() {
        let adr = parse("0013-immich.md", ADR).unwrap();
        assert_eq!(adr.number, "0013");
        assert_eq!(adr.implemented, "no");
        assert_eq!(adr.status, "accepted, not implemented");
    }

    #[test]
    fn rejects_a_missing_or_unknown_value() {
        let missing = ADR.replace("- Implemented: no\n", "");
        assert!(
            parse("0013-immich.md", &missing)
                .unwrap_err()
                .contains("Implemented")
        );
        let unknown = ADR.replace("Implemented: no", "Implemented: maybe");
        assert!(parse("0013-immich.md", &unknown).is_err());
    }

    fn adr(number: &str, status: &str, supersedes: &str) -> Adr {
        let extra = if supersedes.is_empty() {
            String::new()
        } else {
            format!("- Supersedes: {supersedes}\n")
        };
        let text = format!(
            "# {number} – T\n\n- Status: {status}\n- Implemented: yes\n{extra}\n## Context\n"
        );
        parse(&format!("{number}-t.md"), &text).unwrap()
    }

    #[test]
    fn rejects_a_title_number_that_differs_from_the_file_name() {
        assert!(
            parse("0014-immich.md", ADR)
                .unwrap_err()
                .contains("file name")
        );
    }

    #[test]
    fn rejects_an_unknown_status() {
        let odd = ADR.replace("accepted, not implemented", "maybe");
        assert!(
            parse("0013-immich.md", &odd)
                .unwrap_err()
                .contains("status")
        );
    }

    #[test]
    fn rejects_a_duplicate_number() {
        let set = [adr("0001", "accepted", ""), adr("0001", "accepted", "")];
        assert!(check_set(&set)[0].contains("used twice"));
    }

    #[test]
    fn rejects_a_reference_to_a_missing_adr() {
        let set = [adr("0001", "accepted; §2 superseded by ADR 0009", "")];
        assert!(check_set(&set)[0].contains("does not exist"));
    }

    #[test]
    fn full_supersession_must_be_named_on_both_sides() {
        let old = adr("0001", "superseded by ADR 0002", "");
        let one_sided = [old, adr("0002", "accepted", "")];
        assert!(check_set(&one_sided)[0].contains("does not name 0001"));
        let both = [
            adr("0001", "superseded by ADR 0002", ""),
            adr("0002", "accepted", "ADR 0001"),
        ];
        assert!(check_set(&both).is_empty());
    }

    #[test]
    fn prints_one_row_per_adr() {
        let adr = parse("0013-immich.md", ADR).unwrap();
        assert!(table(&[adr]).ends_with("| 0013 | Immich | accepted, not implemented | no |"));
    }
}
