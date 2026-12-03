// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The `sequence-counters` adapter of Framehive: it keeps the persisted sequence
//! counters in a text file of the state folder and implements the
//! [`naming::SequenceCounters`] port (ADR 0029). Only apps depend on it. See
//! `README.md`.

#![forbid(unsafe_code)]

mod format;
mod store;

pub use store::{COUNTER_FILE_NAME, FileSequenceCounters};

/// Parses the text of a counter file, for the fuzz target of `fuzz/` (ADR 0037): the
/// error names the line and what is wrong with it.
///
/// # Errors
///
/// Returns the line, counted from 1, and the reason if the text is not a counter file.
pub fn parse_counter_file(text: &str) -> Result<naming::StoredCounters, (usize, String)> {
    format::parse(text).map_err(|broken| (broken.line, broken.reason))
}
