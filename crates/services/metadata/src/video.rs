// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The creation time of a MOV or MP4 video: the `mvhd` box inside the `moov` box
//! (ISO/IEC 14496-12), read through the box headers only (CORE-005, ADR 0009).

use domain::{CaptureTime, LocalDateTime, Timestamp, UtcOffset};

use crate::NoCaptureTime;
use crate::source::{Failure, Reader, Window, damaged};

const MOOV: &[u8; 4] = b"moov";
const MVHD: &[u8; 4] = b"mvhd";
/// The box types a movie file can start with besides `ftyp`.
const FIRST_BOX_TYPES: [&[u8; 4]; 5] = [b"moov", b"mdat", b"wide", b"free", b"skip"];
/// The major brands of `ftyp` of HEIF, AVIF and CR3 still images. Video has too many
/// brands to list them, so every other one is taken as a video (CORE-005).
const STILL_IMAGE_BRANDS: [&[u8; 4]; 11] = [
    b"heic", b"heix", b"heim", b"heis", b"hevc", b"hevx", b"mif1", b"msf1", b"avif", b"avis",
    b"crx ",
];
/// Seconds from 1904-01-01 to 1970-01-01, both UTC.
const SECONDS_1904_TO_1970: u64 = 2_082_844_800;
/// More boxes in one level than any camera writes; it bounds a walk over a damaged file.
const MAX_BOXES_PER_LEVEL: usize = 1_024;
const SMALL_HEADER: u64 = 8;
const LARGE_HEADER: u64 = 16;

/// Whether `header` starts like an ISO base media file.
pub(crate) fn is_video(header: &[u8]) -> bool {
    let is_one_of = |kinds: &[&[u8; 4]], bytes: &[u8]| kinds.iter().any(|kind| bytes == *kind);
    match header.get(4..8) {
        Some(b"ftyp") => header
            .get(8..12)
            .is_some_and(|brand| !is_one_of(&STILL_IMAGE_BRANDS, brand)),
        Some(kind) => is_one_of(&FIRST_BOX_TYPES, kind),
        None => false,
    }
}

/// The capture time of the video that fills `window`.
pub(crate) fn capture_time(
    reader: &mut Reader<'_>,
    window: Window,
) -> Result<CaptureTime, Failure> {
    let moov = find_box(reader, window, *MOOV)?;
    let mvhd = find_box(reader, moov, *MVHD)?;
    let seconds = creation_seconds(reader, mvhd)?;
    from_movie_seconds(seconds)
}

/// The content of the first box of `kind` directly inside `window`.
fn find_box(reader: &mut Reader<'_>, window: Window, kind: [u8; 4]) -> Result<Window, Failure> {
    let mut offset = 0;
    for _ in 0..MAX_BOXES_PER_LEVEL {
        if offset >= window.length() {
            break;
        }
        let header = box_header(reader, window, offset)?;
        if header.kind == kind {
            return window.part(offset + header.header_length, header.content_length, "box");
        }
        let end = offset.saturating_add(header.header_length.saturating_add(header.content_length));
        if end > window.length() {
            return Err(damaged(format!(
                "box at offset {offset} is outside the file"
            )));
        }
        offset = end;
    }
    Err(NoCaptureTime::Missing.into())
}

struct BoxHeader {
    kind: [u8; 4],
    header_length: u64,
    content_length: u64,
}

fn box_header(reader: &mut Reader<'_>, window: Window, offset: u64) -> Result<BoxHeader, Failure> {
    let bytes = reader.read(window, offset, 8, "box header")?;
    let size = u64::from(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]));
    let kind = [bytes[4], bytes[5], bytes[6], bytes[7]];
    let (header_length, total) = match size {
        // The box runs to the end of its container.
        0 => (SMALL_HEADER, window.length() - offset),
        1 => {
            let large = reader.read(window, offset + SMALL_HEADER, 8, "box size")?;
            let total = u64::from_be_bytes([
                large[0], large[1], large[2], large[3], large[4], large[5], large[6], large[7],
            ]);
            (LARGE_HEADER, total)
        }
        _ => (SMALL_HEADER, size),
    };
    let content_length = total
        .checked_sub(header_length)
        .ok_or_else(|| damaged(format!("box at offset {offset} is smaller than its header")))?;
    Ok(BoxHeader {
        kind,
        header_length,
        content_length,
    })
}

/// The creation time in the `mvhd` content: version 0 has 32 bits, version 1 has 64.
fn creation_seconds(reader: &mut Reader<'_>, mvhd: Window) -> Result<u64, Failure> {
    let version = reader.read(mvhd, 0, 1, "mvhd version")?[0];
    match version {
        0 => {
            let bytes = reader.read(mvhd, 4, 4, "mvhd creation time")?;
            Ok(u64::from(u32::from_be_bytes([
                bytes[0], bytes[1], bytes[2], bytes[3],
            ])))
        }
        1 => {
            let bytes = reader.read(mvhd, 4, 8, "mvhd creation time")?;
            Ok(u64::from_be_bytes([
                bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
            ]))
        }
        other => Err(damaged(format!("mvhd has version {other}"))),
    }
}

/// The UTC time `seconds` after 1904-01-01; zero means "unknown".
fn from_movie_seconds(seconds: u64) -> Result<CaptureTime, Failure> {
    if seconds == 0 {
        return Err(NoCaptureTime::Missing.into());
    }
    let invalid = || NoCaptureTime::Invalid {
        value: format!("{seconds} seconds since 1904"),
    };
    let unix = i64::try_from(seconds)
        .ok()
        .and_then(|seconds| seconds.checked_sub(i64::try_from(SECONDS_1904_TO_1970).ok()?))
        .ok_or_else(invalid)?;
    let time = LocalDateTime::from_timestamp(Timestamp::from_unix_seconds(unix), UtcOffset::UTC)
        .ok_or_else(invalid)?;
    Ok(CaptureTime::new(time).with_offset(UtcOffset::UTC))
}
