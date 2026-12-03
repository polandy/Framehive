// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The files service of Framehive: ports for the file system and for hashing
//! (ADR 0020).
//!
//! Every write of an imported file goes through this service. It reaches storage
//! devices only through the [`FileSystem`] port, or the [`ReadOnlyFileSystem`] port
//! for a source it only reads (ADR 0034), and computes checksums only through the
//! [`Hasher`] port; `adapter-fs` and `adapter-blake3` implement them. Files leave the
//! library only through the [`Trash`] port (ADR 0043). It waits with a limit only
//! through the [`Timer`] port, and gives
//! each call to a source a stall limit with [`StallGuard`] (ADR 0049).

#![forbid(unsafe_code)]

mod cameras;
mod checksum;
mod copy;
mod copy_error;
mod plain_reason;
mod ports;
mod stall_guard;
pub mod testing;
mod timer;
mod trash;

pub use cameras::{Camera, CameraError, Cameras};
pub use checksum::checksum_file;
pub use copy::{VerifiedCopies, copy_verified, copy_verified_to_all};
pub use copy_error::{CleanupFailure, CopyError, CopyErrorKind, CopyStep};
pub use plain_reason::PlainReason;
pub use ports::{
    EntryKind, FileSystem, FileSystemId, FolderEntry, FreeSpace, HashState, Hasher,
    ReadOnlyFileSystem, ReadSeek, SpaceOnFileSystem, WriteFile,
};
pub use stall_guard::{SourceStall, StallGuard, source_stall};
pub use timer::{AnswerSignal, Deadline, Timer, WaitOutcome};
pub use trash::{Trash, not_a_file};
