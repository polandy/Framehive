// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Folders, test files and output helpers shared by the tests of `framehive import`.

#![allow(clippy::unwrap_used, reason = "test helpers may panic on bad fixtures")]
#![allow(dead_code, reason = "each test binary uses only some of the helpers")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{Duration, SystemTime};

use files::testing::TempDir;
use metadata::testing::{ByteOrder, DATE_TIME_ORIGINAL, Tiff, jpeg, raf};

pub(crate) mod cameras;
#[cfg(target_os = "linux")]
pub(crate) mod guided_camera;
#[cfg(target_os = "linux")]
pub(crate) mod guided_card;
#[cfg(target_os = "linux")]
pub(crate) mod terminal;

/// The path of the binary, for a shell that starts it; see [`Folders::isolated`].
pub(crate) const BINARY: &str = env!("CARGO_BIN_EXE_framehive");

/// 2026-10-17 14:05:09 UTC.
pub(crate) const MODIFIED: u64 = 1_792_245_909;
pub(crate) const CAPTURE_TIME: &str = "2026:10:17 14:05:09";
pub(crate) const DEFAULT_TARGET: &str = "2026/2026-10-17/DSCF0001.RAF";
pub(crate) const COPIED_LINE: &str = "copied  DSCF0001.RAF -> 2026/2026-10-17/DSCF0001.RAF";
/// The hint after an invalid profile (CLI-010).
pub(crate) const PROFILE_KEYS_HINT: &str = "hint: the keys are described in \
    https://polandy.github.io/framehive/schemas/import-profile-v4.json \
    and in the example of framehive config init";

/// A temporary folder with a source folder and the path of a destination that does
/// not exist yet.
pub(crate) struct Folders {
    pub(crate) root: TempDir,
}

impl Folders {
    pub(crate) fn new() -> Self {
        let folders = Folders {
            root: TempDir::new().unwrap(),
        };
        fs::create_dir(folders.source()).unwrap();
        folders
    }

    pub(crate) fn source(&self) -> PathBuf {
        self.root.path().join("source")
    }

    pub(crate) fn destination(&self) -> PathBuf {
        self.root.path().join("library")
    }

    /// The counter file of the persisted sequence counters (ADR 0029). Every run gets
    /// its state folder below the root, so no test touches the real home folder.
    pub(crate) fn counter_file(&self) -> PathBuf {
        self.state_folder().join("sequence-counters.txt")
    }

    /// The import history of the state folder (CLI-008).
    pub(crate) fn history_file(&self) -> PathBuf {
        self.state_folder().join("import-history.sqlite")
    }

    /// The state folder of CLI-008 on this platform: `XDG_STATE_HOME/framehive` below the
    /// root, on macOS the configuration folder (ADR 0051).
    pub(crate) fn state_folder(&self) -> PathBuf {
        if cfg!(target_os = "macos") {
            self.configuration_folder()
        } else {
            self.root.path().join("state/framehive")
        }
    }

    /// Deletes the import history, with the journal files SQLite may leave, so a
    /// later run knows no earlier import, as on another machine.
    pub(crate) fn forget_history(&self) {
        let history = self.history_file();
        for suffix in ["", "-wal", "-shm"] {
            let mut file = history.clone().into_os_string();
            file.push(suffix);
            if Path::new(&file).exists() {
                fs::remove_file(&file).unwrap();
            }
        }
    }

    /// Writes `text` as the counter file.
    pub(crate) fn write_counters(&self, text: &str) {
        let file = self.counter_file();
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }

    /// Adds a file to the source, modified at [`MODIFIED`].
    pub(crate) fn add(&self, relative: &str, content: &[u8]) -> PathBuf {
        let path = self.source().join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, content).unwrap();
        let file = fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(MODIFIED))
            .unwrap();
        path
    }

    pub(crate) fn add_raf(&self) {
        self.add("DSCF0001.RAF", &raf(&photo()));
    }

    pub(crate) fn import(&self, options: &[&str]) -> Output {
        self.import_into(&self.destination(), options)
    }

    pub(crate) fn import_into(&self, destination: &Path, options: &[&str]) -> Output {
        self.import_command(destination, options).output().unwrap()
    }

    /// Runs the import of the source with `options`, with neither `XDG_STATE_HOME` nor
    /// an absolute `HOME`, so no state folder can be found.
    pub(crate) fn import_without_state_folder(&self, options: &[&str]) -> Output {
        self.import_command(&self.destination(), options)
            .env_remove("XDG_STATE_HOME")
            .env("HOME", "not-absolute")
            .output()
            .unwrap()
    }

    /// Runs `framehive import-log` with `arguments` on the state folder of the imports
    /// (CLI-009).
    pub(crate) fn import_log(&self, arguments: &[&str]) -> Output {
        self.binary()
            .arg("import-log")
            .args(arguments)
            .output()
            .unwrap()
    }

    /// The home folder of the profile runs (CLI-010), below the root, so no test reads
    /// the real home folder.
    pub(crate) fn home(&self) -> PathBuf {
        self.root.path().join("home")
    }

    /// The configuration folder of CLI-010 for [`Folders::home`] on this platform, with
    /// `XDG_CONFIG_HOME` below it (macOS ignores it).
    pub(crate) fn configuration_folder(&self) -> PathBuf {
        if cfg!(target_os = "macos") {
            self.home().join("Library/Application Support/framehive")
        } else {
            self.home().join(".config/framehive")
        }
    }

    pub(crate) fn profiles_folder(&self) -> PathBuf {
        self.configuration_folder().join("profiles")
    }

    /// Writes `text` as the profile `<name>.yaml` and returns its path.
    pub(crate) fn write_profile(&self, name: &str, text: &[u8]) -> PathBuf {
        let path = self.profiles_folder().join(format!("{name}.yaml"));
        fs::create_dir_all(self.profiles_folder()).unwrap();
        fs::write(&path, text).unwrap();
        path
    }

    /// Runs `framehive` with `arguments` in the environment of [`Folders::binary`].
    pub(crate) fn framehive(&self, arguments: &[&str]) -> Output {
        self.framehive_command(arguments).output().unwrap()
    }

    /// The command of [`Folders::framehive`], for a test that changes its environment.
    pub(crate) fn framehive_command(&self, arguments: &[&str]) -> Command {
        let mut command = self.binary();
        command.args(arguments).env("NO_COLOR", "1");
        command
    }

    /// The binary with an environment of its own: only `PATH` comes from the machine,
    /// and `HOME`, `XDG_CONFIG_HOME` and `XDG_STATE_HOME` are below the root. Every test
    /// builds its command from here (`cargo xtask check-test-isolation`).
    pub(crate) fn binary(&self) -> Command {
        self.isolated(BINARY)
    }

    /// Like [`Folders::binary`] for `program`, a shell that then starts the binary.
    pub(crate) fn isolated(&self, program: &str) -> Command {
        let mut command = Command::new(program);
        command
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("TZ", "UTC")
            .env("HOME", self.home())
            .env("XDG_CONFIG_HOME", self.home().join(".config"))
            .env("XDG_STATE_HOME", self.root.path().join("state"));
        command
    }

    fn import_command(&self, destination: &Path, options: &[&str]) -> Command {
        let mut arguments = vec![
            "import".to_owned(),
            self.source().display().to_string(),
            "--destination".to_owned(),
            destination.display().to_string(),
        ];
        arguments.extend(options.iter().map(|option| (*option).to_owned()));
        let mut command = self.binary();
        command.args(arguments);
        command
    }
}

