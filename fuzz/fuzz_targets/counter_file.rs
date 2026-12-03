// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Fuzz target `counter_file`: any text goes to the counter file parser (ADR 0037 §2).
//!
//! A panic or an overflow is a finding; a refused text must name a line of the input.

#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|content: &[u8]| {
    let Ok(text) = std::str::from_utf8(content) else {
        return;
    };
    if let Err((line, _reason)) = adapter_sequence_counters::parse_counter_file(text) {
        assert!(line >= 1, "line numbers count from 1");
    }
});
