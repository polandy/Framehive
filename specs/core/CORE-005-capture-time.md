# CORE-005 – Capture time

- Status: implemented
- Module: core (metadata service)
- Origin: F2, N23
- Depends on: –

## Purpose

Photos are sorted, named and found by when they were taken. The capture time is read
from the file's EXIF data, and a file without one is dated by its modification time, so
every file can be named on import.

## Behaviour

The capture time is the wall-clock time the camera recorded: EXIF `DateTimeOriginal`
(CIPA DC-008), with `SubSecTimeOriginal` for fractions of a second and
`OffsetTimeOriginal` for the UTC offset, when the camera wrote them. It is not converted
to another time zone (IMPORT-001).

The EXIF data is found as follows (ADR 0021):

| File | Where the EXIF is |
|---|---|
| JPEG, MPO | The first `APP1` segment with the `Exif` header |
| TIFF-based files: DNG, CR2, NEF, NRW, ARW, SR2, PEF, ORF, RW2, 3FR, DCR, FFF, IIQ, MEF, MOS, SRW, TIFF | The file's own IFDs, in either byte order |
| RAF | The embedded JPEG |
| MOV, MP4, M4V | The creation time in the `mvhd` box of the `moov` box |

A video has no EXIF. Its capture time is the creation time of the movie header (`mvhd`,
ISO/IEC 14496-12): seconds since 1904-01-01 UTC. It is read as a UTC time, with the
offset +00:00. A creation time of zero means "unknown" ("no capture time"). Only the
box headers on the way to `mvhd` are read, never the media data.

A video is recognised by its first box. With an `ftyp` box, every major brand counts
as video (cameras and phones write many) except those of still images: HEIF and AVIF
(`heic`, `heix`, `heim`, `heis`, `hevc`, `hevx`, `mif1`, `msf1`, `avif`, `avis`) and
CR3 (`crx `). Without one, the file starts with `moov`, `mdat`, `wide`, `free` or
`skip`.

**Limit.** A photo is dated by the camera's local clock, a video by UTC, so the two
differ by the UTC offset of the place. East of Greenwich a clip shot shortly after
midnight is dated by the previous day; west of it a clip shot late in the evening is
dated by the next day. The difference also reaches the time of day in names and the
order by capture time, so job detection (IMPORT-024) can put a video into another job
group than the photos taken at the same moment.

Only `DateTimeOriginal` gives a capture time. The EXIF `DateTime` tag records when the
file was last changed, and `DateTimeDigitized` when it was digitized; neither is used.

A file has no capture time when:

