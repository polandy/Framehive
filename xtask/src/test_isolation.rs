// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! `cargo xtask check-test-isolation`: the tests of the command run the binary only
//! through the helper that clears the environment, so no test reads the real home
//! folder (rule 4).

use std::fs;
use std::path::Path;

use crate::files::repository_files;

const TESTS_FOLDER: &str = "apps/cli/tests/";
/// The one file that builds the binary's `Command`.
const HELPER: &str = "apps/cli/tests/support/mod.rs";
const BINARY_VARIABLE: &str = "CARGO_BIN_EXE_framehive";

/// Returns every test file that names the binary outside the helper.
pub(crate) fn check(root: &Path) -> Result<Vec<String>, String> {
    let mut problems = Vec::new();
    for file in repository_files(root)? {
        let is_test = file.starts_with(TESTS_FOLDER)
            && Path::new(&file).extension().is_some_and(|ext| ext == "rs");
        if !is_test || file == HELPER {
            continue;
        }
        let Ok(content) = fs::read_to_string(root.join(&file)) else {
            continue;
        };
        if content.contains(BINARY_VARIABLE) {
            problems.push(format!(
                "{file}: runs the binary without `Folders::binary` (environment not isolated)"
            ));
        }
    }
    Ok(problems)
}
