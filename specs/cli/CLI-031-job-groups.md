# CLI-031 – Job groups in the import

- Status: accepted
- E2e-owed: 1–11
- Module: cli (`apps/cli`)
- Origin: R9, J3
- Depends on: CLI-001, CLI-002, CLI-003, CLI-015, IMPORT-002, IMPORT-003, IMPORT-006, IMPORT-015, IMPORT-016, IMPORT-024

## Purpose

A card with several shoots should import as several jobs, each with its own job code
and target, without the photographer sorting the files afterwards. This specification
shows the job groups that job detection finds (IMPORT-024) and imports each as its own
import job (ADR 0054).

## Behaviour

**Job gap.** `--job-gap <minutes>` sets the job gap of IMPORT-024 for one command,
over the profile's `job_gap_minutes`. It is a whole number from 0 to 10080; `0` turns
detection off. Another value stops the command before any source is scanned:
`error: --job-gap must be a whole number from 0 to 10080`. Without it the profile's
value applies, and without a profile 240 minutes. The help documents it (CLI-023).

**One group is no group.** A source with one job group, or with detection off, behaves
as before and shows no group (CLI-001, CLI-003).

**Dry run.** `framehive import --dry-run` (CLI-001) of a source with several job groups
lists each group before its files, with a header line
`group <n> of <total>: <first capture date> <first time> – <last capture date> <last time>, <count> assets`.
The files of the group follow with the lines of CLI-001. Numbers and target names
continue across the groups in memory (IMPORT-016), as in a real run.

**Non-interactive import.** `--split-jobs` imports each job group as its own import job
(IMPORT-015). Without it the source is imported as one job, as before, whatever the
groups are. `--split-jobs` with one job group or with detection off imports one job.
Each group has its own job code: `--group-job-code <N>=<CODE>` gives the job code of
group N, counted from 1 in the order of the dry run. The flag repeats, once per group,
and `<CODE>` follows IMPORT-006. `--job-code` is the code of every group that has no
`--group-job-code`.

| Case | Result |
|---|---|
| `--group-job-code` without `--split-jobs` | error: `--group-job-code needs --split-jobs` |
| `--group-job-code` with N larger than the number of groups, or smaller than 1 | error: `--group-job-code <N>: the source has <total> job groups` |
| `--group-job-code` for the same N twice | error: `--group-job-code <N> is given twice` |
| `--group-job-code` without `=`, or with an N that is no whole number | error: `--group-job-code expects <N>=<CODE>` |
| a template with `{job}` and a group with neither its own code nor `--job-code` | error before any group is copied: `group <N> has no job code` |

These errors are found after the scan, before the first copy, and end the command with
exit code 2. A job code that IMPORT-006 rejects does the same.

**One job per group.** Each group is imported by an import job of its own (IMPORT-015),
with its job code, the same settings, and the same destinations. The groups are checked, planned and enqueued one by one in capture order, as the
sources of CLI-015. A group's job takes its sequence numbers after those of the group
before it (IMPORT-002), and the conflict resolution of IMPORT-003 counts the target
names reserved by the groups before it. So numbers run on and names never collide. The jobs of one source share its device, so they run in the order of the
groups (IMPORT-015, "Resources").

**Target.** A group's target is the template (IMPORT-001) rendered with its job code, so
`{job}` gives each group its own folder or name. Without `{job}` all groups go to the
same destination folders, and the code only names the group in the report and history.

**Report.** The summary lines of CLI-001 and CLI-005 are printed per group, after a
line `<source as given>, group <n> of <total> (<job code>):`; a group without a job
code has no parenthesis. It replaces CLI-015's line `<source as given>:` for a source
with several groups. The exit code is that of CLI-015.

**Guided import: summary.** When the source has several job groups, the plan summary of
CLI-003 gains a line per group below the files line:

```
  group 1  2026-10-17 09:00 – 10:10   120 files   job code  Smith wedding
  group 2  2026-10-17 19:30 – 20:05    35 files   job code  (none)
```

The `[g]` key then appears in the prompt and asks for the job codes of the groups, one
prompt per group: `Job code for group <n> (<first time> – <last time>, <count> files)
[<default>]: `. An empty answer takes the default: the remembered job code for group 1,
the previous group's code for later groups, or none. An invalid job code (IMPORT-006) is
asked for again. Enter then imports every group as its own import job, in order. `j`
sets the job code of all groups at once, as in CLI-003. A single group shows the summary
and prompts of CLI-003 unchanged.

**Guided import: template preview.** The template step (CLI-002) previews the first
five files of the source. With several groups it previews the first file of each of the
first five groups, in the order of the groups, with that group's job code, so `{job}`
shows what each group would get. A group with no job code yet previews with the
placeholder `job-code` when the template has `{job}`.

**Guided import: run.** The remembered job codes (ADR 0025) hold the codes given,
most recent first, as before. Progress and report are shown per group (CLI-003), under the report line above.
Eject (CLI-003) is offered once all groups ended without a failed file.