- its format is not in the table (for example CR3, HEIF, PNG) ("format not
  read"),
- it has no `DateTimeOriginal` ("no capture time"),
- the value is blank or all zeros, which EXIF uses for "unknown" ("no capture time"),
- the value is not a valid date and time ("invalid capture time: <value>"),
- the file is damaged, for example truncated or with pointers outside the file or in a
  loop ("damaged: <what>").

Such a file is dated by its modification time, which the file system stores as an
instant in UTC. It is shown in the machine's local time zone, with the offset that was
in force at that instant, including daylight saving time. The reason is reported with
the file.

Invalid sub-seconds or offsets are ignored; the date and time are still used.

## Acceptance criteria

### CORE-005.1 – Capture time from a JPEG
- **Given** a JPEG with `DateTimeOriginal` `2026:10:17 14:05:09`
- **When** its capture time is read
- **Then** it is 2026-10-17 14:05:09, without sub-seconds and without an offset

### CORE-005.2 – Sub-seconds and offset
- **Given** a JPEG with `DateTimeOriginal` `2026:10:17 14:05:09`,
  `SubSecTimeOriginal` `42` and `OffsetTimeOriginal` `+02:00`
- **When** its capture time is read
- **Then** it is 2026-10-17 14:05:09.42 with the offset +02:00, and a name template
  renders `{date:%H%M%S}` as `140509`

### CORE-005.3 – TIFF-based RAW in both byte orders
- **Given** a TIFF-based file in little-endian (`II`) and one in big-endian (`MM`)
  byte order, both with `DateTimeOriginal` `2026:10:17 14:05:09` in the EXIF IFD
- **When** their capture times are read
- **Then** both are 2026-10-17 14:05:09

### CORE-005.4 – RAF through its embedded JPEG
- **Given** a RAF whose embedded JPEG has `DateTimeOriginal` `2026:10:17 14:05:09`
- **When** its capture time is read
- **Then** it is 2026-10-17 14:05:09

### CORE-005.5 – `DateTime` is not a capture time
- **Given** a JPEG with only the EXIF tag `DateTime` `2026:10:18 09:00:00`
- **When** its capture time is read
- **Then** it has none, with the reason "no capture time"

### CORE-005.6 – Unknown values
- **Given** JPEGs whose `DateTimeOriginal` is `0000:00:00 00:00:00`, or 19 spaces
- **When** their capture times are read
- **Then** each has none, with the reason "no capture time"

### CORE-005.7 – Invalid values
- **Given** a JPEG with `DateTimeOriginal` `2026:13:40 25:00:00`
- **When** its capture time is read
- **Then** it has none, and the reason names the value

### CORE-005.8 – Invalid sub-seconds or offset are ignored
- **Given** a JPEG with `DateTimeOriginal` `2026:10:17 14:05:09`,
  `SubSecTimeOriginal` `4x` and `OffsetTimeOriginal` `+25:00`
- **When** its capture time is read
- **Then** it is 2026-10-17 14:05:09, without sub-seconds and without an offset

### CORE-005.9 – Damaged files
- **Given** a JPEG cut off inside its EXIF data, a TIFF whose IFD points outside the
  file, and a TIFF whose IFD points to itself
- **When** their capture times are read
- **Then** each has none, with a reason starting with "damaged", and reading ends
  without a crash

### CORE-005.10 – Formats that are not read
- **Given** `photo.PNG`, `IMG_0001.CR3` and `photo.HIF`
- **When** their capture times are read
- **Then** each has none, with the reason "format not read", and their content is not
  read

### CORE-005.11 – Modification time in local time
- **Given** the machine's time zone is `Europe/Zurich`, and files modified at
  2026-07-01 12:00:00 UTC and 2026-01-01 12:00:00 UTC, without a capture time
- **When** they are dated
- **Then** they are dated 2026-07-01 14:00:00 and 2026-01-01 13:00:00, by their
  modification time

### CORE-005.12 – A RAW file is not read in full
- **Given** a 50 MB TIFF-based RAW whose EXIF IFD is near the start
- **When** its capture time is read
- **Then** at most 1 MB of it is read

### CORE-005.13 – Files of a real camera
- **Given** the Lightroom DNG and the camera JPEG of the reference set
  `dng/canon-eos-350d/` (CORE-004)
- **When** their capture times are read
- **Then** both are 2016-10-12 14:01:18, without sub-seconds and without an offset

### CORE-005.14 – Files of the reference cameras
- **Given** the RAW or DNG file and the camera JPEG of the reference sets
  `fujifilm/x-t2/`, `fujifilm/x-t5/` (CORE-001), `canon/eos-7d/` and `canon/eos-7d-v2/`
  (CORE-003)
- **When** their capture times are read
- **Then** the X-T2 files give 2023-10-02 12:05:23 without an offset; the X-T5 files
  give 2024-09-28 13:25:29 +02:00; the EOS 7D DNG gives 2015-08-10 10:41:56 (Lightroom
  shifted it) and its JPEG 2015-08-10 04:41:56.33, both without an offset; the `_MG_` CR2
  and JPEG of `canon/eos-7d-v2/` give 2014-10-16 15:58:05.00, without an offset

### CORE-005.15 – Capture time of a video
- **Given** `clip.MOV` and `clip.MP4`, one with a version 0 and one with a version 1
  `mvhd`, both created at 2026-10-17 14:05:09 UTC, and `MVI_0001.mov` in lower case
- **When** their capture times are read
- **Then** each is 2026-10-17 14:05:09 with the offset +00:00

### CORE-005.16 – A video without a creation time
- **Given** a MOV whose `mvhd` creation time is zero, one without a `moov` box, and
  one without an `mvhd` box
- **When** their capture times are read
- **Then** each has none, with the reason "no capture time"

### CORE-005.17 – A damaged video
- **Given** a MOV whose box size points outside the file, one whose `mvhd` is cut off,
  and one with a box size smaller than its header
- **When** their capture times are read
- **Then** each has none, with a reason starting with "damaged", and reading ends
  without a crash

### CORE-005.18 – A large video is not read in full
- **Given** a 50 MB MP4 with its `moov` box after the media data
- **When** its capture time is read
- **Then** at most 1 MB of it is read

### CORE-005.19 – Any major brand of a video
- **Given** MP4 files whose `ftyp` major brand is `XAVC`, `MSNV`, `iso4`, `iso5`,
  `iso6`, `M4VH` or `dash`
- **When** their capture times are read
- **Then** each is the creation time of its `mvhd`

### CORE-005.20 – A still image brand is not a video
- **Given** a file named `clip.MP4` whose `ftyp` major brand is that of a HEIF, AVIF or
  CR3 still image
- **When** its capture time is read
- **Then** it has none, with the reason "format not read"

## Out of scope

- Other EXIF fields, maker notes and GPS: CORE-001, CORE-003, CORE-004.
- Capture times from CR3, HEIF and the other formats not in the table: later specs.
- Capture times from XMP (sidecar or embedded) and their reconciliation with EXIF per
  MWG: the metadata spec.
- Camera time correction (N15): its own spec.
- Using the capture time in names: IMPORT-001.

## Open questions

–

## Decided points

- **Local time of videos.** Decided by recommendation: keep UTC. `mvhd` carries no
  offset, and converting with the importing machine's time zone would date the same
  file differently from place to place. A correction belongs to the camera time
  correction (N15). Related open work: issue #233.

## History

| Date | Change |
|---|---|
| 2026-10-31 | Initial draft (milestone 1) |
| 2026-10-31 | Accepted by the owner |
| 2026-10-31 | Implemented in the `metadata` service, with `LocalDateTime` and `CaptureTime` in `domain` |
| 2026-11-09 | CORE-005.13 added and implemented: the owner's Canon EOS 350D DNG and JPEG |
| 2026-11-09 | CORE-005.14 added and implemented: the owner's X-T2, X-T5 and EOS 7D files |
| 2026-12-03 | Videos: the `mvhd` creation time (CORE-005.15 to .18) |
| 2026-12-22 | Videos: every major brand but those of still images is read (CORE-005.19, .20) |
| 2026-12-22 | Videos: the limit of reading UTC corrected (which side of Greenwich) and its effect on job groups; open question recorded |
