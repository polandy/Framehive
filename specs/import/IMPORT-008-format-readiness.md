# IMPORT-008 – Format readiness

- Status: implemented
- Module: import
- Origin: N5, T7
- Depends on: IMPORT-003, IMPORT-004, IMPORT-005, IMPORT-007

## Purpose

A memory card is formatted after the import, and formatting it too early loses every
photo that is not yet saved elsewhere. After an import run, the import therefore tells
whether every file of the source is verified at every destination, so the person knows
when the card can be formatted, and which files keep it from being formatted.

## Behaviour

The format readiness of a finished import run is evaluated from the run's results
alone: it reads no file and does not look at the destinations again.

**Required locations.** The import destination and each backup destination of the run
are the required locations. A file is *saved* when it is verified at every one of them.
Without backup destinations, the import destination is the only required location.
With a video destination or video backup destinations (IMPORT-013), each file has its
own required locations: the destination it is copied to and the backup destinations it
is sent to, so a photo and a video can require different numbers of locations. A run
without files requires the locations a photo would: the import destination and the
backup destinations, not the video backup destinations.

**Verified at a location.**

| Result | Verified at |
|---|---|
| copied (IMPORT-004) | the import destination |
| already imported (IMPORT-003) | the import destination |
| backed up, already backed up (IMPORT-007) | that backup destination |
| skipped or failed, at any destination | not verified there |

A duplicate (an earlier file of the run with the same target and content, IMPORT-003)
is verified wherever that earlier file is verified.

**Files left out by the scan** (IMPORT-005) are on the source but are not imported.

| Reason | Effect |
|---|---|
| cannot be read | keeps the card from being formatted |
| sidecar, needs grouping | keeps the card from being formatted |
| sidecar without its file | keeps the card from being formatted |
| unsupported type, hidden, symbolic link | counted as left out and not saved; does not keep the card from being formatted |

Cameras write system files, which would otherwise keep every card from being
formatted. Only *known non-media files* are not doubtful: hidden files and files with
the extension `txt`, `thm`, `ctg`, `dat`, `db`, `ini`, `log`, `inf`, `bdm`, `cpi`,
`mpl`, `tid` or `bin`, in any case. A symbolic link or a file of another unsupported
type may be a photo the scan did not know; it is *unchecked*.

**Verdict.** The verdict is, in this order: dry run (none); stopped; not verified;
too few locations (a file requires fewer than `minimum_verified_locations`, 1 to 10,
default 2, in `config.yaml`); unchecked files; ready. Only ready lets the card be
formatted. The result also carries the unchecked files and the number of files
recognized from the import history, whose library copy is trusted, not read again.

**Result.** The card *can be formatted* when every file the scan found is saved, no
file or folder was left out for a reason that keeps it from being formatted, and the
run finished. Otherwise the result lists each file that keeps it from being formatted,
in scan order, with the number of required locations it is verified at, or with its
left-out reason; a file that is not saved also carries its own number of required
locations. Both results carry the largest number of required locations among the files,
whether the files require different numbers, and the number of files left out and not
saved.

A run that the progress sink stopped (IMPORT-004.13) and a dry run never let the card be
formatted: a stopped run has not looked at every file, and a dry run verifies nothing.

## Acceptance criteria

### IMPORT-008.1 – Every file copied and backed up
- **Given** two files and one backup destination, both copied and backed up
- **When** the format readiness is evaluated
- **Then** the card can be formatted, with 2 required locations

### IMPORT-008.2 – Files already imported and already backed up are saved
- **Given** a re-run in which one file is already imported and already backed up
- **When** the format readiness is evaluated
- **Then** the card can be formatted

### IMPORT-008.3 – Without backup destinations, one location is required
- **Given** one copied file and no backup destination
- **When** the format readiness is evaluated
- **Then** the card can be formatted, with 1 required location

### IMPORT-008.4 – A failed backup keeps the card
- **Given** two backup destinations, and a file copied and backed up at the first one
  and failed at the second
- **When** the format readiness is evaluated
- **Then** the card cannot be formatted, and the file is listed as verified at 2 of 3
  locations

### IMPORT-008.5 – A failed import destination keeps the card
- **Given** a file that failed at the import destination and was backed up at the one
  backup destination
- **When** the format readiness is evaluated
- **Then** the card cannot be formatted, and the file is listed as verified at 1 of 2
  locations

