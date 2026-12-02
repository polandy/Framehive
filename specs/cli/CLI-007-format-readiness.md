# CLI-007 – Format readiness in the command line

- Status: implemented
- Module: cli (`apps/cli`)
- Origin: N5, T7
- Depends on: CLI-001, CLI-003, CLI-005, CLI-006, IMPORT-008

## Purpose

After an import, the person wants one clear answer before formatting the memory card:
is every file saved at every destination? `framehive import` and the guided import
print the format readiness (IMPORT-008) as the last lines of their report.

## Behaviour

**Where.** `framehive import` (CLI-001) prints the format readiness on standard output
after the summary line and the backup summary lines (CLI-005). The guided import
(CLI-003, CLI-006) prints it after its report, before the eject question, and also
when no eject is offered because the card is already gone. A dry run prints no format
readiness. When the card is pulled during the import (CLI-003.8), the stopped run prints
no report; the resumed run imports the whole card again, finds the files saved before
as already imported, and its report carries the format readiness for the whole card.

**The block.** The format readiness is its own block, with an empty line before and
after. Its first line is the verdict with the prefix `OK: ` or `STOP: `, bold green or
bold red on a terminal; with `NO_COLOR` set or without a terminal, only the prefix.

**The verdict.** The verdict is `OK` only when every file the scan found is verified in
at least the minimum number of locations (`minimum_verified_locations` of
`config.yaml`, default 2, IMPORT-008.16) and the scan left out nothing but known
non-media files (IMPORT-008.17). With one location the verdict says that there is no
backup, instead of claiming that the card can be formatted.

**The lines.** `<n>` is the number of required locations; a line for an unsaved file names its own (IMPORT-013). `location` is singular when `<n>`
is 1. When the files require different numbers of locations, the two verdict lines name
no number and end with `verified in all its locations.` instead. `framehive import`
says `source`, the guided import says `card`, and a camera is `camera`.

| Line | When |
|---|---|
| `OK: The <noun> can be formatted: every file is verified in <n> locations.` | Every file is verified in at least the minimum, and nothing doubtful was left out |
| `STOP: Verified in 1 location only. There is no backup; formatting leaves a single copy.` | Every file is saved, but there is one required location and the minimum is higher |
| `STOP: Verified in <k> locations only, fewer than the <minimum> required. Formatting leaves too few copies.` | The same, with `<k>` locations (2 or more) |
| `STOP: Do not format the <noun>: not every file is verified in <n> locations.` | A file or folder keeps it from being formatted |
| `STOP: Do not format the <noun>: not every file is verified in all its locations.` | The same, and the files require different numbers of locations |
| `STOP: Do not format the <noun>: the import was stopped.` | The run was stopped |
| `STOP: Do not format the <noun>: the scan left out files that may be photos or videos.` | The scan left out a file or folder that is not a known non-media file |
| `  <source path>: verified in <k> of <n> locations` | After a `STOP` line, for each file that is not saved |
| `  <source path>: left out: <reason>` | After a `STOP` line, for each file or folder left out for a reason that keeps the card, and for each one left out that is not a known non-media file |
| `<m> imported before (not re-checked in the library).` | When files were recognized from the import history: their copy in the library is trusted, not read again (IMPORT-009) |
| `Not saved: <m> left out by the scan.` | When known non-media files were left out |

Paths are relative to the source, as in CLI-001; `<reason>` is the left-out reason of
CLI-001.

The exit codes of CLI-001 and CLI-005 are unchanged. The eject question (CLI-003.6)
defaults to no after a `STOP` verdict.

## Acceptance criteria

### CLI-007.1 – Every file saved
- **Given** the folders and the command of CLI-005.1
- **When** the user runs it
- **Then** the output ends with the block
  `OK: The source can be formatted: every file is verified in 2 locations.`, and the
  exit code is 0

### CLI-007.2 – Without backup destinations
- **Given** a source with `DSCF0001.RAF` and an empty destination
- **When** the user runs `framehive import <source> --destination <destination>`
- **Then** the verdict is
  `STOP: Verified in 1 location only. There is no backup; formatting leaves a single copy.`

### CLI-007.3 – A failed backup is listed
- **Given** the backup conflict of CLI-005.3
- **When** the user runs the command
- **Then** the output ends with
  `STOP: Do not format the source: not every file is verified in 2 locations.` and
  `  DSCF0001.RAF: verified in 1 of 2 locations`, and the exit code is 1

### CLI-007.4 – A skipped file is listed, and the exit code stays 0
- **Given** a name conflict under `--on-conflict skip`, as in CLI-001.4
- **When** the user runs the command
- **Then** the output ends with
  `STOP: Do not format the source: not every file is verified in 1 location.` and
  `  DSCF0001.RAF: verified in 0 of 1 location`, and the exit code is 0

