// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The free space a test script gives a destination (ADR 0048 §3).

use std::collections::HashMap;
use std::ffi::OsString;
use std::io;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use files::{FreeSpace, SpaceOnFileSystem};

/// The environment variable that scripts the free space of folders.
pub(super) use import_wiring::environment::FREE_SPACE as VARIABLE;

/// What one read of the free space answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Answer {
    Bytes(u64),
    Unknown,
}

/// The answers for each folder name, one per read, the last one repeating.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct FreeSpaceScript(HashMap<OsString, Vec<Answer>>);

impl FreeSpaceScript {
    /// Parses `<folder name>=<answer>,<answer>;<folder name>=...` where an answer is
    /// a number of bytes or `unknown`.
    ///
    /// # Errors
    ///
    /// Returns the message of a usage error for a malformed value.
    pub(crate) fn parse(value: &str) -> Result<Self, String> {
        let mut script = HashMap::new();
        for entry in value.split(';').filter(|entry| !entry.trim().is_empty()) {
            let (name, answers) = entry
                .split_once('=')
                .ok_or_else(|| format!("{VARIABLE}: `{entry}` needs `<folder name>=<answers>`"))?;
            let answers = answers
                .split(',')
                .map(|answer| match answer.trim() {
                    "unknown" => Ok(Answer::Unknown),
                    bytes => bytes
                        .parse()
                        .map(Answer::Bytes)
                        .map_err(|_| format!("{VARIABLE}: `{bytes}` is not a number or `unknown`")),
                })
                .collect::<Result<Vec<_>, _>>()?;
            script.insert(OsString::from(name.trim()), answers);
        }
        Ok(FreeSpaceScript(script))
    }
}

/// A [`FreeSpace`] that answers a scripted folder from its script and every other
/// folder from the wrapped one. The file system identity is always the real one.
pub(crate) struct ScriptedFreeSpace<F> {
    inner: F,
    script: FreeSpaceScript,
    reads: Mutex<HashMap<OsString, usize>>,
}

impl<F: FreeSpace> ScriptedFreeSpace<F> {
    /// Wraps `inner` with `script`.
    pub(crate) fn new(inner: F, script: FreeSpaceScript) -> Self {
        ScriptedFreeSpace {
            inner,
            script,
            reads: Mutex::new(HashMap::new()),
        }
    }

    fn next_answer(&self, folder: &Path) -> Option<Answer> {
        let name = folder.file_name()?;
        let answers = self.script.0.get(name)?;
        let mut reads = self.reads.lock().unwrap_or_else(PoisonError::into_inner);
        let read = reads.entry(name.to_owned()).or_insert(0);
        let answer = answers.get(*read).or_else(|| answers.last()).copied();
        *read += 1;
        answer
    }
}

impl<F: FreeSpace> FreeSpace for ScriptedFreeSpace<F> {
    fn free_space(&self, folder: &Path) -> io::Result<SpaceOnFileSystem> {
        let real = self.inner.free_space(folder);
        match self.next_answer(folder) {
            None => real,
            Some(Answer::Unknown) => Err(io::Error::from_raw_os_error(5)),
            Some(Answer::Bytes(available_bytes)) => Ok(SpaceOnFileSystem {
                available_bytes,
                ..real?
            }),
        }
    }
}
