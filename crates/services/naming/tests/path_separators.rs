// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! A `/` or NUL in a value never adds a folder to a rendered path (IMPORT-001).

#![allow(clippy::unwrap_used, reason = "test helpers may panic on bad fixtures")]

use domain::LocalDateTime;
use naming::{AssetValues, CompatibilityMode, NameTemplate, RenderError};

fn with_job_code(job_code: &str) -> AssetValues {
    let time = LocalDateTime::new(2026, 10, 17, 14, 5, 9).unwrap();
    AssetValues {
        base_name: "DSC_0042".to_owned(),
        capture_time: time,
        import_time: time,
        job_code: Some(job_code.to_owned()),
        sequence_number: None,
        camera_model: None,
    }
}

fn render(job_code: &str, mode: CompatibilityMode) -> Result<String, RenderError> {
    NameTemplate::parse("{job}/{name}.{ext}").unwrap().render(
        &with_job_code(job_code),
        "DSC_0042.RAF",
        mode,
    )
}

/// spec: IMPORT-001.16
#[test]
fn compatibility_mode_replaces_a_slash_in_a_value() {
    let path = render("../a/b", CompatibilityMode::On);

    assert_eq!(path.unwrap(), ".._a_b/DSC_0042.RAF");
}

/// spec: IMPORT-001.18
#[test]
fn without_compatibility_mode_a_slash_or_nul_in_a_value_cannot_be_named() {
    for job_code in ["../a", "a\u{0}b"] {
        let path = render(job_code, CompatibilityMode::Off);

        assert_eq!(
            path,
            Err(RenderError::InvalidSegment {
                segment: job_code.to_owned()
            })
        );
    }
}

/// spec: IMPORT-023.1
#[test]
fn a_name_without_room_for_a_suffix_and_part_cannot_be_named() {
    let name = |length: usize| {
        NameTemplate::parse("{job}.{ext}").unwrap().render(
            &with_job_code(&"a".repeat(length - ".RAF".len())),
            "DSC_0042.RAF",
            CompatibilityMode::On,
        )
    };

    assert!(name(245).is_ok());
    assert!(matches!(
        name(246),
        Err(RenderError::SegmentTooLong {
            bytes: 246,
            limit: 245,
            ..
        })
    ));
}

/// spec: IMPORT-023.2
#[test]
fn a_folder_may_use_all_255_bytes() {
    let folder = |length: usize| {
        NameTemplate::parse("{job}/{name}.{ext}").unwrap().render(
            &with_job_code(&"a".repeat(length)),
            "DSC_0042.RAF",
            CompatibilityMode::On,
        )
    };

    assert!(folder(255).is_ok());
    assert!(matches!(
        folder(256),
        Err(RenderError::SegmentTooLong { limit: 255, .. })
    ));
}
