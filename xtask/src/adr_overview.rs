// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! `cargo xtask adr-overview`: every ADR says in its header whether code follows it
//! (`Implemented: yes | partly | no`), and this prints the table (architecture §11).

use std::fs;
use std::path::Path;

const IMPLEMENTED: [&str; 3] = ["yes", "partly", "no"];

/// One ADR as the overview shows it.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Adr {
    pub(crate) number: String,
    pub(crate) title: String,
    pub(crate) status: String,
    pub(crate) implemented: String,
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
    Ok(Adr {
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
    Ok((adrs, problems))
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
        assert!(parse("a.md", &missing).unwrap_err().contains("Implemented"));
        let unknown = ADR.replace("Implemented: no", "Implemented: maybe");
        assert!(parse("a.md", &unknown).is_err());
    }

    #[test]
    fn prints_one_row_per_adr() {
        let adr = parse("a.md", ADR).unwrap();
        assert!(table(&[adr]).ends_with("| 0013 | Immich | accepted, not implemented | no |"));
    }
}
