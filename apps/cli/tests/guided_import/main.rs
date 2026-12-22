// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The guided import (CLI-002, CLI-003, CLI-006, CLI-011, CLI-014, CLI-017) against the
//! binary, one test binary with a module per concern.

#![allow(clippy::unwrap_used, reason = "test helpers may panic on bad fixtures")]

#[path = "../support/mod.rs"]
mod support;

#[cfg(target_os = "linux")]
mod backup_plan;
#[cfg(target_os = "linux")]
mod camera_retries;
#[cfg(target_os = "linux")]
mod camera_runs;
#[cfg(target_os = "linux")]
mod dialog;
#[cfg(all(target_os = "linux", feature = "fault-injection"))]
mod fault;
#[cfg(target_os = "linux")]
mod format_readiness;
#[cfg(all(target_os = "linux", feature = "fault-injection"))]
mod free_space;
#[cfg(target_os = "linux")]
mod groups;
#[cfg(target_os = "linux")]
mod history;
#[cfg(target_os = "linux")]
mod history_summary;
#[cfg(target_os = "linux")]
mod progress;
#[cfg(target_os = "linux")]
mod runs;
#[cfg(target_os = "linux")]
mod state;
#[cfg(target_os = "linux")]
mod summary;
#[cfg(target_os = "linux")]
mod untrusted_names;
mod without_terminal;
