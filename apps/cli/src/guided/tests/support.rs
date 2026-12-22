// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! A scripted terminal for the golden tests: memory file system, memory device source,
//! a manual clock and a list of input steps.

use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use adapter_xmp::QuickXml;
use devices::testing::MemoryDeviceSource;
use domain::testing::ManualClock;
use domain::{Timestamp, UtcOffset};
use files::FreeSpace;
use files::testing::{FnvHasher, ManualTimer, MemoryCameras, MemoryFileSystem, MemoryFreeSpace};
use history::{ImportHistory, testing::MemoryImportHistory};
use import::{ImportMetadata, ImportPorts, RecentJobCodes, ReservedTargetNames, SessionSequence};
use naming::{NameTemplate, testing::MemorySequenceCounters};

use super::hooked::HookedFileSystem;
use super::shared::{HarnessCameras, Screen, Shared};
use crate::guided::dialog::Dialog;
use crate::guided::events::{Event, EventSource};
use crate::guided::state::{RememberedState, load_state, save_state, state_file};
use crate::guided::{Environment, Ports};
use crate::paths::PathError;

/// The home folder of the tests.
pub(super) const HOME: &str = "/home/ada";
/// The default destination for that home folder.
pub(super) const PICTURES: &str = "/home/ada/Pictures";
/// The folder cards are mounted in.
pub(super) const MEDIA: &str = "/run/media/ada";
/// 2026-10-17 14:05:09 UTC.
pub(super) const OCTOBER_17: i64 = 1_792_245_909;
/// 2026-10-19 10:00:00 UTC.
pub(super) const OCTOBER_19: i64 = 1_792_404_000;
pub(super) const PRESET_1: &str = "{date:%Y}/{date:%Y-%m-%d}/{name}.{ext}";
pub(super) const PRESET_2: &str = "{date:%Y}/{date:%Y-%m-%d}_{job}/{name}.{ext}";
pub(super) const PRESET_3: &str = "{date:%Y}/{date:%Y-%m}/{date:%Y%m%d}_{number:4}.{ext}";