## Acceptance criteria

### CLI-031.1 – A dry run shows the groups
- **Given** a source with `a.jpg` captured at 2026-10-17 09:00 and `b.jpg` at 2026-10-17
  19:30, and the default job gap
- **When** `framehive import --dry-run <source> <destination>` runs
- **Then** the output has the header `group 1 of 2: 2026-10-17 09:00 – 2026-10-17 09:00, 1
  assets` before the line of `a.jpg`, and `group 2 of 2: ...` before that of `b.jpg`

### CLI-031.2 – One group shows no header
- **Given** a source whose files were all captured within one hour
- **When** `framehive import --dry-run <source> <destination>` runs
- **Then** the output has no `group` line

### CLI-031.3 – The job gap flag
- **Given** the source of CLI-031.1
- **When** `framehive import --dry-run --job-gap 0 <source> <destination>` runs, and then
  with `--job-gap 1440`
- **Then** neither output has a `group` line

### CLI-031.4 – A job gap out of range
- **Given** any source
- **When** `framehive import --job-gap 10081 <source> <destination>` runs
- **Then** the exit code is 2, the error is `--job-gap must be a whole number from 0 to
  10080`, and nothing is scanned

### CLI-031.5 – Without the split flag one job
- **Given** the source of CLI-031.1
- **When** `framehive import <source> <destination>` runs
- **Then** both files are copied by one import job with one summary line

### CLI-031.6 – Split jobs with their own job codes
- **Given** the source of CLI-031.1 and the template `{job}/{name}.{ext}`
- **When** `framehive import --split-jobs --group-job-code 1=Wedding --group-job-code
  2=Portraits <source> <destination>` runs
- **Then** `a.jpg` lands in `Wedding/`, `b.jpg` in `Portraits/`, each group has its own
  summary line after `<source>, group 1 of 2 (Wedding):` and `<source>, group 2 of 2
  (Portraits):`, and the import history has one run per group (CLI-008)

### CLI-031.7 – The job code of every group
- **Given** the source and template of CLI-031.6
- **When** `framehive import --split-jobs --job-code Trip --group-job-code 2=Evening
  <source> <destination>` runs
- **Then** `a.jpg` lands in `Trip/` and `b.jpg` in `Evening/`

### CLI-031.8 – A group without a job code
- **Given** the source and template of CLI-031.6, and no `--job-code`
- **When** `framehive import --split-jobs --group-job-code 1=Wedding <source> <destination>` runs
- **Then** the exit code is 2, the error is `group 2 has no job code`, and nothing is
  copied

### CLI-031.9 – Wrong group codes
- **Given** the source of CLI-031.1
- **When** `framehive import` runs with `--group-job-code 1=A` without `--split-jobs`,
  with `--split-jobs --group-job-code 3=A`, with `--split-jobs --group-job-code 1=A
  --group-job-code 1=B`, and with `--split-jobs --group-job-code A`
- **Then** each ends with exit code 2 and its error of the table, and copies nothing

### CLI-031.10 – Numbers and names continue across the groups
- **Given** the source of CLI-031.1, the stored counter at 100, the template
  `{seq_stored:3}.{ext}` and `--split-jobs`
- **When** the import runs, and then a dry run does the same
- **Then** `a.jpg` is `101.jpg`, `b.jpg` is `102.jpg`, and the dry run shows the same
  names and leaves the stored counter as it was

### CLI-031.11 – A RAW and its JPEG stay in one group
- **Given** `DSCF0001.RAF` and `DSCF0001.JPG` captured at 09:00 and a file at 19:30
- **When** `framehive import --split-jobs <source> <destination>` runs
- **Then** group 1 copies both files of `DSCF0001`, and group 2 the later file

### CLI-031.12 – Guided summary and prompts
- **Given** the guided import of a card with two job groups
- **When** the summary is shown, `g` is typed, and `Wedding` and an empty answer are given
- **Then** the summary has the two group lines, the prompt has `[g]`, the second prompt
  offers `Wedding` as its default, and Enter starts two import jobs, group 1 with
  `Wedding` and group 2 with `Wedding`

### CLI-031.13 – The template preview shows each group
- **Given** the guided import of a card with two job groups, the codes `Wedding` and
  `Portraits`, and the template `{job}/{name}.{ext}`
- **When** the template step previews
- **Then** the preview lists the first file of each group, the first with `Wedding/`,
  the second with `Portraits/`

## Out of scope

- The detector and the profile key: IMPORT-024.
- Splitting by anything but time, merging groups, a graphical group editor (the GUI).

## History

| Date | Change |
|---|---|
| 2026-12-03 | Initial version, from the owner's task: groups in the dry run and the guided import; `--job-gap`, `--split-jobs`, `--group-job-code`; one import job per group |
| 2026-12-04 | Guided import built (.12, .13); preview placeholder is `job-code` |
