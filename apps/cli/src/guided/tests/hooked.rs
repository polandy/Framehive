// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The memory file system of the golden tests with the hooks of the harness.

use std::io;
use std::path::{Path, PathBuf};

use domain::Timestamp;
use files::{EntryKind, FileSystem, FolderEntry, ReadOnlyFileSystem, ReadSeek, WriteFile};

use super::support::{Harness, MEDIA, PICTURES};

/// The memory file system with the test's hooks: the clock advances per copy, a card
/// can be pulled during a read, and sizes can be pretended.
pub(super) struct HookedFileSystem {
    pub(super) harness: Harness,
}

impl HookedFileSystem {
    fn card_of(path: &Path) -> Option<PathBuf> {
        let rest = path.strip_prefix(MEDIA).ok()?;
        let name = rest.components().next()?;
        Some(Path::new(MEDIA).join(name))
    }

    /// Fails reads of a pulled card, and pulls the card at the read after the set number
    /// of copies.
    fn check_read(&self, path: &Path) -> io::Result<()> {
        let Some(card) = Self::card_of(path) else {
            return Ok(());
        };
        let harness = &self.harness;
        let due = harness.pull_after_copies.get() == Some(harness.copies.get());
        if due && harness.pulled.borrow().is_none() {
            harness.pull_after_copies.set(None);
            harness.devices.remove(&card);
            *harness.pulled.borrow_mut() = Some(card.clone());
        }
        if harness.pulled.borrow().as_deref() == Some(card.as_path()) {
            harness.clock.advance(harness.time_per_copy.get());
            return Err(io::Error::other("the card was pulled"));
        }
        Ok(())
    }
}

impl ReadOnlyFileSystem for HookedFileSystem {
    fn entry(&self, path: &Path) -> io::Result<Option<EntryKind>> {
        self.harness.memory.entry(path)
    }

    fn list_folder(&self, path: &Path) -> io::Result<Vec<FolderEntry>> {
        self.harness.memory.list_folder(path)
    }

    fn file_size(&self, path: &Path) -> io::Result<u64> {
        match self.harness.sizes.borrow().get(path) {
            Some(size) => Ok(*size),
            None => self.harness.memory.file_size(path),
        }
    }

    fn open_read(&self, path: &Path) -> io::Result<Box<dyn ReadSeek>> {
        self.check_read(path)?;
        self.harness.memory.open_read(path)
    }

    fn modification_time(&self, path: &Path) -> io::Result<Timestamp> {
        self.harness.memory.modification_time(path)
    }
}

impl FileSystem for HookedFileSystem {
    fn create_folder(&self, path: &Path) -> io::Result<()> {
        self.harness.memory.create_folder(path)
    }

    fn create_file(&self, path: &Path) -> io::Result<Box<dyn WriteFile>> {
        self.harness.memory.create_file(path)
    }

    fn replace_file(&self, from: &Path, to: &Path) -> io::Result<()> {
        self.harness.memory.replace_file(from, to)
    }

    fn rename_no_replace(&self, from: &Path, to: &Path) -> io::Result<()> {
        self.harness.memory.rename_no_replace(from, to)?;
        if to.starts_with(PICTURES) || to.starts_with("/home/ada/Archive") {
            let copies = self.harness.copies.get() + 1;
            self.harness.copies.set(copies);
            self.harness.clock.advance(self.harness.time_per_copy.get());
            if let Some((after, change)) = self.harness.after_copies.get()
                && after == copies
            {
                self.harness.after_copies.set(None);
                change(&self.harness);
            }
        }
        Ok(())
    }

    fn remove_file(&self, path: &Path) -> io::Result<()> {
        self.harness.memory.remove_file(path)
    }

    fn sync_folder(&self, path: &Path) -> io::Result<()> {
        self.harness.memory.sync_folder(path)
    }
}
