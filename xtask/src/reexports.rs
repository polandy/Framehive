// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Part of `cargo xtask check-architecture`: a crate re-exports no other crate of the
//! workspace except `domain` (architecture §3).
//!
//! A `pub use other_crate::…` hides the owner of a type and lets a consumer reach
//! a crate through one it may depend on, which bypasses the layer table.

use std::fs;
use std::path::{Path, PathBuf};

use crate::workspace::Package;

/// The one crate whose vocabulary every layer may pass on.
const SHARED_VOCABULARY: &str = "domain";

/// Returns every public re-export of a workspace crate other than `domain`.
pub(crate) fn check(package: &Package, layer: &str, packages: &[Package]) -> Vec<String> {
    if layer == "tooling" {
        return Vec::new();
    }
    let mut problems = Vec::new();
    for path in rust_files(&package.directory.join("src")) {
        let Ok(source) = fs::read_to_string(&path) else {
            continue;
        };
        for (number, line) in source.lines().enumerate() {
            let Some(root) = reexported_root(line) else {
                continue;
            };
            let is_workspace_crate = packages
                .iter()
                .any(|other| other.name.replace('-', "_") == root && other.name != package.name);
            if is_workspace_crate && root != SHARED_VOCABULARY {
                problems.push(format!(
                    "{}:{}: re-exports workspace crate {root}; only {SHARED_VOCABULARY} may be \
                     re-exported, see architecture §3",
                    path.display(),
                    number + 1
                ));
            }
        }
    }
    problems
}

/// The first path segment of a `pub use` or `pub extern crate` line.
fn reexported_root(line: &str) -> Option<&str> {
    let line = line.trim_start();
    let rest = line
        .strip_prefix("pub extern crate ")
        .or_else(|| line.strip_prefix("pub use "))?;
    let rest = rest.trim_start_matches("::");
    let end = rest.find(|c: char| !(c.is_alphanumeric() || c == '_'))?;
    Some(&rest[..end])
}

fn rust_files(directory: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(directory) else {
        return Vec::new();
    };
    let mut files = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            files.extend(rust_files(&path));
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
    files.sort();
    files
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_root_of_a_reexport() {
        assert_eq!(
            reexported_root("pub use adapter_fs::Fs;"),
            Some("adapter_fs")
        );
        assert_eq!(
            reexported_root("    pub use ::files::{A, B};"),
            Some("files")
        );
        assert_eq!(reexported_root("pub extern crate files;"), Some("files"));
        assert_eq!(reexported_root("use files::A;"), None);
        assert_eq!(reexported_root("pub(crate) use files::A;"), None);
    }

    fn package(name: &str, directory: &Path) -> Package {
        Package {
            name: name.to_owned(),
            layer: Some("module".to_owned()),
            port: None,
            ffi: false,
            slint: false,
            directory: directory.to_path_buf(),
            dependencies: Vec::new(),
        }
    }

    #[test]
    fn reports_a_reexported_crate_but_not_domain() {
        let root =
            std::env::temp_dir().join(format!("framehive-xtask-reexports-{}", std::process::id()));
        // A leftover from an aborted run would make the test depend on history.
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("src/nested")).unwrap();
        fs::write(root.join("src/lib.rs"), "pub use domain::Rating;\n").unwrap();
        fs::write(
            root.join("src/nested/mod.rs"),
            "pub use adapter_fs::Fs;\npub use self::inner::A;\n",
        )
        .unwrap();
        let packages = [
            package("domain", Path::new("/nonexistent/domain")),
            package("adapter-fs", Path::new("/nonexistent/fs")),
        ];
        let problems = check(&package("import", &root), "module", &packages);
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(problems.len(), 1);
        assert!(problems[0].contains("nested/mod.rs:1"), "{problems:?}");
    }
}
