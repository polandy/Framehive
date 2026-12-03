# IMPORT-024 – Job detection

- Status: accepted
- Module: import
- Origin: R9, J3
- Depends on: IMPORT-001, IMPORT-006, IMPORT-011, LIBRARY-001

## Purpose

A card often holds several shoots: a wedding in the morning, a portrait session in the
evening. A photographer wants each shoot to carry its own job code and target. Job
detection splits the assets of one source into job groups at the long pauses between
shots, so the frontends can offer a job code per shoot (CLI-031, ADR 0053).

## Behaviour

**Detector.** Job detection is a pure function of the assets of one source and the job
gap: it reads no file, clock or setting. Its input is the assets after grouping
(LIBRARY-001), each with its capture time; its output is a list of job groups. A job
group is a run of assets of one source that were taken close together in time. The
groups, in order, hold every input asset exactly once.

**Assets are never split.** The files of one asset, such as a RAW file and its JPEG, are
one input item. A job group holds whole assets, so the pair is never torn apart.

**Order and time.** The assets are ordered by capture time, as IMPORT-001 defines it:
the wall-clock time the camera recorded, after camera time correction, and for an asset
without one the modification time. Assets with equal times keep the order of the scan,
so the result is the same on every run.

**Gap.** A new job group starts at an asset when the time from the previous asset (in
that order) to this one is greater than the job gap. A gap of exactly the job gap does
not start a new group. The first asset starts the first group. The job gap is a whole
number of minutes; capture times of one asset are compared at the resolution of whole
seconds.

| Job gap | Effect |
|---|---|
| `0` | Detection is off: the output is one job group with all assets (none when there are no assets) |
| `1` or more | Groups split as above |

**Default.** The job gap is 240 minutes (four hours). The profile key `job_gap_minutes`
(below) changes it; `--job-gap` of CLI-031 overrides the profile for one command.

**Profile key.** `job_gap_minutes` is a key of the import profile (IMPORT-011), a whole
number from 0 to 10080 (one week), default `240`, from `schema_version` 4. Other values
are an error at the value, in the form of CORE-006: `job_gap_minutes must be a whole
number from 0 to 10080`. With `schema_version` 1, 2 or 3 the key is an error at the key:
`job_gap_minutes needs schema_version 4`. IMPORT-011 gains version 4 with this key.

**JSON Schema.** The schema of the file type is published as
`schemas/import-profile-v4.json`; the older versions stay published. It holds this
property, and its description is the "Meaning" below:

```json
"job_gap_minutes": {
  "type": "integer",
  "minimum": 0,
  "maximum": 10080,
  "default": 240,
  "description": "Minutes between two assets that start a new job group; 0 turns job detection off"
}
```

| Key | Kind | Default | Meaning |
|---|---|---|---|
| `job_gap_minutes` | whole number | `240` | Minutes between two assets that start a new job group; `0` turns job detection off |

## Acceptance criteria

### IMPORT-024.1 – A gap longer than the job gap starts a group
- **Given** assets captured at 09:00, 09:30, 10:00 and 15:00 and the job gap 240
- **When** the jobs are detected
- **Then** there are two job groups: the first three assets, and the 15:00 asset

### IMPORT-024.2 – A gap equal to the job gap does not
- **Given** assets captured at 09:00 and 13:00 and the job gap 240
- **When** the jobs are detected
- **Then** there is one job group with both assets

### IMPORT-024.3 – A RAW and its JPEG stay together
- **Given** the asset `DSCF0001` with `DSCF0001.RAF` and `DSCF0001.JPG`, and a second asset
  more than the job gap later
- **When** the jobs are detected
- **Then** the first group holds the asset `DSCF0001` with both files, and the files are
  not split between groups

### IMPORT-024.4 – Capture time orders the assets, not the scan
- **Given** assets scanned in the order 15:00, 09:00, 09:30 and the job gap 240
- **When** the jobs are detected
- **Then** the first group holds the 09:00 and 09:30 assets in that order, and the second
  the 15:00 asset

### IMPORT-024.5 – Modification time stands in for a missing capture time
- **Given** an asset without a capture time, with the modification time 2026-10-17 20:00,
  between assets captured at 09:00 and 09:10 the same day, and the job gap 240
- **When** the jobs are detected
- **Then** the asset is ordered by 20:00 and starts the second job group

### IMPORT-024.6 – A job gap of 0 turns detection off
- **Given** assets captured days apart and the job gap 0
- **When** the jobs are detected
- **Then** there is one job group with all assets in capture time order

### IMPORT-024.7 – Without assets there is no group
- **Given** no assets
- **When** the jobs are detected with any job gap
- **Then** the output has no job group

### IMPORT-024.8 – The result is the same on every run
- **Given** assets with equal capture times
- **When** the jobs are detected twice
- **Then** both results are equal, and equal times keep the scan order

### IMPORT-024.9 – A profile sets the job gap
- **Given** a profile of `schema_version` 4 with `job_gap_minutes: 90`
- **When** it is read
- **Then** its job gap is 90; a profile without the key has 240

### IMPORT-024.10 – A job gap out of range
- **Given** a profile of `schema_version` 4 with `job_gap_minutes: 10081`, and another
  with `job_gap_minutes: -1`
- **When** each is read
- **Then** each is an error at the value `job_gap_minutes must be a whole number from 0 to
  10080`

### IMPORT-024.11 – The key needs version 4
- **Given** a profile of `schema_version` 3 with `job_gap_minutes: 60`
- **When** it is read
- **Then** it is an error at the key `job_gap_minutes needs schema_version 4`

### IMPORT-024.12 – The schema names the key
- **Given** `schemas/import-profile-v4.json`
- **When** it is read
- **Then** `job_gap_minutes` is an integer from 0 to 10080 with the default 240 and a
  description

## Out of scope

- Showing groups and asking for job codes: CLI-031.
- Importing each group as its own import job: IMPORT-015, ADR 0053.
- Detection by anything but time, such as place or camera.

## History

| Date | Change |
|---|---|
| 2026-12-03 | Initial version, from the owner's task: a pure detector over grouped assets, a four-hour default gap, `0` for off |
