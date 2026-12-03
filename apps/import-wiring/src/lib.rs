// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The wiring of the import that the apps share (ADR 0052). See `README.md`.

#![forbid(unsafe_code)]

pub mod environment;
mod ports;

pub use ports::import_ports;