### CLI-007.5 – An unreadable folder is listed
- **Given** a source with `DSCF0001.RAF` and, in `locked`, a path too long to open, as
  in CLI-001.13
- **When** the user runs the command
- **Then** the output ends with
  `STOP: Do not format the source: not every file is verified in 1 location.` and
  `  locked/<path>: left out: <reason>`

### CLI-007.6 – Camera system files are counted
- **Given** a source with `DSCF0001.RAF` and `notes.txt`, and one backup destination
- **When** the user runs the command
- **Then** the output ends with
  `OK: The source can be formatted: every file is verified in 2 locations.` and
  `Not saved: 1 left out by the scan.`

### CLI-007.7 – A dry run prints no format readiness
- **Given** the source of CLI-005.1
- **When** the user runs the command with `--dry-run`
- **Then** the output has no line that starts with `OK: ` or `STOP: `

### CLI-007.8 – The guided import shows it before the eject question
- **Given** a guided import of `EOS_DIGITAL` with one backup destination, in which every
  file is copied and backed up
- **When** the import finishes
- **Then** the dialog prints
  `OK: The card can be formatted: every file is verified in 2 locations.` and then
  `Eject EOS_DIGITAL? [Y/n]: `, each after an empty line

### CLI-007.9 – The guided import lists a file that is not saved
- **Given** a guided import of `EOS_DIGITAL` in which `DCIM/100_FUJI/DSCF0002.JPG`
  fails at the one backup destination
- **When** the import finishes
- **Then** the dialog prints
  `STOP: Do not format the card: not every file is verified in 2 locations.` and
  `  DCIM/100_FUJI/DSCF0002.JPG: verified in 1 of 2 locations`, and then asks
  `Eject EOS_DIGITAL? [y/N]: `

### CLI-007.10 – A card pulled during the import
- **Given** the card pulled and inserted again of CLI-003.8
- **When** the import of the card finishes
- **Then** the dialog prints the format readiness once, for the whole card, and not when
  the card was pulled

### CLI-007.11 – Photos and videos require different numbers of locations
- **Given** a source with a photo and a video, a backup destination, a video destination
  and two video backup destinations
- **When** the user runs `framehive import` with them and every file is saved
- **Then** the verdict is
  `OK: The source can be formatted: every file is verified in all its locations.`

### CLI-007.12 – The verdict is its own block
- **Given** the folders and the command of CLI-005.1
- **When** the user runs it
- **Then** the verdict line starts with `OK: `, and an empty line comes before it and
  one after it

### CLI-007.13 – Colour on a terminal
- **Given** a guided import on a terminal with every file saved and `NO_COLOR` unset
- **When** the import finishes
- **Then** the verdict line is wrapped in bold green; a `STOP` verdict is bold red; with
  `NO_COLOR` set or without a terminal, only the prefix marks the verdict

### CLI-007.14 – One location is no backup
- **Given** an import with no backup destination, in `framehive import` and in the guided
  import
- **When** the import finishes
- **Then** the output has `STOP: Verified in 1 location only. There is no backup;
  formatting leaves a single copy.`, asks `Eject <name>? [y/N]: `, and the plan summary
  shows `  backup    none (single copy)`

### CLI-007.15 – Files the scan may have missed are named
- **Given** a source with `DSCF0001.RAF`, a file `clip.XYZ` of an unknown type, and a
  backup destination
- **When** the user runs the command
- **Then** the verdict is `STOP: Do not format the source: the scan left out files that
  may be photos or videos.`, followed by `  clip.XYZ: left out: unsupported type`

### CLI-007.16 – Files imported before are worded honestly
- **Given** a run in which files were recognized from the import history, such as a second
  run of the same import
- **When** the format readiness is printed
- **Then** the block has a line such as `12 imported before (not re-checked in the library).`

## Out of scope

- Which files are saved and which keep the card: IMPORT-008.
- An eject or a prompt that depends on the format readiness: not planned; ejecting does
  not format the card.
- A machine-readable report of the import: a later spec.

## Open questions

–

## History

| Date | Change |
|---|---|
| 2026-11-04 | Initial draft; owner decisions: no change to exit codes or to the eject question; accepted by the owner |
| 2026-11-06 | Per-file numbers and the verdict without a number when files require different numbers of locations (IMPORT-013) |
| 2026-11-07 | Examples name the destination with `--destination` (CLI-001, ADR 0036) |
| 2026-11-08 | CLI-007.5 uses the too long path of CLI-001.13, which no user can open, also root |
| 2026-11-20 | CLI-007.9 names the file of the Fuji card the binary tests use |
| 2026-12-02 | Honest verdict: minimum locations, doubtful files named, own `OK: `/`STOP: ` block, imported before not re-checked |
