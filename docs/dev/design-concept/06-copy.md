# 6. Copy and tone

Part of the [design concept](../design-concept.md).

## 6.1 Voice

Calm, exact, short. Framehive tells a photographer what happened to their files; it
does not sell, joke or apologise.

- Say what is, in the present tense, with the number: "42 of 42 files have 2 verified
  copies."
- Name the thing: the source by its name ("Fujifilm X-T5"), the file by its name, the
  folder by its path.
- No "please", "sorry", "oops", "successfully", exclamation marks or emoji. No "you
  must"; say what to do: "Unlock the camera, then try again."
- Do not explain the mechanism unless it decides something for the user. "Verified" is
  enough; the checksum's name belongs in the log and the manual.

## 6.2 Form

- **Sentence case everywhere**: "Select all", "Add to queue", "Job code", "Backup
  destinations". Capitals only for the first word, names and acronyms (RAW, XMP, NAS).
- Buttons start with a verb and say what happens: "Import", "Eject", "Choose
  destination". Never "OK", "Yes", "Submit". A pair that toggles keeps one fixed label
  per state ("Pause" / "Resume").
- A label that opens a dialog or needs more input ends in "…" ("Export…"). Ongoing
  work ends in "…" ("Scanning…"). There is no space before "…".
- Labels and headings have no full stop. Sentences in banners, dialogs and messages do.
- Section labels are written in sentence case; the component sets them in upper case.
- The UI text is English in the source and translated through Slint's `@tr`
  (architecture §6): German and English from the first GUI release. A string is never
  built by joining fragments; counts use plural forms ("1 file", "2 files").

## 6.3 Numbers, units, dates

These match the command line (CLI-003, CLI-011, CLI-029), so a number reads the same
everywhere.

| What | Form | Example |
|---|---|---|
| Date | ISO, optionally with the weekday before it | `2026-10-12`, `Sat, 2026-10-12` |
| Time of day | 24 h | `07:12`, in logs `07:12:36` |
| Range | En dash, no spaces | `07:12–09:48`, `1–5` |
| Duration, time remaining | `m:ss` or `h:mm:ss` | `0:42`, `1:02:15` |
| Size | Decimal, one decimal place, space before the unit | `38.4 GB`, `612 MB` |
| Throughput | Whole number | `612 MB/s` |
| Count | Thousands separator of the language | `48,210` |
| Progress | Done of planned, with spaces around the slash | `16 / 42` |
| Percent | No space | `38%` |
| Other units | Space before the unit | `2 h`, `35 mm`, `1/500 s`, `f/8`, `ISO 100` |
| Unknown value | En dash | `–` |
| Path | Home as `~`, mono, never translated | `~/Pictures/Archive` |
| List separator in one line | Middle dot with spaces | `18 files · Fujifilm X-T5` |
| Long list | First 10, then "… and 4 more" | |

Camera and lens names are shown as written in the file's metadata. File names, paths,
job codes and name templates are never changed in case or translated.

## 6.4 Messages

| Kind | Pattern | Example |
|---|---|---|
| Error | What failed: the reason. What to do. | "3 files failed: the disk is full. Choose another destination or free space." |
| Warning | What is unusual. What happens anyway. | "Samsung T7 is not connected. The import catches up when it returns." |
| Release | The source, then the verdict | "Fujifilm X-T5 can be formatted." / "Fujifilm X-T5 is not released yet: 26 files do not have 2 verified copies." |
| Empty | What is missing. How to get it. | "No source connected. Connect a camera or a card, or add a folder." |
| Field error | The rule that failed | "A job code cannot contain “/”." |
| Disabled reason | Why not, in the present | "Select at least one file to import." |

- The reasons the system gives use the fixed phrases of CLI-019 ("it does not exist",
  "permission denied", "the disk is full").
- An error never shows a code, a type name or a stack; those go to the log
  (ADR 0046), and the message offers "Log".

## 6.5 Words

Use the glossary (architecture §10) and no synonym. On screen:

| Use | Not |
|---|---|
| Source | Device (as the general word), media, input |
| Destination; backup destination | Target, folder, output; backup, mirror |
| Job code | Job Code, job name, session, event |
| Job; job queue | Task, transfer; list |
| Import profile ("Profile" where the context is clear) | Preset, configuration |
| Name template | Naming scheme, pattern, renaming |
| Asset; file; stack | Photo, image, picture as the general word (an asset can be a video) |
| Verified; verified copy | Checked, OK, safe copy |
| Can be formatted; not released yet | Safe to delete, done |
| Keep, Reject, Pending (pick state) | Pick, flag, unrated, open |
| Rating; color label; tag | Stars as a noun for the field; colour, flag; keyword (except the IPTC field "Keywords") |
| Keep RAW; Remove RAWs | Delete RAWs, clean up |
| Trash | Bin, recycle bin, delete |
| Storage location | Drive, volume (as the user-facing word), library path |
| Capture time | Date taken, shot date, timestamp |
| Timeline gap | Gap, interval, split |
| Loupe; grid | Preview, viewer; gallery |
| Sidecar; "XMP sidecar" at first mention | XMP file, metadata file |

"Color label" is spelled the American way on screen, as the XMP field is; the prose of
this concept uses British spelling like the rest of the repository.
