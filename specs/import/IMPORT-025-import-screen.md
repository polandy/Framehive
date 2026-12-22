# IMPORT-025 – The import screen

- Status: implemented
- Module: import
- Origin: V1, V6, R9, Q7
- Depends on: IMPORT-006, IMPORT-024, IMPORT-015, IMPORT-016, IMPORT-021, CORE-007

## Purpose

The import screen is the GUI's way to choose what to import and to watch it run. It
shows the same plan and the same jobs as the CLI (ADR 0055): it adds a way to pick files
and to group them into jobs, and nothing the CLI cannot do.

## Behaviour

**Overview** (mockup `Main.dc.html`). A sidebar lists the connected sources with their
state (scanning, new files, everything already imported). A timeline slider sets the gap
between groups. The main area shows the files of the chosen source, grouped, as
thumbnails with a capture time and a check mark. A `New`/`All` switch filters out files
that are already imported, files can be sorted by capture time, a RAW+JPEG pair shows as
one entry, and `Select all` and `None` set the selection.

**Groups.** The groups are the job groups of job detection (IMPORT-024, ADR 0054): runs
of whole assets of one source split at pauses longer than the gap, so a RAW+JPEG pair
is never torn apart. The gap starts at the profile's `job_gap_minutes` and the slider
changes it for the screen: 15 min, 30 min, 1 h, 2 h, 6 h or 24 h. Changing it regroups
the files and keeps the selection. A group shows its day, its time range, its file
count and its source.

**Job grouping.** Every group that holds selected files becomes one import job
(IMPORT-015, ADR 0054), with the selected files of that group as its plan. Each group has
at most one job code (IMPORT-006), set from the group's `Job Code` button; groups may
have different codes, or none. The jobs of one start are planned and enqueued in
capture order, so they take their sequence numbers and target names in the order of
the groups (CLI-031, IMPORT-016) and two groups never claim the same name. A file
belongs to the job of its group and to no other. A source with no group selected
starts no job.

**Progress** (mockup `Progress.dc.html`). The progress screen shows one job: its
profile and job code, the files done of the files planned, the throughput, the time
remaining, the source, the destination and the backup destinations with the files
verified at each, the queue of the jobs behind it, and the activity log with warnings.
Pause and cancel act on that job (CORE-007). A job that waits for a resource shows why
and which numbers it reserved. When a job ends, the screen says whether the source is
safe to format: only when every file exists at all destinations with a matching
checksum (IMPORT-021); it names the files that are not.

**Same as the CLI.** The screen shows what the application service returns: the plan,
the dry run and the job events. It decides nothing itself, and it keeps no state that
the CLI would not see (ADR 0055).

## Acceptance criteria

### IMPORT-025.1 – Files group by the time gap
- **Given** the files of one source captured at 09:00, 09:10, 09:50 and 12:00
- **When** the gap is 30 min, and then 2 h
- **Then** the groups are {09:00, 09:10}, {09:50} and {12:00} for 30 min, and {09:00,
  09:10, 09:50} and {12:00} for 2 h

### IMPORT-025.2 – Regrouping keeps the selection
- **Given** a selection of some files in a source
- **When** the gap changes
- **Then** the same files stay selected and no file is added or dropped

### IMPORT-025.3 – One job per group with selected files
- **Given** two groups, the first with selected files and the second with none
- **When** the import starts
- **Then** one job starts, for the first group, and its plan holds exactly its selected
  files

### IMPORT-025.4 – Each group has its own job code
- **Given** two groups with selected files, the job codes `Dolomiten` and none
- **When** the import starts
- **Then** two jobs start, one with the code `Dolomiten` and one without, and their
  target names and sequence numbers follow the order of the groups without overlap

### IMPORT-025.5 – A group's job code must be valid
- **Given** a group whose job code is invalid by IMPORT-006
- **When** the import starts
- **Then** no job starts, and the screen shows the rule that failed

### IMPORT-025.6 – The overview filters imported files
- **Given** a source with new files and files already imported
- **When** the view is `New`, and then `All`
- **Then** `New` lists only the new files and `All` lists every file

### IMPORT-025.7 – A RAW+JPEG pair is one entry
- **Given** a RAW file and a JPEG with the same name stem and capture time
- **When** the files are listed
- **Then** they show as one entry, and selecting it selects both files

### IMPORT-025.8 – Progress shows the job
- **Given** a running job with 42 planned files of which 10 are verified
- **When** the progress screen shows it
- **Then** it shows the files as `10 / 42`, the job code and the profile

### IMPORT-025.9 – The source is released only when safe
- **Given** a finished job with one file missing at a backup destination
- **When** the progress screen shows the end
- **Then** it does not say the source can be formatted, and it names the missing file

### IMPORT-025.10 – The screen matches the CLI
- **Given** the same source, selection and settings
- **When** the plan is shown on the screen and by `framehive import --dry-run`
- **Then** both list the same files with the same target names

## Out of scope

The GUI framework, the binary and the test setup (ADR 0055). Importing without the
screen (CLI-*). The library view and the loupe (LIBRARY-*). Camera access and the card
release rules (IMPORT-021). The `Eject`, `Log` and `Open in darktable` buttons of the
Progress mockup: they get their own specs.

## Open questions

–

## History

| Date | Change |
|---|---|
| 2026-12-04 | Draft from the mockups `Main.dc.html` and `Progress.dc.html`; job grouping decided by the owner as one job per group. |
| 2026-12-04 | Implemented: the views and ViewModels meet every criterion, tested on the testing backend. Not yet built: reading a real source or camera into the overview, enqueuing the started jobs on the job queue, a live progress feed, and the thumbnails. |
