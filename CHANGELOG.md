<!--
SPDX-FileCopyrightText: 2026 Framehive contributors
SPDX-License-Identifier: GPL-3.0-or-later
-->

# Changelog

All user-visible changes are listed here, and versions follow
[Semantic Versioning](https://semver.org/). From 0.1.0 on, release-please writes this
file from the Conventional Commits on `main`; never edit it by hand (ADR 0045). The
0.1.0 notes were written by hand in the
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) format.

## [0.1.8](https://github.com/polandy/Framehive/compare/v0.1.7...v0.1.8) (2026-12-22)


### Features

* **metadata:** read capture dates of MOV, MP4 and M4V videos ([#237](https://github.com/polandy/Framehive/issues/237)) ([8a75fe4](https://github.com/polandy/Framehive/commit/8a75fe45025a66fdf083762427c3abf7a2831475))


### Bug Fixes

* **deps:** update crates past RustSec advisories and yanked releases ([#258](https://github.com/polandy/Framehive/issues/258)) ([3b9d599](https://github.com/polandy/Framehive/commit/3b9d599c075ea0d11cd9dcbf5753caa328475a5f))

## [0.1.7](https://github.com/polandy/Framehive/compare/v0.1.6...v0.1.7) (2026-12-04)


### Features

* **cli:** job groups in the guided import ([#255](https://github.com/polandy/Framehive/issues/255)) ([3621422](https://github.com/polandy/Framehive/commit/36214229371199cac9b43b9407d0b959085f59ca))
* **cli:** show and import job groups in the import command ([#253](https://github.com/polandy/Framehive/issues/253)) ([928c65b](https://github.com/polandy/Framehive/commit/928c65b1e4d81281217dd8181750b3dcd3e89e70))
* **import:** add the first Slint import screen on the import service ([#252](https://github.com/polandy/Framehive/issues/252)) ([e0bec3e](https://github.com/polandy/Framehive/commit/e0bec3eec46b015a08f39128fcd3286e162ce6b2))

## [0.1.6](https://github.com/polandy/Framehive/compare/v0.1.5...v0.1.6) (2026-12-04)


### Features

* **gui:** scaffold the Slint dependency, ui-kit and apps/gui ([#249](https://github.com/polandy/Framehive/issues/249)) ([8ce5213](https://github.com/polandy/Framehive/commit/8ce5213c3cd2c40deda6684382ef91d79cd9145c))
* **import:** pure job detector and job_gap_minutes profile key ([#245](https://github.com/polandy/Framehive/issues/245)) ([71972d5](https://github.com/polandy/Framehive/commit/71972d532bf953201ecc79aed736ffd447162408))


### Bug Fixes

* **ci:** make dependabot auto-merge fail closed ([#242](https://github.com/polandy/Framehive/issues/242)) ([2e922bc](https://github.com/polandy/Framehive/commit/2e922bcf05f6ead40da916fd9cc0f1e9e655a77e))

## [0.1.5](https://github.com/polandy/Framehive/compare/v0.1.4...v0.1.5) (2026-12-03)


### Bug Fixes

* small code findings from the review ([#231](https://github.com/polandy/Framehive/issues/231)) ([8ba36cc](https://github.com/polandy/Framehive/commit/8ba36ccd2d8979d460cff6488bb1c02c5663ea46))
* **xmp:** always write the xpacket wrapper and keep rdf:about ([#235](https://github.com/polandy/Framehive/issues/235)) ([2494482](https://github.com/polandy/Framehive/commit/2494482b3598f924c189047d849db3dc78b39393))

## [0.1.4](https://github.com/polandy/Framehive/compare/v0.1.3...v0.1.4) (2026-12-03)


### Bug Fixes

* **cli:** polish the terminal output ([#230](https://github.com/polandy/Framehive/issues/230)) ([d25904b](https://github.com/polandy/Framehive/commit/d25904b067a8facb9f445685a0963dd5e6b0461c))
* **cli:** small CLI UX fixes from the review ([#228](https://github.com/polandy/Framehive/issues/228)) ([2014eaf](https://github.com/polandy/Framehive/commit/2014eaffd647a2ba9cf76402a863b1e705d50076))

## [0.1.3](https://github.com/polandy/Framehive/compare/v0.1.2...v0.1.3) (2026-12-03)


### Features

* **state:** export and import the state folder, and keep macOS state with the configuration ([#218](https://github.com/polandy/Framehive/issues/218)) ([034cf99](https://github.com/polandy/Framehive/commit/034cf99f5152fbfbb68a9dd11701e3990bf6a9d8))


### Bug Fixes

* **ci:** turn main green again ([#212](https://github.com/polandy/Framehive/issues/212)) ([ed24e11](https://github.com/polandy/Framehive/commit/ed24e110e606300e1e649fcfb5ad4d88a106ef0c))
* **cli:** escape control characters in names from a card before printing ([#211](https://github.com/polandy/Framehive/issues/211)) ([fcd1b9d](https://github.com/polandy/Framehive/commit/fcd1b9de6560422dd8cb9144139cd8008e570474))
* **fs:** rename without overwrite atomically with renameat2 and renamex_np ([#213](https://github.com/polandy/Framehive/issues/213)) ([c704b61](https://github.com/polandy/Framehive/commit/c704b6117d76e78b92bb9f0ef5c9e2a6baa02183))
* **import:** honest format verdict ([#209](https://github.com/polandy/Framehive/issues/209)) ([6434d44](https://github.com/polandy/Framehive/commit/6434d447b3271e70a36822ecdcc3d7c488ee512f))
* **import:** keep the copy in the history when its sidecar fails, and recheck the rendered member in remove-raws ([#215](https://github.com/polandy/Framehive/issues/215)) ([6413456](https://github.com/polandy/Framehive/commit/641345617d2198739defe16b3cade31a08cb07fd))
* **import:** name OS reasons in plain words in the import reports ([#222](https://github.com/polandy/Framehive/issues/222)) ([72baf3e](https://github.com/polandy/Framehive/commit/72baf3ec05c6a28cc2fb5c0336d49e8e4ae596d4))

## [0.1.2](https://github.com/polandy/Framehive/compare/v0.1.1...v0.1.2) (2026-11-20)


### Features

* **xtask:** require a system test for every CLI criterion and show test levels ([#192](https://github.com/polandy/Framehive/issues/192)) ([cf32a48](https://github.com/polandy/Framehive/commit/cf32a48df5023746effccb398f3ea3e7304d1a3b))


### Bug Fixes

* **files:** wait for a guarded file's close, so a released camera is free (CLI-014.7, .8) ([#183](https://github.com/polandy/Framehive/issues/183)) ([8d0c01f](https://github.com/polandy/Framehive/commit/8d0c01feca61429fdf066334dbe92877c7472f09))
* **gphoto2:** ask a camera for its storages before listing its root, so one that stops answering is seen (CLI-014.10) ([#185](https://github.com/polandy/Framehive/issues/185)) ([0971dd6](https://github.com/polandy/Framehive/commit/0971dd64a7cc76dca4920a4e709efbc8212063b5))

## [0.1.1](https://github.com/polandy/Framehive/compare/v0.1.0...v0.1.1) (2026-11-19)


### Features

* **cli:** read the guided import's scan and plan through the stall guard (IMPORT-022) ([#166](https://github.com/polandy/Framehive/issues/166)) ([9831201](https://github.com/polandy/Framehive/commit/9831201fc811c915b1db59f5d22a01eb00a44ec4))
* **cli:** show examples, folders and exit codes in the help, and add keep-raw --dry-run (E27) ([#150](https://github.com/polandy/Framehive/issues/150)) ([03713d9](https://github.com/polandy/Framehive/commit/03713d998063b6332d3deaf20ee98ccf287f876e))
* **cli:** write diagnostic lines with tracing and add --verbose (E28, E17) ([#131](https://github.com/polandy/Framehive/issues/131)) ([c3cce78](https://github.com/polandy/Framehive/commit/c3cce78a33600151d92fe6ccef6aabd725403e6a))
* **files:** add StallGuard, the stall limit of a source (ADR 0049) ([#162](https://github.com/polandy/Framehive/issues/162)) ([af6fef5](https://github.com/polandy/Framehive/commit/af6fef5477b140f64818981cc2afb085dd1c382f))
* **files:** add the Timer port, ManualTimer and adapter-timer (ADR 0049) ([#161](https://github.com/polandy/Framehive/issues/161)) ([345a053](https://github.com/polandy/Framehive/commit/345a053134f80c678d6ab737f500ab659a366aa7))
* **import:** read each source through a stall guard (IMPORT-022) ([#164](https://github.com/polandy/Framehive/issues/164)) ([85e6bf7](https://github.com/polandy/Framehive/commit/85e6bf7eb2297200392548e9a437710834fd325e))


### Bug Fixes

* build the Nix package again and smoke-test each release on Linux and macOS (E29, E33) ([#137](https://github.com/polandy/Framehive/issues/137)) ([1f85a37](https://github.com/polandy/Framehive/commit/1f85a3759dee20d9ce636c33d331bb2d1370c41c))
* **cli:** name system reasons in plain words and add the missing hints (E26) ([#130](https://github.com/polandy/Framehive/issues/130)) ([aa932d8](https://github.com/polandy/Framehive/commit/aa932d8a15a2af6a830526ced1dd0b778723e23b))
* **files:** read the verified copy back from the storage device (E2) ([#136](https://github.com/polandy/Framehive/issues/136)) ([57162cf](https://github.com/polandy/Framehive/commit/57162cfa9a1d82b498bf8d897a610a8704be4e8e))
* **fs:** take the rename without hard links only on EPERM and test failed writes on disk (E7, E19) ([#139](https://github.com/polandy/Framehive/issues/139)) ([973fc6d](https://github.com/polandy/Framehive/commit/973fc6db3b2bd7c732769dc6340335c9baef4e50))
* **import:** count a backup made before only while it is still on disk (E1) ([#124](https://github.com/polandy/Framehive/issues/124)) ([4cb4890](https://github.com/polandy/Framehive/commit/4cb489005b712584a02f61cb3dbbe8c8da224fa8))
* **import:** warn about a backup on the same file system as the library (E8) ([#145](https://github.com/polandy/Framehive/issues/145)) ([356b1db](https://github.com/polandy/Framehive/commit/356b1dba256d070fe58f3260a53a6bcb6d047acb))
* keep foreign trash folders, path separators and oversized RAWs out (E9, E10, E11) ([#143](https://github.com/polandy/Framehive/issues/143)) ([6bb88e0](https://github.com/polandy/Framehive/commit/6bb88e0c072cfcd66b99fab080aaf8f04ba960c2))
* **library:** check each asset again before Remove RAWs moves its RAW (E5) ([#135](https://github.com/polandy/Framehive/issues/135)) ([63ebb9d](https://github.com/polandy/Framehive/commit/63ebb9d3f5c5960583aa51508a6b0ee833e5b13e))
* refuse remove-raws without an answer and stop swallowing errors (E25, E12, E13) ([#129](https://github.com/polandy/Framehive/issues/129)) ([7a9c3a6](https://github.com/polandy/Framehive/commit/7a9c3a667c7d071279a90041568b0211ded2ff35))
* save the guided state atomically and bound XMP parsing and .part links (E4, E3, E6) ([#127](https://github.com/polandy/Framehive/issues/127)) ([da58158](https://github.com/polandy/Framehive/commit/da581580a4a72d9a3dee3dd1a3c6d1c14727c736))

## [0.1.0]

### Added

- `framehive library keep-raw <file>... [--off]` marks the assets of the files Keep RAW
  in every member's sidecar, and `framehive library remove-raws <folder> [--dry-run]`
  shows what Remove RAWs would free, asks, and moves the RAWs of the other RAW + JPEG
  assets to the trash of the system (CLI-018).
- The `library` module: it groups a folder's files into assets (LIBRARY-001), writes
  the Keep RAW marker into the sidecar of every member of an asset, and plans and runs
  Remove RAWs on the `Trash` port, keeping a shared sidecar and reporting every file it
  could not move (LIBRARY-002).
- `XmpPacket::is_rejected` reads a rejected photo as `xmp:Rating` -1, as Lightroom,
  darktable and digiKam write it (ADR 0044).
- A `Trash` port in `files` with two adapters: the freedesktop.org trash on Linux, in
  own code, and the macOS Trash through `NSFileManager`, so Finder can put a file back.
  `testing::MemoryTrash` and the conformance suite `testing::check_trash` come with it
  (ADR 0043). Remove RAWs will use it (LIBRARY-002).
- Repository scaffold: Cargo workspace with the `domain` and `kernel` crates, pinned
  Rust toolchain, Nix development shell, and REUSE-compliant licensing
  (GPL-3.0-or-later).
- `cargo xtask ci` with the file, architecture, dependency and specification checks.
- Public API snapshots of `kernel` and the services: `cargo xtask check-public-api`
  fails on an API change without an updated `public-api.txt` and a changelog entry,
  and `cargo xtask public-api` writes the snapshots (ADR 0038).
- Reproducible release builds: `cargo xtask build-release` builds the `framehive`
  command with `SOURCE_DATE_EPOCH` and `--remap-path-prefix`, and
  `cargo xtask check-reproducible` in CI builds it twice from different directories
  and requires equal binaries on Linux (ADR 0007).
- Coverage-guided fuzzing of the EXIF parser: the fuzz crate in `fuzz/`, the
  `nix develop .#fuzz` shell with a pinned nightly toolchain, `cargo xtask fuzz` and a
  nightly workflow (ADR 0037).
- `{camera}` name template token: the camera model from the EXIF, cleaned for file
  names, or `Unknown camera` (IMPORT-021). `{camera}` is no longer an unknown token. The `metadata` service gains
  `read_camera_model`, and `naming::AssetValues` the field `camera_model`.
- Name templates (IMPORT-001): the import plan gives each imported file its folders
  and name from a name template, keeps the files of one asset together, and marks
  files that cannot be named or are dated by their modification time.
- Import run: the import scans a source folder with all its subfolders and lists what
  it leaves out and why (IMPORT-005), dates each file by its capture time or else its
  modification time, resolves name conflicts and skips files already imported
  (IMPORT-003), treating names that differ only in case or Unicode normalization form
  as the same name (macOS and SMB shares may store names decomposed), and copies each
  file with a verified copy through a `.part` file (IMPORT-004). A file that fails is
  reported and the import goes on.
- `framehive import <source> --destination <folder>` (CLI-001): imports a folder or a mounted
  memory card into a library folder from the command line, with `--template`,
  `--on-conflict add_suffix|skip|fail` and `--dry-run`. It prints one line per file
  as soon as the file is done and a summary, creates a missing destination, rejects
  a destination inside the source, and exits with 0 (all done), 1 (a file failed or
  a folder could not be read) or 2 (the import did not start).
- Job codes (IMPORT-006): the `{job}` token of a name template inserts a job code,
  and `framehive import --job-code <text>` supplies it. A job code is trimmed and
  must have 1–64 characters, without `/` or control characters, and not dots only. A template with
  `{job}` and no job code, or an invalid job code, stops the command with exit code
  2; a job code the template does not use is accepted with a warning.
- Nix flake package: `nix run . -- import <source> --destination <folder>` runs the
  `framehive` command and `nix profile install .` installs it, built with the pinned
  toolchain.
- Guided import (CLI-002, CLI-003): `framehive` without a subcommand starts a line-based
  dialog in the terminal. It asks once for the library folder, waits for a memory
  card, offers three template presets with a preview of the card's first files, asks
  for a job code only when the template has `{job}`, and shows a plan summary before
  it imports with a progress line. It reports failed and skipped files, offers to
  eject the card, and stops between files when the card is pulled, going on when it
  is inserted again. The library folder, the template and the recent job codes are
  remembered in `$XDG_STATE_HOME/framehive` (IMPORT-006).
- Sequence numbers (IMPORT-002, CLI-004): name templates number assets in shooting
  order with `{seq_session:N}`, `{seq_letters}`, `{seq_today:N}` and
  `{seq_stored:N}`. The imported-today and stored counters are kept in
  `$XDG_STATE_HOME/framehive/sequence-counters.txt` and reserved when an import
  starts, so two imports never share a number; a dry run and the plan summary show the
  numbers without reserving them. Numbers that do not fit the template stop the
  import with a suggested template, and in the guided import lead back to the
  template step. Files imported before get no number (IMPORT-009).
- Backup destinations (IMPORT-007, CLI-005, CLI-006): `framehive import --backup <folder>`,
  repeatable, writes each copied or already imported file to the same path below every
  backup destination as well. The card is read once, every copy is verified on its
  own, and a backup target is never overwritten. The report has one line per backup
  destination for each file and a summary line for each; a failed backup makes the
  exit code 1, and a backup destination that is, contains or lies inside the
  destination, lies inside the source or is given twice stops the command. The guided
  import shows the backup destinations in the plan summary, adds or removes them with
  `b`, remembers them in the state file (now format version 2; version 1 is still
  read), refuses to start with one on the card, and reports failed backups.
- Format readiness (IMPORT-008, CLI-007): after an import, `framehive import` and the
  guided import say whether the source or card can be formatted, that is whether every
  file is verified at the destination and at every backup destination. Otherwise they
  list each file that is not saved, with the number of locations it is verified at, and
  each unreadable or ungrouped entry the scan left out. The guided import shows it before
  the eject question; a dry run shows nothing, and exit codes are unchanged.
- Import history in the import run (IMPORT-009): an import recognizes files it copied
  before by name, size, capture time and checksum, even after they were renamed or
  deleted in the library or the template changed. It does not copy them again, gives
  them no sequence number, reports them as `imported before`, and completes their
  missing backups. Each verified copy is recorded. `framehive import` and the guided
  import keep the history in `import-history.sqlite` in the state folder (CLI-008,
  ADR 0031), so a card imported again is recognized across runs, and an interrupted
  import is resumed by running it again. A history that cannot be used stops the
  import before any file is copied.
- `framehive import-log [<run>|last] [--format text|json|csv]` (CLI-009, IMPORT-010):
  lists the recorded import runs, oldest first, or prints which file of one run went
  where, with its checksum, as text, JSON or RFC 4180 CSV to redirect into a file. It
  reads the import history without creating or changing it.
- Import profiles (IMPORT-011, CLI-010, ADR 0032): `framehive import <source>
  <destination> --profile <name>` takes the backup destinations, the name template,
  the conflict policy and the job code from the YAML file `profiles/<name>.yaml` in the
  configuration folder (`$XDG_CONFIG_HOME/framehive` or `~/.config/framehive` on Linux,
  `~/Library/Application Support/framehive` on macOS). An option given on the command
  line replaces the profile's value, also for lists. A profile is read strictly: an
  unknown key, a wrong type or an invalid value stops the command with the file, line
  and column. `framehive config init` writes a commented example,
  `profiles/example.yaml`, and never replaces an existing one. The JSON Schema
  `schemas/import-profile-v1.json` gives completion in editors.
- Free-space check (IMPORT-012, CLI-011, ADR 0033): `framehive import` and the guided
  import check, before the first folder is created, that each file system can hold
  what the import writes to the destinations on it, counting only the files that are
  not there yet. A short file system is reported with what it needs and has free, and
  the import does not start (exit code 2; in the guided import, Enter does not start
  until `d` or `b` changes a folder). A dry run checks too. When the free space cannot
  be read, a warning says so and the import goes on.
- Video destinations (IMPORT-013, CLI-012): `framehive import --video-destination
  <folder>` and the profile key `video_destination` send videos to a folder of their own,
  and `--video-backup <folder>` (repeatable) and `backup.video_destinations` give them
  their own backup destinations; unset, videos go where photos go. Each video line of
  the report ends with `(video destination)`, the format readiness counts each file's
  own locations, and `framehive import-log` shows a run's video destination. The import
  history moves to layout 2 the first time it is written (ADR 0031).
- Cameras and phones over PTP and MTP (IMPORT-014, CLI-013, ADR 0034):
  `framehive import camera: --destination <folder>` imports from the only connected camera, and
  `camera:<model>` or `camera:<port>` picks one of several; `framehive cameras` lists
  the connected cameras by model and port. Only the `DCIM` folder of each storage is
  scanned; the camera is read through libgphoto2, never written, and released when the
  command ends. A camera that another program holds (the file manager on Linux,
  `ptpcamerad` on macOS) stops the import with exit code 2 and says what to close. A
  camera that shows no storage, such as a locked phone or one set to charge only, also
  stops it with exit code 2 and says to unlock it and choose file transfer.
  After the format readiness, a camera run notes that only the files below `DCIM` were
  checked. The import log names the source `camera:<model>`. A folder whose name starts
  with `camera:` is given as `./camera:…`.
- Cameras in the guided import (CLI-014): `framehive` without a subcommand waits for a
  memory card or camera and offers a camera or phone connected over PTP or MTP like a
  card, by its model. A camera that another program holds or that shows no storage
  says what to do and asks `Try again?`. After the import the dialog asks
  `Release <model>?`. A camera disconnected during the import, or one that stops
  answering, stops the import like a pulled card; connected again, it is imported
  where it stopped without a question.
- Job queue (CORE-007, IMPORT-015, ADR 0035): imports now run as jobs in a job queue
  with one worker thread, first in, first out. `framehive import` and the guided import
  show the same output as before; a pulled card or camera still stops the import.
- Several sources in one command (CLI-015, IMPORT-015, ADR 0036):
  `framehive import <source>... --destination <folder>` imports each source as a job of its
  own. Jobs whose sources are on separate devices and whose destinations share no disk
  run at the same time; the others run one after another. Each job reserves its
  sequence numbers and target names when it is queued, so parallel imports never take
  the same ones. With several sources, each summary follows a line `<source>:`, and
  the exit code is the worst of the sources. A dry run of several sources counts the
  numbers and target names across them in memory (IMPORT-016), so it shows what the
  real run would do, and stores nothing.
- Video name template (IMPORT-018, CLI-012): `framehive import --video-template
  <template>` and the profile key `naming.video_template` name videos by a template of
  their own; unset, videos use the name template. Photos and videos share the conflict
  policy, the job code and one numbering; when both templates have a sequence token,
  they must use the same kind, else the import does not start. The naming service's
  `preview_range` and `reserve_range` take every template of an import, and
  `SequenceKind::token` names a kind in messages.
- XMP packets (CORE-009.1–.14, ADR 0039): `metadata::xmp` reads every RDF form of
  ISO 16684-1 into one model, edits it without losing unknown fields, and writes
  Framehive's canonical form with `xmp:MetadataDate`; `adapter-xmp` provides the XML
  tokens with `quick-xml`. Document type declarations, other encodings than UTF-8 and
  conflicting values are refused. A mutation test and the fuzz target `xmp` check it.
- XMP sidecar files (CORE-010.1–.7, ADR 0040 §1, §7): `metadata::xmp` names sidecars
  as `DSCF0042.RAF.xmp` or `DSCF0042.xmp`, finds both next to a file, and merges into a
  sidecar through a `.part` file and a rename that never replaces a sidecar another
  program created or changed meanwhile, a read-only one, or one it cannot parse. The
  `files` port gains `replace_file`, which keeps the replaced file's permissions.
- Hierarchical keywords in XMP (ADR 0040 §2): `XmpPacket::add_keywords` adds each
  keyword's leaf to `dc:subject`, its levels joined by `|` to `lr:hierarchicalSubject`
  and its path to the `mwg-kw:Keywords` tree, merging levels under the same parent.
  `metadata::testing::RecordedXml` is an `XmlSyntax` test double.
- The import history records a copy's sidecar (`history::SidecarRecord`; IMPORT-019,
  ADR 0031) and moves to layout 3 the first time it is written.
- Metadata at import (IMPORT-019, ADR 0040): an import with a job code or `metadata`
  values writes an XMP sidecar next to each imported photo, with the job code as
  `photoshop:TransmissionReference`, the creators, the copyright with `{year}` and the
  keywords. It is written after the verified copy, read back and compared, written the
  same to each backup, and recorded in the import history. Its name is kept free with
  the file's, so a suffix goes to both and a leftover sidecar is never merged with. A
  sidecar that cannot be written fails its file, which keeps the card from being
  formatted; a re-run that finds the file already imported writes its missing sidecar
  and keeps one that is there. A dry run lists the sidecars it would write.
  `files::testing::MemoryFileSystem` gains `remove_fault`.
  `metadata::xmp` gains `FoundSidecar::nothing` for a sidecar written new and
  `SidecarErrorKind::Differs` for one that does not read back as written.
- Source sidecars (IMPORT-020, ADR 0040 §4, §5): a `.xmp` sidecar on the card comes
  with the file it names and keeps its naming form. Without import values it is copied
  byte for byte; with values, the job code replaces the old one, creators and a
  copyright already there are kept, keywords are added, and unknown fields stay. The
  summary lists each replaced and kept value. A `.xmp` without its file is left out as
  "sidecar without its file", and a sidecar counts as saved only where it was written
  and verified, so either keeps the card from being formatted.
- Sidecars in the report (CLI-017): `framehive import` prints `wrote sidecar` (in a dry
  run `would write sidecar`) under each file that got one, a `replaced` or `kept` line
  for each value a sidecar from the card already had, and `<n> sidecars written` after
  the summary. The guided import shows the creator, copyright and keywords in its plan
  summary and reports the replaced and kept values and the sidecar count.
- Keep RAW marker in XMP (LIBRARY-002, ADR 0042): `XmpPacket::keep_raw` and
  `set_keep_raw` read and write `framehive:KeepRaw`, the field with which the library
  will record which RAWs Remove RAWs leaves alone.

### Changed

- `framehive config init` writes the example profile with `schema_version: 2` and the
  `metadata` keys of IMPORT-019 as comments (CLI-010).
- `framehive import` names its sources and destination as `cp` does (CLI-016,
  ADR 0036): `framehive import <source>... <destination>` keeps working, and the new
  `framehive import --destination <folder> <source>...` makes every folder a source.
  A command without a source or without a destination, or with a camera where the
  destination belongs, stops with exit code 2 and an example.
- **Breaking:** an import profile no longer has the key `destination`; the folder to
  import into is always given on the command line, so a folder's meaning never
  depends on `--profile`. A profile that still has it stops the command with exit
  code 2 and a message at its line (IMPORT-011).

### Fixed

- A sidecar left at a backup destination no longer fails that backup: its name counts
  as taken, so the file takes a suffix at every destination, exactly as for a sidecar
  left at the import destination (IMPORT-007.14). A re-run now writes a sidecar that
  failed only at a backup destination there and records it, so the card can be
  formatted afterwards (IMPORT-007.15).
- A re-run over a card already imported no longer keeps the card for its source `.xmp`
  sidecars: the run reads each one at the file's target and at each backup, and it
  counts as saved where it has the checksum the import history recorded, or, copied
  byte for byte, its source's. Nothing is copied again (IMPORT-020.9, IMPORT-020.10).
  `history::FoundCopy` gains `sidecar`, the sidecar recorded next to the copy.
- The free-space check before an import counts the XMP sidecars it writes, so an
  import that would fill the destination with its sidecars no longer starts
  (IMPORT-012).
- `framehive import-log` no longer leaves the `-wal` and `-shm` files of SQLite next to
  the import history in the state folder (IMPORT-010).
- After an import that found no file, the format readiness no longer counts the video
  backup destinations as locations: with one backup destination and a video backup
  destination of its own, it says "verified in 2 locations", the import destination and
  the backup destination a photo would need (IMPORT-008, IMPORT-013).
- `framehive import` and the guided import no longer create the destination folders
  of an import that does not start because its job, when it starts, finds too little
  free space, for example after another import to the same disk filled it. The import
  run now creates the missing destinations itself, after its free-space check
  (IMPORT-012, CLI-011). `framehive import` reports that shortage with the sizes and
  folders as given, as its first check does.
- Two `framehive config init` commands at the same time no longer damage the example:
  each one writes its own `.part` file, so the second cannot empty the file the
  first one just put in place (CLI-010).
- `framehive import` and the guided import now warn when the import's own check, as
  its job starts, cannot read the free space of a destination that the first check
  could read: `cannot tell the free space at <folder>: <reason>` follows the import's
  summary. A destination is named once (CLI-011).
- A configuration file with `schema_version:` but no value now says that the key needs
  a positive whole number; before, it suggested leaving the required key out (CORE-006).
- `framehive import-log` keeps its text on one line per run and per copy when a path or
  target name contains a line break or another control character: it prints them
  escaped, such as `\n`, as the JSON format does (CLI-009).
- Files already imported are recognized when the destination tells case or Unicode
  normalization forms apart and holds the same name in several spellings, such as
  `Café.JPG` precomposed and decomposed: every spelling is compared, so a photo
  identical to any of them is no longer copied again with a suffix (IMPORT-003).
- Files already imported are recognized when their target folder exists at the
  destination in another case or Unicode normalization form, such as `CAFÉ/` for
  `Café/`, at a destination that tells such names apart (IMPORT-003).
- A file where a folder of a target path should be is found when the import is
  planned: the dry run no longer says it would copy, and both the dry run and the run
  fail the photo with "the target folder <path> is a file" instead of "<folder> does
  not exist". A photo no longer takes the name of a video destination inside the
  import destination that a dry run has not created (IMPORT-017).