/// Adds a source folder `card` below the root, with a picture captured at
/// 2026-10-17 14:05:09 for each of `names`; each picture's content is its own.
pub(crate) fn card(folders: &Folders, card: &str, names: &[&str]) {
    let folder = folders.root.path().join(card);
    fs::create_dir_all(&folder).unwrap();
    for name in names {
        fs::write(folder.join(name), picture(name)).unwrap();
    }
}

/// A folder below the port drivers of the Nix shell's libgphoto2 (`flake.nix`).
pub(crate) fn iolib_folder(name: &str) -> PathBuf {
    PathBuf::from(std::env::var_os("FRAMEHIVE_TEST_IOLIBS").unwrap()).join(name)
}

/// A picture that differs from every other by `name`, after the end of its image.
pub(crate) fn picture(name: &str) -> Vec<u8> {
    let mut bytes = photo();
    bytes.extend(name.as_bytes());
    bytes
}

/// Runs `framehive import <arguments>` in the root folder, so the sources are named
/// relative to it as the user would give them.
pub(crate) fn import_in_root(folders: &Folders, arguments: &[&str]) -> Output {
    let mut line = vec!["import"];
    line.extend(arguments);
    folders
        .framehive_command(&line)
        .current_dir(folders.root.path())
        .output()
        .unwrap()
}

pub(crate) fn photo() -> Vec<u8> {
    photo_taken_at(CAPTURE_TIME)
}

/// A picture captured at `time`, written as `2026:10:19 09:00:00`.
pub(crate) fn photo_taken_at(time: &str) -> Vec<u8> {
    jpeg(
        &Tiff::new(ByteOrder::LittleEndian)
            .with_exif_text(DATE_TIME_ORIGINAL, time)
            .to_bytes(),
    )
}

pub(crate) fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

pub(crate) fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

pub(crate) fn lines(output: &Output) -> Vec<String> {
    stdout(output).lines().map(str::to_owned).collect()
}

/// The summary line of a run (CLI-001); the format readiness (CLI-007) follows it.
pub(crate) fn summary_line(output: &Output) -> String {
    lines(output)
        .into_iter()
        .find(|line| line.contains(" already imported, "))
        .unwrap_or_default()
}

pub(crate) fn has_line(output: &Output, line: &str) -> bool {
    lines(output).iter().any(|printed| printed == line)
}

pub(crate) fn has_line_starting_with(output: &Output, start: &str) -> bool {
    lines(output)
        .iter()
        .any(|printed| printed.starts_with(start))
}

/// Creates `folder` with folders nested in it so deep that the path of the deepest is
/// longer than the system opens (4096 bytes on Linux, 1024 on macOS). Listing it fails
/// for every user; root would list a folder regardless of its mode.
pub(crate) fn add_folder_nested_too_deep(folder: &Path) {
    // 17 levels of the longest file name, 255 bytes, exceed 4096 bytes.
    let levels = 17;
    let mut short = folder.to_path_buf();
    let mut short_levels = Vec::new();
    for _ in 0..levels {
        short.push("d");
        short_levels.push(short.clone());
    }
    fs::create_dir_all(&short).unwrap();
    // Renaming the deepest folder first keeps every path a call gets short enough.
    let long_name = "d".repeat(255);
    for level in short_levels.iter().rev() {
        fs::rename(level, level.with_file_name(&long_name)).unwrap();
    }
    let deepest = (0..levels).fold(folder.to_path_buf(), |path, _| path.join(&long_name));
    assert!(
        fs::read_dir(&deepest).is_err(),
        "{} can be listed",
        deepest.display()
    );
}