/// One step of the person at the terminal.
pub(super) enum Step {
    /// Types a line and Enter.
    Line(&'static str),
    /// Waits a poll interval without typing.
    Tick,
    /// Presses Ctrl+D.
    End,
    InvalidLine,
    Fail(&'static str),
    /// Inserts the card with this name.
    Insert(&'static str),
    /// Pulls the card with this name.
    Remove(&'static str),
    /// Changes the world, for example connects or disconnects a camera.
    Call(fn(&Harness)),
}

/// What the dialog wrote.
pub(super) struct Transcript {
    /// Standard output, with the typed lines echoed as a terminal shows them.
    pub(super) output: String,
    /// Standard error.
    pub(super) warnings: String,
    pub(super) input_error: Option<String>,
}

/// The mount point of the card `name`.
pub(super) fn mount(name: &str) -> PathBuf {
    Path::new(MEDIA).join(name)
}

/// A change of the world after this many copies into the library.
pub(super) type AfterCopies = (usize, fn(&Harness));

/// The world of one golden test. The import job reads and writes it on the worker
/// thread while the dialog waits for its answer (IMPORT-015), so it is shared and
/// every part that changes is behind a lock.
#[derive(Clone)]
pub(super) struct Harness {
    world: Arc<World>,
    pub(super) counters: Arc<MemorySequenceCounters>,
    pub(super) session: Arc<SessionSequence>,
    /// The import history, kept across the runs of this harness as the history in the
    /// state folder is kept across program runs.
    pub(super) history: Arc<dyn ImportHistory + Send + Sync>,
    pub(super) metadata: ImportMetadata,
    /// The locations every file must be verified in before the verdict is OK.
    pub(super) minimum_verified_locations: usize,
    /// The job gap; off unless a test sets it, so a card of several days is one job.
    pub(super) job_gap_minutes: u32,
    /// The free space of the destinations; unlimited unless a test sets it.
    pub(super) free_space: Arc<dyn FreeSpace + Send + Sync>,
    /// Resolves a folder to its canonical path; the paths of the memory file system are
    /// canonical already, so it returns them unchanged unless a test replaces it.
    pub(super) resolve_folder: fn(&Path) -> Result<PathBuf, PathError>,
}

/// The part of the harness that the dialog and the import job share.
pub(super) struct World {
    pub(super) memory: MemoryFileSystem,
    pub(super) clock: Arc<ManualClock>,
    pub(super) devices: MemoryDeviceSource,
    /// Measures the stall limit of the sources; time passes on it only when a test says so.
    pub(super) timer: Arc<ManualTimer>,
    /// The connected cameras; steps replace them as cameras come and go.
    pub(super) cameras: Shared<MemoryCameras>,
    /// The storage of the test camera, shared with the cameras it is connected as.
    pub(super) camera_storage: MemoryFileSystem,
    /// After this many copies into the library, this happens, for example a camera is
    /// disconnected.
    pub(super) after_copies: Shared<Option<AfterCopies>>,
    /// Each copy into the library advances the clock this much.
    pub(super) time_per_copy: Shared<Duration>,
    /// After this many copies, the next read of a card pulls it and fails.
    pub(super) pull_after_copies: Shared<Option<usize>>,
    pub(super) copies: Shared<usize>,
    /// The card that was pulled during a read, unreadable until inserted again.
    pub(super) pulled: Shared<Option<PathBuf>>,
    /// Sizes that the file system reports instead of the real ones.
    pub(super) sizes: Shared<HashMap<PathBuf, u64>>,
}

impl Deref for Harness {
    type Target = World;

    fn deref(&self) -> &World {
        &self.world
    }
}

impl Harness {
    pub(super) fn new() -> Self {
        let memory = MemoryFileSystem::new();
        memory.add_folder(Path::new(HOME));
        let world = World {
            memory,
            clock: Arc::new(ManualClock::new(
                Timestamp::from_unix_seconds(OCTOBER_19 + 86_400),
                UtcOffset::UTC,
            )),
            devices: MemoryDeviceSource::new(),
            timer: Arc::new(ManualTimer::new()),
            cameras: Shared::new(MemoryCameras::new()),
            camera_storage: MemoryFileSystem::new(),
            after_copies: Shared::new(None),
            time_per_copy: Shared::new(Duration::ZERO),
            pull_after_copies: Shared::new(None),
            copies: Shared::new(0),
            pulled: Shared::new(None),
            sizes: Shared::new(HashMap::new()),
        };
        Harness {
            world: Arc::new(world),
            counters: Arc::new(MemorySequenceCounters::new()),
            session: Arc::new(SessionSequence::new()),
            history: Arc::new(MemoryImportHistory::new()),
            metadata: ImportMetadata::default(),
            minimum_verified_locations: 2,
            job_gap_minutes: 0,
            free_space: Arc::new(MemoryFreeSpace::unlimited()),
            resolve_folder: |folder| Ok(folder.to_path_buf()),
        }
    }

    /// The state file for the home folder, without `XDG_STATE_HOME`.
    pub(super) fn state_file() -> PathBuf {
        state_file(None, Path::new(HOME))
    }

    /// Adds a file to the card `card` at `path` below its mount point.
    pub(super) fn add_file(&self, card: &str, path: &str, content: &[u8], unix_seconds: i64) {
        let modified = Timestamp::from_unix_seconds(unix_seconds);
        self.memory
            .add_file(&mount(card).join(path), content, modified);
    }

    /// Makes the file system report `size` for the file at `path` on `card`.
    pub(super) fn pretend_size(&self, card: &str, path: &str, size: u64) {
        self.sizes.borrow_mut().insert(mount(card).join(path), size);
    }

    /// Inserts the card `name` before the dialog starts.
    pub(super) fn insert(&self, name: &str) {
        self.memory.add_folder(&mount(name).join("DCIM"));
        self.devices.insert_card(mount(name));
    }

    /// Writes a state file with these answers.
    pub(super) fn remember(
        &self,
        destination: Option<&str>,
        template: Option<&str>,
        job_codes: &[&str],
    ) {
        let state = RememberedState {
            destination: destination.map(PathBuf::from),
            template: template.map(|text| NameTemplate::parse(text).unwrap()),
            job_codes: RecentJobCodes::from_stored(job_codes),
            ..RememberedState::default()
        };
        save_state(&self.memory, &Self::state_file(), &state, 7).unwrap();
    }

    /// Adds the backup destinations `backups` to the remembered answers (CLI-006).
    pub(super) fn remember_backups(&self, backups: &[&str]) {
        let mut state = load_state(&self.memory, &Self::state_file()).state;
        state.backups = backups.iter().map(PathBuf::from).collect();
        save_state(&self.memory, &Self::state_file(), &state, 7).unwrap();
    }

    /// The remembered answers as the state file holds them.
    pub(super) fn state_text(&self) -> String {
        String::from_utf8(self.memory.content(&Self::state_file()).unwrap_or_default()).unwrap()
    }

    /// Runs the dialog through `steps`; once they are used up, the input ends.
    pub(super) fn run(&self, steps: Vec<Step>) -> Transcript {
        let import = ImportPorts {
            file_system: Arc::new(HookedFileSystem {
                harness: self.clone(),
            }),
            hasher: Arc::new(FnvHasher),
            clock: Arc::clone(&self.clock) as _,
            counters: Arc::clone(&self.counters) as _,
            session: Arc::clone(&self.session),
            history: Arc::clone(&self.history),
            free_space: Arc::clone(&self.free_space),
            reserved_names: Arc::new(ReservedTargetNames::new()),
            xml_syntax: Arc::new(QuickXml::new()),
            timer: Arc::clone(&self.timer) as _,
        };
        let ports = Ports {
            import: &import,
            devices: &self.devices,
            cameras: &HarnessCameras { harness: self },
            resolve_folder: self.resolve_folder,
        };
        let environment = Environment {
            home: PathBuf::from(HOME),
            current_folder: PathBuf::from("/tmp/work"),
            state_file: Self::state_file(),
            state_folder: Self::state_file().parent().unwrap().to_path_buf(),
            metadata: self.metadata.clone(),
            minimum_verified_locations: self.minimum_verified_locations,
            job_gap_minutes: self.job_gap_minutes,
            color: false,
        };
        let screen = Rc::new(RefCell::new(Vec::new()));
        let mut events = ScriptedEvents {
            harness: self,
            steps: steps.into(),
            screen: Rc::clone(&screen),
        };
        let mut output = Screen(Rc::clone(&screen));
        let mut warnings = Vec::new();
        let input_error =
            Dialog::start(ports, environment, &mut events, &mut output, &mut warnings).run();
        let output = String::from_utf8(screen.borrow().clone()).unwrap();
        Transcript {
            output,
            warnings: String::from_utf8(warnings).unwrap(),
            input_error,
        }
    }
}

struct ScriptedEvents<'h> {
    harness: &'h Harness,
    steps: VecDeque<Step>,
    screen: Rc<RefCell<Vec<u8>>>,
}

impl EventSource for ScriptedEvents<'_> {
    fn next_event(&mut self) -> Event {
        while let Some(step) = self.steps.pop_front() {
            match step {
                Step::Line(line) => {
                    self.screen
                        .borrow_mut()
                        .extend_from_slice(format!("{line}\n").as_bytes());
                    return Event::Line(line.to_owned());
                }
                Step::Tick => return Event::Tick,
                Step::End => return Event::End,
                Step::InvalidLine => return Event::Invalid,
                Step::Fail(reason) => return Event::Failed(reason.to_owned()),
                Step::Insert(name) => {
                    self.harness.pulled.borrow_mut().take();
                    self.harness.devices.insert_card(mount(name));
                }
                Step::Remove(name) => self.harness.devices.remove(&mount(name)),
                Step::Call(change) => change(self.harness),
            }
        }
        Event::End
    }
}
