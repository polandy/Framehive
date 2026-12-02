// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Remove RAWs: a rendered member lost while the run goes on (LIBRARY-002.18).

#![allow(clippy::unwrap_used, reason = "tests may panic on bad fixtures")]

mod support;

use std::io;
use std::path::{Path, PathBuf};

use files::testing::MemoryTrash;
use files::{FileSystem, Trash};

use library::{ChangeReason, ChangedAsset, RemoveRawsPlan};
use support::{Library, path, paths};

fn add_asset(library: &Library, base: &str) {
    for extension in ["RAF", "JPG"] {
        library.add_media(&format!("{base}.{extension}"), 30);
    }
}

fn plan(library: &Library) -> RemoveRawsPlan {
    RemoveRawsPlan::new(&library.read().assets)
}

fn changed(base_name: &str, reason: ChangeReason) -> ChangedAsset {
    ChangedAsset {
        asset: path(base_name),
        reason,
    }
}

/// Trash that runs `during` when the file at `trigger` is moved, as if the library
/// changed while the run goes on.
struct ChangingTrash<'a, F: Fn()> {
    inner: &'a MemoryTrash,
    trigger: PathBuf,
    during: F,
}

impl<F: Fn()> Trash for ChangingTrash<'_, F> {
    fn move_to_trash(&self, path: &Path) -> io::Result<PathBuf> {
        let moved = self.inner.move_to_trash(path);
        if path == self.trigger {
            (self.during)();
        }
        moved
    }
}

/// spec: LIBRARY-002.18
#[test]
fn a_rendered_member_deleted_during_the_run_keeps_its_raw() {
    let library = Library::new();
    for base in ["A", "B"] {
        add_asset(&library, base);
    }
    let trash = ChangingTrash {
        inner: &library.trash,
        trigger: path("A.RAF"),
        during: || library.files.remove_file(&path("B.JPG")).unwrap(),
    };

    let report = plan(&library).run(library.sidecars(), &trash);

    assert_eq!(library.trash.moved(), paths(&["A.RAF"]));
    assert!(library.exists("B.RAF"));
    assert_eq!(report.changed, [changed("B", ChangeReason::RenderedGone)]);
}

/// spec: LIBRARY-002.18
#[test]
fn a_rendered_member_emptied_during_the_run_keeps_its_raw() {
    let library = Library::new();
    for base in ["A", "B"] {
        add_asset(&library, base);
    }
    let trash = ChangingTrash {
        inner: &library.trash,
        trigger: path("A.RAF"),
        during: || library.add_media("B.JPG", 0),
    };

    let report = plan(&library).run(library.sidecars(), &trash);

    assert_eq!(library.trash.moved(), paths(&["A.RAF"]));
    assert!(library.exists("B.RAF"));
    assert_eq!(report.changed, [changed("B", ChangeReason::RenderedEmpty)]);
}
