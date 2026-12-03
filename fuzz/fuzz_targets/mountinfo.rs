// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Fuzz target `mountinfo`: any bytes go to the mount table parser (ADR 0037 §2).
//!
//! Lines that do not have the form of proc(5) are skipped, so only a panic counts.

#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|content: &[u8]| {
    let _ = adapter_mounts::mount_points(content);
});
