# CLI-029 – Terminal output polish

- Status: implemented
- Module: cli (`apps/cli`)
- Origin: N18, N5
- E2e-owed: 3–7
- Depends on: CLI-003, CLI-005, CLI-007, CLI-009, CLI-011

## Purpose

The terminal output is shorter and easier to scan: warnings are two lines, repeated
causes are collapsed, long lists are capped, and a question is never interrupted.

## Behaviour

**Warnings.** A warning about free space or a shared disk is two lines: the statement,
then the path indented by two spaces. The home folder is shown as `~`.

**Same disk.** In the guided import the warning about a backup on the same file system as
another destination is shown once, when the backup is added. The summary then marks the
backup line with `(same disk)`.

**Failures.** `framehive import` on a terminal reports failed files with the same cause in
one folder as one line, `<n> files failed: <reason> in <folder>`, before the summary line.

**Verdict.** The list of blockers in the format readiness verdict groups files by folder
and cause and shows at most 10 lines, then `… and <n> more`. The import log has the full
list.

**Device messages.** In the guided import, `[NEW]` and `[REMOVED]` messages that arrive
while a question is open are held and printed before the next question.

**Progress.** `framehive import` on a terminal shows the progress line of the guided
import, summed over all sources. The line fits the terminal width: the time left is
dropped first, then the rate.

**Import log.** The text view of `framehive import-log` has a header row, shows the
duration instead of the end time, and shows the home folder as `~`. JSON and CSV do not
change.

## Acceptance criteria

### CLI-029.1 – Two-line warnings with `~`
- **Given** an unknown free space or a backup on a shared disk, and a path in the home folder
- **When** the warning is written
- **Then** it is the statement, a line break, and the path indented by two spaces, with `~` for the home folder

### CLI-029.2 – Same disk once, then a mark
- **Given** a guided import with a backup on the same file system as the destination
- **When** the summary is shown more than once
- **Then** the warning is written once and the backup line carries `(same disk)`

### CLI-029.3 – Identical failures collapse
- **Given** three failed files, two in one folder with the same cause
- **When** the import prints its summary on a terminal
- **Then** the two are one line `2 files failed: <reason> in <folder>` and the third keeps its own line

### CLI-029.4 – The blocker list is capped
- **Given** more than 10 blocker lines in the verdict
- **When** the verdict is written
- **Then** 10 lines are shown, followed by `  … and <n> more`

### CLI-029.5 – Held device messages
- **Given** a question is open
- **When** a card is inserted before the answer
- **Then** its `[NEW]` line appears after the answer and not inside the question

### CLI-029.6 – Live progress in `framehive import`
- **Given** `framehive import` on a terminal with files to copy
- **When** files finish
- **Then** one progress line shows files, bytes and the rate, and files that went well print no line

### CLI-029.7 – The progress line fits the width
- **Given** a terminal narrower than the full progress line
- **When** the line is drawn
- **Then** the time left is dropped first, then the rate

### CLI-029.8 – Import log text
- **Given** an import with a finished run
- **When** `framehive import-log` prints the text view
- **Then** it has a header row, a duration instead of the end time and `~` for the home folder; JSON and CSV are unchanged

## Out of scope

- System tests of CLI-029.3, .6 and .7: they need a terminal on standard output, and the
  system tests run the binary with pipes. CLI-029.5 needs a device change while a question
  is open, which the scripted binary cannot time; CLI-029.4 needs more than 10 blocked
  files in a faulted run. These five are covered by unit tests and listed in `E2e-owed`.

- Changing the JSON or CSV import log.

## Open questions

–

## History

| Date | Change |
|---|---|
| 2026-12-03 | Created |
