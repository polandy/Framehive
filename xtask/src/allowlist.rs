// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Reader for `dependencies.yaml`, the allowlist of direct dependencies (ADR 0009).
//!
//! The text is parsed by `adapter-yaml`, like every other YAML file of the workspace;
//! this module only checks the keys and shapes of the allowlist.

use adapter_yaml::SaphyrParser;
use config::{YamlNode, YamlParser, YamlValue};

/// One allowed direct dependency.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct AllowedDependency {
    pub(crate) name: String,
    pub(crate) allowed_layers: Vec<String>,
    /// If non-empty, only these crates may use the dependency.
    pub(crate) allowed_crates: Vec<String>,
    /// Cargo features that may be enabled; `default` stands for the default features.
    pub(crate) features: Vec<String>,
}

const SUPPORTED_SCHEMA_VERSION: &str = "1";
const REQUIRED_KEYS: [&str; 6] = [
    "name",
    "purpose",
    "rationale",
    "review",
    "allowed_layers",
    "features",
];
const OPTIONAL_KEYS: [&str; 2] = ["adr", "allowed_crates"];

/// Parses the allowlist. Errors name the line number.
pub(crate) fn parse(text: &str) -> Result<Vec<AllowedDependency>, String> {
    let root = SaphyrParser::new()
        .parse(text)
        .map_err(|error| {
            format!(
                "dependencies.yaml:{}: {:?}",
                error.position.line, error.kind
            )
        })?
        .ok_or("dependencies.yaml: the file has no document")?;
    let mut schema_version = None;
    let mut dependencies = None;
    for (key, value) in mapping(&root, "the file")? {
        match scalar(key, "a key")? {
            "schema_version" => schema_version = Some(scalar(value, "schema_version")?),
            "dependencies" => dependencies = Some(value),
            other => return Err(at(key, &format!("unknown top-level key {other:?}"))),
        }
    }
    if schema_version != Some(SUPPORTED_SCHEMA_VERSION) {
        return Err(format!(
            "dependencies.yaml: schema_version must be {SUPPORTED_SCHEMA_VERSION}"
        ));
    }
    let Some(dependencies) = dependencies else {
        return Err("dependencies.yaml: missing key \"dependencies\"".to_owned());
    };
    let YamlValue::Sequence(entries) = &dependencies.value else {
        return Err(at(dependencies, "dependencies must be a list"));
    };
    entries.iter().map(build_entry).collect()
}

fn at(node: &YamlNode, message: &str) -> String {
    format!("dependencies.yaml:{}: {message}", node.position.line)
}

fn scalar<'a>(node: &'a YamlNode, what: &str) -> Result<&'a str, String> {
    match &node.value {
        YamlValue::Scalar { text, .. } => Ok(text),
        _ => Err(at(node, &format!("{what} must be a scalar"))),
    }
}

fn mapping<'a>(
    node: &'a YamlNode,
    what: &str,
) -> Result<Vec<(&'a YamlNode, &'a YamlNode)>, String> {
    match &node.value {
        YamlValue::Mapping(entries) => Ok(entries.iter().map(|e| (&e.key, &e.value)).collect()),
        _ => Err(at(node, &format!("{what} must be a mapping"))),
    }
}

fn build_entry(node: &YamlNode) -> Result<AllowedDependency, String> {
    let pairs = mapping(node, "a dependency entry")?;
    let name = pairs
        .iter()
        .find(|(key, _)| scalar(key, "").is_ok_and(|text| text == "name"))
        .and_then(|(_, value)| scalar(value, "name").ok())
        .unwrap_or("<unnamed>")
        .to_owned();
    let context = |message: String| format!("dependencies.yaml: entry {name:?}: {message}");
    for (key, _) in &pairs {
        let key = scalar(key, "a key").map_err(context)?;
        if !REQUIRED_KEYS.contains(&key) && !OPTIONAL_KEYS.contains(&key) {
            return Err(context(format!("unknown key {key:?}")));
        }
    }
    let find = |wanted: &str| {
        pairs
            .iter()
            .find(|(key, _)| scalar(key, "").is_ok_and(|text| text == wanted))
            .map(|(_, value)| *value)
    };
    for key in REQUIRED_KEYS {
        if find(key).is_none() {
            return Err(context(format!("missing key {key:?}")));
        }
    }
    let list = |key: &str| -> Result<Vec<String>, String> {
        let Some(value) = find(key) else {
            return Ok(Vec::new());
        };
        let YamlValue::Sequence(items) = &value.value else {
            return Err(context(format!("{key} must be a list like [a, b]")));
        };
        items
            .iter()
            .map(|item| scalar(item, key).map(str::to_owned).map_err(&context))
            .collect()
    };
    Ok(AllowedDependency {
        name: name.clone(),
        allowed_layers: list("allowed_layers")?,
        allowed_crates: list("allowed_crates")?,
        features: list("features")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALID: &str = r#"
# comment
schema_version: 1
dependencies:
  - name: thiserror   # trailing comment
    purpose: Errors
    rationale: "Standard: yes"
    review: ok
    adr: "0016"
    allowed_layers: [domain, kernel]
    features: [std]
  - name: other
    purpose: p
    rationale: r
    review: r
    allowed_layers: [adapter]
    allowed_crates: [adapter-x]
    features: []
"#;

    #[test]
    fn parses_entries() {
        let entries = parse(VALID).unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].name, "thiserror");
        assert_eq!(entries[0].allowed_layers, ["domain", "kernel"]);
        assert_eq!(entries[0].features, ["std"]);
        assert!(entries[0].allowed_crates.is_empty());
        assert_eq!(entries[1].allowed_crates, ["adapter-x"]);
        assert!(entries[1].features.is_empty());
    }

    #[test]
    fn accepts_empty_list() {
        assert!(
            parse("schema_version: 1\ndependencies: []\n")
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn rejects_unknown_key() {
        let text = VALID.replace("review: ok", "reviewed: ok");
        assert!(
            parse(&text)
                .unwrap_err()
                .contains("unknown key \"reviewed\"")
        );
    }

    #[test]
    fn rejects_missing_key() {
        let text = VALID.replace("    purpose: Errors\n", "");
        assert!(
            parse(&text)
                .unwrap_err()
                .contains("missing key \"purpose\"")
        );
    }

    #[test]
    fn rejects_wrong_schema_version() {
        let text = VALID.replace("schema_version: 1", "schema_version: 2");
        assert!(parse(&text).unwrap_err().contains("schema_version"));
    }

    #[test]
    fn rejects_unknown_top_level_key() {
        let error = parse("schema_version: 1\nextra: x\n").unwrap_err();
        assert!(error.contains("dependencies.yaml:2"), "{error}");
    }

    #[test]
    fn rejects_invalid_yaml() {
        let error = parse("schema_version: 1\ndependencies: [\n").unwrap_err();
        assert!(error.starts_with("dependencies.yaml:"), "{error}");
    }
}
