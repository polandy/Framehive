// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The `fs` adapter of Framehive: it implements the [`files::FileSystem`] port over
//! `std::fs` (ADR 0020 §3, §4). Only apps depend on it. See `README.md`.
//!
//! ```
//! use std::io::Write;
//!
//! use adapter_fs::StdFileSystem;
//! use files::FileSystem;
//! use files::testing::TempDir;
//!
//! let folder = TempDir::new()?;
//! let file_system = StdFileSystem::new();
//! let part = folder.path().join("photo.jpg.part");
//! let target = folder.path().join("photo.jpg");
//! let mut file = file_system.create_file(&part)?;
//! file.write_all(b"jpeg")?;
//! file.sync()?;
//! file_system.rename_no_replace(&part, &target)?;
//! file_system.sync_folder(folder.path())?;
//! assert!(target.is_file());
//! # Ok::<(), std::io::Error>(())
//! ```

mod exclusive;
mod medium;
mod system_time;

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

use domain::Timestamp;
use files::{EntryKind, FileSystem, FolderEntry, ReadOnlyFileSystem, ReadSeek, WriteFile};

/// Creates a second name for a file, as [`fs::hard_link`] does. A seam, so that tests
/// can stand in for a file system without hard links.
type LinkFn = fn(&Path, &Path) -> io::Result<()>;

/// Renames without replacing, in one kernel call. A seam, like [`LinkFn`].
type ExclusiveRenameFn = fn(&Path, &Path) -> io::Result<()>;

/// The [`FileSystem`] of the machine, over `std::fs`.
///
/// Symbolic links are not followed by [`ReadOnlyFileSystem::entry`] and
/// [`ReadOnlyFileSystem::list_folder`]; they are [`EntryKind::SymbolicLink`], so a scan cannot
/// loop or leave its source (IMPORT-005).
#[derive(Debug, Clone, Copy)]
pub struct StdFileSystem {
    link: LinkFn,
    exclusive_rename: ExclusiveRenameFn,
}

impl StdFileSystem {
    /// Creates the file system adapter.
    #[must_use]
    pub fn new() -> Self {
        StdFileSystem {
            link: hard_link,
            exclusive_rename: exclusive::rename_exclusive,
        }
    }

