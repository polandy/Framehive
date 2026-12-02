# CLI-026 – `framehive state export` and `framehive state import`

- Status: implemented
- Module: cli (`apps/cli`)
- Origin: N3
- Depends on: CLI-004, CLI-008, CLI-019

## Purpose

A lost state folder loses the import history, so the next import copies every file of a
card again as a duplicate. The state folder is easy to back up as a whole, so Framehive
documents what it holds and gives two commands that copy it out and back in. Rebuilding
the history from the sidecars is a separate spec.

## Behaviour

```
framehive state export <folder>
framehive state import [--replace] <folder>
```

The state folder is the one of CLI-008. On Linux it is `$XDG_STATE_HOME/framehive`, or
`~/.local/state/framehive`; on macOS it is the configuration folder,
`~/Library/Application Support/framehive` (ADR 0051). The state files are
`import-history.sqlite`, `sequence-counters.txt` and `guided-import.txt`; the other
files of the folder are not state and are never copied.

**export** copies the state files that exist into `<folder>`, creating it with its
parents when missing, and prints `exported <n> files to <folder>`. A `<folder>` that
holds any file is refused, so an earlier export is never mixed with this one. An import
that is running is refused: a `-wal` file next to the history means the history is open.
A state folder without any state file exports nothing and says so.

**import** copies the state files of `<folder>` into the state folder, creating it when
missing, and prints `imported <n> files from <folder>`. A `<folder>` without a state
file, or whose `import-history.sqlite` is not a SQLite database, is refused before
anything is written. When the state folder holds a state file already, nothing is
copied unless `--replace` is given. Each file is written under a temporary name and
renamed, so a failed import never leaves half a file.

Errors print `error: <message>` with the reason in the words of CLI-019 and exit with 2
when the command did not start (unknown state folder, refused folder, running import)
and with 1 when a file could not be copied. Success exits with 0.

## Acceptance criteria

### CLI-026.1 – `state export` copies the state files
- **Given** a state folder with the three state files and a file `notes.txt`
- **When** `framehive state export <folder>` runs with a missing `<folder>`
- **Then** `<folder>` holds the three state files with their content and not
  `notes.txt`, standard output is `exported 3 files to <folder>`, and the exit code is 0

### CLI-026.2 – `state export` refuses a folder that holds files
- **Given** a `<folder>` with a file in it
- **When** `framehive state export <folder>` runs
- **Then** nothing is written, standard error has `error: <folder> holds files already`,
  and the exit code is 2

### CLI-026.3 – `state export` refuses an open history
- **Given** an `import-history.sqlite-wal` next to the history
- **When** `framehive state export <folder>` runs
- **Then** nothing is written, standard error has `error: the import history is in use`,
  and the exit code is 2

### CLI-026.4 – `state import` restores the state files
- **Given** an export of a state folder, and an empty state folder
- **When** `framehive state import <folder>` runs
- **Then** the state folder holds the files with their content, standard output is
  `imported 3 files from <folder>`, and the exit code is 0

### CLI-026.5 – `state import` keeps existing state without `--replace`
- **Given** an export, and a state folder with a `sequence-counters.txt` of its own
- **When** `framehive state import <folder>` runs
- **Then** the counters file is unchanged, standard error has `error: the state folder
  holds state already; give --replace to overwrite it`, and the exit code is 2; with
  `--replace` the counters file has the exported content and the exit code is 0

### CLI-026.6 – `state import` refuses a folder that is not an export
- **Given** a `<folder>` without a state file, and one whose `import-history.sqlite` is
  text
- **When** `framehive state import <folder>` runs for each
- **Then** the state folder is unchanged, standard error names the problem, and the exit
  code is 2

### CLI-026.7 – An import after a restore recognizes the files
- **Given** a state folder restored with `state import` from the export of a state
  folder that holds an import of a source
- **When** `framehive import` runs for the same source
- **Then** every file is skipped as imported before (CLI-008)

### CLI-026.8 – The state folder on macOS is the configuration folder
- **Given** a home folder with state files in `~/Library/Application Support/framehive`
  on macOS, or in `~/.local/state/framehive` on Linux, and no `XDG_STATE_HOME`
- **When** `framehive state export <folder>` runs
- **Then** `<folder>` holds those files, and on macOS also with `XDG_STATE_HOME` set

## Out of scope

- Rebuilding the import history from sidecars (own spec).
- Moving an existing macOS state folder from `~/.local/state/framehive`: there are no
  users yet (ADR 0051).
- Archives (`.tar`, `.zip`): the export is a folder, so no dependency is needed.

## History

| Date | Change |
|---|---|
| 2026-12-02 | Initial draft; owner decision E5, step one |