### IMPORT-008.6 – A skipped file keeps the card
- **Given** a file skipped because of a name conflict
- **When** the format readiness is evaluated
- **Then** the card cannot be formatted, and the file is listed as verified at 0 of 1
  locations

### IMPORT-008.7 – A duplicate counts as its earlier file
- **Given** a file that is a duplicate of an earlier file, once when the earlier file is
  copied and once when it failed
- **When** the format readiness is evaluated
- **Then** the card can be formatted in the first case; in the second, both files are
  listed as verified at 0 of 1 locations

### IMPORT-008.8 – An unreadable file or folder keeps the card
- **Given** a run in which every file is copied, and a folder the scan could not read
- **When** the format readiness is evaluated
- **Then** the card cannot be formatted, and the folder is listed with its left-out
  reason

### IMPORT-008.9 – A sidecar left out keeps the card
- **Given** a run in which every file is copied, and a `.THM` sidecar left out because
  it needs grouping, or a `.xmp` sidecar left out because its file is missing
- **When** the format readiness is evaluated
- **Then** the card cannot be formatted, and the sidecar is listed with its left-out
  reason

### IMPORT-008.10 – Camera system files do not keep the card
- **Given** a run in which every file is copied, and a file left out as an unsupported
  type, a hidden file and a symbolic link
- **When** the format readiness is evaluated
- **Then** the card can be formatted, with 3 files left out and not saved

### IMPORT-008.11 – A stopped run keeps the card
- **Given** a run of two files that was stopped after the first file was copied
- **When** the format readiness is evaluated
- **Then** the card cannot be formatted, and the result says that the run was stopped

### IMPORT-008.12 – A dry run keeps the card
- **Given** a dry run of one file
- **When** the format readiness is evaluated
- **Then** the card cannot be formatted

### IMPORT-008.13 – An empty source can be formatted
- **Given** a source in which the scan found no file and left nothing out
- **When** the format readiness is evaluated
- **Then** the card can be formatted

### IMPORT-008.14 – Files that require different numbers of locations
- **Given** a photo that requires 2 locations and is verified at both, and a video that
  requires 3 locations and is verified at 2
- **When** the format readiness is evaluated
- **Then** the card cannot be formatted, the video is listed as verified at 2 of 3
  locations, the result carries 3 required locations, and it says that the files
  require different numbers

### IMPORT-008.15 – A run without files counts the photo locations
- **Given** a run with one backup destination and one video backup destination of its
  own, in which the scan found no file and left nothing out
- **When** the format readiness is evaluated
- **Then** the card can be formatted, with 2 required locations

### IMPORT-008.16 – A minimum number of locations
- **Given** a run in which every file is copied at the import destination only, and a
  run in which every file is copied and backed up once; the minimum is 2
- **When** the verdict is evaluated
- **Then** the first is too few locations (1), the second is ready

### IMPORT-008.17 – Files the scan may have missed keep the verdict from ready
- **Given** a run in which every file is saved and the scan left out a file of an
  unknown type, a symbolic link, or a `notes.txt` and a hidden file
- **When** the verdict is evaluated
- **Then** the first two are unchecked files, and the unchecked files are listed; the
  last is ready

### IMPORT-008.18 – The minimum is set in config.yaml
- **Given** `config.yaml` with `minimum_verified_locations: 3`, `0`, or no such key
- **When** the configuration is read
- **Then** the minimum is 3, the read fails with
  `expected a whole number of locations from 1 to 10, found 0`, or the minimum is 2

## Out of scope

- How the command line and the guided import show the format readiness: CLI-007.
- A minimum per profile: the key lives in `config.yaml` only.
- Formatting the card, or deleting the imported files from it (move mode, G1).
- Checking the destinations again later, for example after a reboot: the result holds
  for the run that produced it.

## Open questions

–

## History

| Date | Change |
|---|---|
| 2026-11-04 | Initial draft; owner decisions: every destination of the run is required, files left out as unsupported, hidden or symbolic links do not keep the card, no change to exit codes; accepted by the owner |
| 2026-11-06 | Each file has its own required locations when videos have their own destinations (IMPORT-013) |
| 2026-11-07 | A run without files requires the photo locations only, not the video backup destinations |
| 2026-11-08 | IMPORT-008.9: a `.xmp` sidecar comes with its file and counts only where it was written and verified (IMPORT-020.8); one without its file keeps the card |
| 2026-12-02 | Honest verdict: minimum locations, unchecked files |
