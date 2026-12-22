// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The capture time of MOV and MP4 videos (CORE-005).

#![allow(clippy::unwrap_used, reason = "tests may panic on bad fixtures")]

mod common;

use std::path::Path;

use common::CountingFileSystem;
use domain::{CaptureTime, LocalDateTime, UtcOffset};
use metadata::testing::{media_box, video, video_with_media};
use metadata::{CaptureTimeError, read_capture_time};

const MEGABYTE: u64 = 1_000_000;
/// 2026-10-17 14:05:09 UTC, in seconds since 1904-01-01.
const CREATED: u64 = 3_875_090_709;

fn created() -> CaptureTime {
    CaptureTime::new(LocalDateTime::new(2026, 10, 17, 14, 5, 9).unwrap())
        .with_offset(UtcOffset::UTC)
}

fn read(name: &str, content: &[u8]) -> Result<CaptureTime, CaptureTimeError> {
    let file_system = CountingFileSystem::new();
    file_system.add_file(Path::new(name), content);
    read_capture_time(&file_system, Path::new(name))
}

fn reason(name: &str, content: &[u8]) -> String {
    read(name, content).unwrap_err().to_string()
}

/// spec: CORE-005.15
#[test]
fn creation_time_of_both_header_versions_is_the_capture_time() {
    for (name, version) in [
        ("/card/clip.MOV", 0),
        ("/card/clip.MP4", 1),
        ("/card/MVI_1.mov", 0),
    ] {
        assert_eq!(
            read(name, &video(version, CREATED)).unwrap(),
            created(),
            "{name}"
        );
    }
}

/// A valid video whose `ftyp` names `brand` as its major brand.
fn video_of_brand(brand: [u8; 4]) -> Vec<u8> {
    let mut content = video(0, CREATED);
    content[8..12].copy_from_slice(&brand);
    content
}

/// spec: CORE-005.19
#[test]
fn a_video_of_any_other_major_brand_is_read() {
    for brand in [
        b"XAVC", b"MSNV", b"iso4", b"iso5", b"iso6", b"M4VH", b"dash",
    ] {
        let time = read("/card/clip.MP4", &video_of_brand(*brand));
        assert_eq!(time.unwrap(), created(), "{}", brand.escape_ascii());
    }
}

/// spec: CORE-005.20
#[test]
fn a_still_image_brand_is_not_read_as_a_video() {
    for brand in [
        b"heic", b"heix", b"heim", b"heis", b"hevc", b"hevx", b"mif1", b"msf1", b"avif", b"avis",
        b"crx ",
    ] {
        assert_eq!(
            reason("/card/clip.MP4", &video_of_brand(*brand)),
            "format not read",
            "{}",
            brand.escape_ascii()
        );
    }
}

/// spec: CORE-005.16
#[test]
fn video_without_a_creation_time_has_no_capture_time() {
    let no_moov = media_box(b"ftyp", b"qt  \0\0\0\0qt  ");
    let no_mvhd = [
        no_moov.clone(),
        media_box(b"moov", &media_box(b"trak", &[0; 8])),
    ]
    .concat();

    for content in [video(0, 0), video(1, 0), no_moov, no_mvhd] {
        assert_eq!(reason("/card/clip.MOV", &content), "no capture time");
    }
}

/// spec: CORE-005.17
#[test]
fn damaged_videos_give_a_reason_and_no_crash() {
    let mut outside = video(0, CREATED);
    outside[20..24].copy_from_slice(&u32::MAX.to_be_bytes());
    let mut cut_off = video(0, CREATED);
    cut_off.truncate(cut_off.len() - 80);
    let mut tiny_box = video(0, CREATED);
    tiny_box[20..24].copy_from_slice(&4_u32.to_be_bytes());
    let mut huge_large_size = media_box(b"ftyp", b"qt  ");
    huge_large_size.extend([0, 0, 0, 1, b'm', b'd', b'a', b't']);
    huge_large_size.extend(u64::MAX.to_be_bytes());

    for content in [outside, cut_off, tiny_box, huge_large_size] {
        let reason = reason("/card/clip.MOV", &content);
        assert!(reason.starts_with("damaged"), "{reason}");
    }
}

/// spec: CORE-005.18
#[test]
fn large_video_is_read_only_at_its_box_headers() {
    let content = video_with_media(0, CREATED, 50 * 1024 * 1024);
    let file_system = CountingFileSystem::new();
    file_system.add_file(Path::new("/card/long.MP4"), &content);

    let time = read_capture_time(&file_system, Path::new("/card/long.MP4"));

    assert_eq!(time.unwrap(), created());
    assert_eq!(file_system.opened(), 1);
    assert!(
        file_system.bytes_read() <= MEGABYTE,
        "{} bytes read",
        file_system.bytes_read()
    );
}
