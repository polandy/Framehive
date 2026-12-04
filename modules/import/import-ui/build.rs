// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Compiles the views against the `@ui-kit` library of the `ui-kit` crate.

use std::collections::HashMap;
use std::path::PathBuf;

fn main() -> Result<(), slint_build::CompileError> {
    let ui_kit = PathBuf::from("../../../crates/ui-kit/ui/ui-kit.slint");
    println!("cargo:rerun-if-changed={}", ui_kit.display());
    let library_paths = HashMap::from([("ui-kit".to_owned(), ui_kit)]);
    let configuration = slint_build::CompilerConfiguration::new().with_library_paths(library_paths);
    slint_build::compile_with_config("ui/import-window.slint", configuration)
}
