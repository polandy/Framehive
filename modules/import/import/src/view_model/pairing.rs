// SPDX-FileCopyrightText: 2026 Framehive contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use domain::AssetFileRole;

use crate::AssetFile;

/// Pairs the files of one source into assets: files with the same name stem and capture
/// time are one asset. The assets keep the order of their first file.
#[must_use]
pub fn pair_assets(files: Vec<AssetFile>) -> Vec<Vec<AssetFile>> {
    let mut assets: Vec<Vec<AssetFile>> = Vec::new();
    for file in files {
        let stem = split_name(&file.file_name).0.to_owned();
        let same = assets.iter_mut().find(|asset| {
            asset.first().is_some_and(|first| {
                split_name(&first.file_name).0 == stem
                    && first.capture_time == file.capture_time
                    && first.role != file.role
            })
        });
        match same {
            Some(asset) => asset.push(file),
            None => assets.push(vec![file]),
        }
    }
    for asset in &mut assets {
        asset.sort_by_key(|file| file.role != AssetFileRole::Raw);
    }
    assets
}

pub(super) fn split_name(name: &str) -> (&str, &str) {
    name.rsplit_once('.').unwrap_or((name, ""))
}
