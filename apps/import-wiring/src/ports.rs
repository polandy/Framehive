// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::Path;
use std::sync::Arc;

use adapter_blake3::Blake3Hasher;
use adapter_clock::SystemClock;
use adapter_sequence_counters::FileSequenceCounters;
use adapter_sqlite::SqliteImportHistory;
use adapter_timer::StdTimer;
use adapter_xmp::QuickXml;
use files::{FileSystem, FreeSpace};
use import::{ImportPorts, ReservedTargetNames, SessionSequence};

/// The ports of the import: `file_system` and `free_space` as the app chose them, the
/// state (sequence counters and import history) in `state_folder`, the rest the real
/// adapters.
#[must_use]
pub fn import_ports(
    file_system: Arc<dyn FileSystem + Send + Sync>,
    state_folder: &Path,
    free_space: Arc<dyn FreeSpace + Send + Sync>,
) -> ImportPorts {
    ImportPorts {
        file_system,
        hasher: Arc::new(Blake3Hasher),
        clock: Arc::new(SystemClock::new()),
        counters: Arc::new(FileSequenceCounters::new(state_folder.to_path_buf())),
        session: Arc::new(SessionSequence::new()),
        history: Arc::new(SqliteImportHistory::new(state_folder)),
        free_space,
        reserved_names: Arc::new(ReservedTargetNames::new()),
        xml_syntax: Arc::new(QuickXml::new()),
        timer: Arc::new(StdTimer::new()),
    }
}
