// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! `framehive state` with `export` and `import` (CLI-026).

use std::path::PathBuf;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};

use super::Invocation;

/// The arguments of `framehive state` (CLI-026).
#[derive(Debug)]
pub(crate) struct StateArguments {
    /// Whether to copy the state out or in.
    pub(crate) direction: StateDirection,
    /// The folder to copy to or from, as given.
    pub(crate) folder: PathBuf,
}

/// The subcommand of `framehive state`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StateDirection {
    /// `export`.
    Export,
    /// `import`, with `--replace` when the state folder may be overwritten.
    Import {
        /// `--replace` was given.
        replace: bool,
    },
}

/// `framehive state` with `export` and `import` (CLI-026).
pub(super) fn state_command() -> Command {
    let folder = || {
        Arg::new("folder")
            .required(true)
            .value_name("folder")
            .value_parser(value_parser!(PathBuf))
    };
    Command::new("state")
        .about("Copy the state, which holds the import history, to a folder and back")
        .subcommand_required(true)
        .subcommand(
            Command::new("export")
                .about("Copy the state files into a folder that holds no file, to back them up")
                .arg(folder().help("Folder to copy into, created when missing")),
        )
        .subcommand(
            Command::new("import")
                .about("Copy the state files of an export back into the state folder")
                .arg(folder().help("Folder of an earlier export"))
                .arg(
                    Arg::new("replace")
                        .long("replace")
                        .action(ArgAction::SetTrue)
                        .help("Overwrite state files that exist"),
                ),
        )
}

pub(super) fn state_invocation(matches: &ArgMatches) -> Invocation {
    let import = matches.subcommand_matches("import");
    // clap requires a subcommand, so without `import` this is `export`.
    let chosen = import.or_else(|| matches.subcommand_matches("export"));
    Invocation::State(StateArguments {
        direction: match import {
            Some(import) => StateDirection::Import {
                replace: import.get_flag("replace"),
            },
            None => StateDirection::Export,
        },
        folder: chosen
            .and_then(|chosen| chosen.get_one::<PathBuf>("folder"))
            .cloned()
            .unwrap_or_default(),
    })
}
