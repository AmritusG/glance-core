//! The codec label the header read gives every clip (MaCrate 0.18: shown on each cell and sorted by), on generated
//! movies (files_support/headers.rs `codec_cases`): every DXV variant, every HAP FourCC, ProRes, H.264, HEVC and the
//! other named FourCCs; no codec for a file without a QuickTime video track. Also: the label is the one the preview
//! shows (DXVKit Plus's `MediaInfo.codec_name`, or the DXV variant's label), on the same files.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

use glance_library::header::{dxv_label, extract_info};

mod files_support;
use files_support::headers;

#[test]
fn every_fixture_format_has_its_label() {
    let dir = std::env::temp_dir().join(format!("glance-library-codec-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut failures = Vec::new();
    for (name, bytes, want) in headers::codec_cases() {
        let path = dir.join(&name);
        std::fs::write(&path, bytes).unwrap();
        let got = extract_info(&path).stored_codec();
        if got != want {
            failures.push(format!("{name}: {got:?} != {want:?}"));
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn the_label_is_the_previews() {
    let dir = std::env::temp_dir().join(format!("glance-library-codec-preview-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut compared = 0;
    for (name, bytes, want) in headers::codec_cases() {
        if want.is_empty() {
            continue;
        }
        let path = dir.join(&name);
        std::fs::write(&path, bytes).unwrap();
        // What the preview's codec name is made of: the routed clip's info (DXV: its variant).
        let Ok(clip) = glance_media::route(&path) else { continue };
        let preview = match clip.info.dxv_variant {
            Some(v) => dxv_label(v).to_string(),
            None => clip.info.codec_name.clone(),
        };
        if preview.trim().is_empty() {
            continue;
        }
        assert_eq!(extract_info(&path).stored_codec(), preview, "{name}");
        compared += 1;
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(compared >= 8, "only {compared} files routed");
}