    /// Renames without hard links, where the file system has none (exFAT, some SMB
    /// shares; ADR 0020 §3).
    ///
    /// It checks that nothing exists at `to`, then renames. Another program that
    /// creates `to` between the check and the rename gets its file replaced; that
    /// race is accepted (ADR 0020 §3), and only remains where the kernel has no
    /// exclusive rename either.
    fn rename_without_link(from: &Path, to: &Path, link_error: io::Error) -> io::Result<()> {
        match fs::symlink_metadata(from) {
            Ok(metadata) if metadata.is_file() => {}
            Ok(_) => return Err(link_error),
            Err(error) => return Err(error),
        }
        match fs::symlink_metadata(to) {
            Ok(_) => return Err(already_exists(to)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        fs::rename(from, to)
    }
}

impl Default for StdFileSystem {
    fn default() -> Self {
        StdFileSystem::new()
    }
}

impl ReadOnlyFileSystem for StdFileSystem {
    fn entry(&self, path: &Path) -> io::Result<Option<EntryKind>> {
        match fs::symlink_metadata(path) {
            Ok(metadata) => Ok(Some(entry_kind(metadata.file_type()))),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn list_folder(&self, path: &Path) -> io::Result<Vec<FolderEntry>> {
        fs::read_dir(path)?
            .map(|entry| {
                let entry = entry?;
                // `DirEntry::file_type` does not follow symbolic links.
                Ok(FolderEntry {
                    name: entry.file_name(),
                    kind: entry_kind(entry.file_type()?),
                })
            })
            .collect()
    }

    fn file_size(&self, path: &Path) -> io::Result<u64> {
        let metadata = fs::metadata(path)?;
        if metadata.is_dir() {
            return Err(is_a_folder(path));
        }
        Ok(metadata.len())
    }

    fn open_read(&self, path: &Path) -> io::Result<Box<dyn ReadSeek>> {
        let file = File::open(path)?;
        // Opening a folder succeeds on Unix; only reading it fails.
        if file.metadata()?.is_dir() {
            return Err(is_a_folder(path));
        }
        Ok(Box::new(file))
    }

    fn modification_time(&self, path: &Path) -> io::Result<Timestamp> {
        let metadata = fs::metadata(path)?;
        if metadata.is_dir() {
            return Err(is_a_folder(path));
        }
        system_time::to_timestamp(metadata.modified()?)
    }
}

impl FileSystem for StdFileSystem {
    fn create_folder(&self, path: &Path) -> io::Result<()> {
        fs::create_dir(path)
    }

    /// Creates the file exclusively, which never follows a symbolic link; an old file
    /// is removed first instead of being emptied.
    fn create_file(&self, path: &Path) -> io::Result<Box<dyn WriteFile>> {
        let file = match create_new(path) {
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                if !fs::symlink_metadata(path)?.is_file() {
                    return Err(not_a_file(path));
                }
                fs::remove_file(path)?;
                create_new(path)?
            }
            created => created?,
        };
        Ok(Box::new(StdWriteFile(file)))
    }

    /// Renames a file with `renameat2(RENAME_NOREPLACE)` (Linux) or
    /// `renamex_np(RENAME_EXCL)` (macOS), which never replaces. If the kernel or file
    /// system lacks it, it links `to` to the file and removes `from`; without hard
    /// links it falls back to a checked rename (see [`StdFileSystem`]'s private
    /// `rename_without_link`).
    fn rename_no_replace(&self, from: &Path, to: &Path) -> io::Result<()> {
        // A folder or link at `from` takes the older path, which refuses it.
        if fs::symlink_metadata(from).is_ok_and(|metadata| metadata.is_file()) {
            match (self.exclusive_rename)(from, to) {
                Err(error) if exclusive::is_unavailable(&error) => {
                    tracing::debug!(to = %to.display(), %error, "no exclusive rename here");
                }
                outcome => return outcome,
            }
        }
        match (self.link)(from, to) {
            Ok(()) => remove_old_name(from, to),
            Err(error) if has_no_hard_links(&error) => {
                tracing::debug!(to = %to.display(), %error, "renaming without a hard link");
                StdFileSystem::rename_without_link(from, to, error)
            }
            Err(error) => Err(error),
        }
    }

    /// Checks the mode bits too: the superuser may open a read-only file for writing.
    fn replace_file(&self, from: &Path, to: &Path) -> io::Result<()> {
        let replaced = fs::symlink_metadata(to)?;
        if !replaced.is_file() {
            return Err(not_a_file(to));
        }
        if replaced.permissions().readonly() {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("{} is read-only", to.display()),
            ));
        }
        OpenOptions::new().write(true).open(to)?;
        fs::set_permissions(from, replaced.permissions())?;
        fs::rename(from, to)
    }

    fn remove_file(&self, path: &Path) -> io::Result<()> {
        fs::remove_file(path)
    }

    fn sync_folder(&self, path: &Path) -> io::Result<()> {
        File::open(path)?.sync_all()
    }

    /// Drops the file's cached pages on Linux; on macOS it only stops caching new
    /// reads (ADR 0047 §2).
    fn open_read_from_medium(&self, path: &Path) -> io::Result<Box<dyn ReadSeek>> {
        let file = File::open(path)?;
        if file.metadata()?.is_dir() {
            return Err(is_a_folder(path));
        }
        medium::bypass_cache(&file)?;
        Ok(Box::new(file))
    }
}

fn entry_kind(file_type: fs::FileType) -> EntryKind {
    if file_type.is_symlink() {
        EntryKind::SymbolicLink
    } else if file_type.is_file() {
        EntryKind::File
    } else if file_type.is_dir() {
        EntryKind::Folder
    } else {
        EntryKind::Other
    }
}

fn hard_link(from: &Path, to: &Path) -> io::Result<()> {
    fs::hard_link(from, to)
}

/// Removes `from` after it was linked to `to`. If that fails, it removes `to` again,
/// so that both names are as before the call.
fn remove_old_name(from: &Path, to: &Path) -> io::Result<()> {
    fs::remove_file(from).inspect_err(|_| {
        // The original error is the one to report; `from` still holds the file.
        let _ = fs::remove_file(to);
    })
}

/// File systems without hard links report `EPERM` (exFAT) or `EOPNOTSUPP`; `EACCES`,
/// such as a read-only folder, is a real error.
fn has_no_hard_links(error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::Unsupported || error.raw_os_error() == Some(libc::EPERM)
}

fn create_new(path: &Path) -> io::Result<File> {
    OpenOptions::new().write(true).create_new(true).open(path)
}

fn already_exists(path: &Path) -> io::Error {
    io::Error::new(
        io::ErrorKind::AlreadyExists,
        format!("{} already exists", path.display()),
    )
}

fn not_a_file(path: &Path) -> io::Error {
    io::Error::other(format!("{} is not a file", path.display()))
}

fn is_a_folder(path: &Path) -> io::Error {
    io::Error::other(format!("{} is a folder", path.display()))
}

/// A file opened for writing by [`StdFileSystem::create_file`].
struct StdWriteFile(File);

impl Write for StdWriteFile {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}

impl WriteFile for StdWriteFile {
    fn set_modification_time(&mut self, time: Timestamp) -> io::Result<()> {
        self.0.set_modified(system_time::to_system_time(time)?)
    }

    fn sync(&mut self) -> io::Result<()> {
        self.0.sync_all()
    }
}

#[cfg(test)]
mod tests;
