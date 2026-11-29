use crate::adapters::rekordbox::cues::RemovalInventory;
use serde::Serialize;

pub(crate) fn parse_comment(value: &str) -> Result<String, &'static str> {
    if value.trim().is_empty() {
        Err("Provide a nonblank exact memory point comment")
    } else {
        Ok(value.to_owned())
    }
}

pub(crate) fn parse_fingerprint(value: &str) -> Result<String, &'static str> {
    if value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        Ok(value.to_owned())
    } else {
        Err("Expected the lowercase SHA-256 fingerprint from preview_cue_removal")
    }
}

#[derive(Serialize)]
pub(crate) struct RemovalPreview {
    matched_memory_points: usize,
    matched_tracks: usize,
    protected_cue_rows: usize,
    active_tracks: usize,
    verification_fingerprint: Option<String>,
}

pub(crate) fn preview(inventory: RemovalInventory) -> RemovalPreview {
    RemovalPreview {
        matched_memory_points: inventory.target_count,
        matched_tracks: inventory.target_tracks,
        protected_cue_rows: inventory.protected_count,
        active_tracks: inventory.active_tracks,
        verification_fingerprint: (inventory.target_count > 0).then_some(inventory.fingerprint),
    }
}

#[derive(Serialize)]
pub(crate) struct RemovalVerification {
    pub(crate) verified: bool,
    remaining_memory_points: usize,
    protected_library_matches: bool,
    protected_cue_rows: usize,
    active_tracks: usize,
}

pub(crate) fn verify(current: RemovalInventory, expected: &str) -> RemovalVerification {
    let protected_library_matches = current.fingerprint == expected;
    RemovalVerification {
        verified: protected_library_matches && current.target_count == 0,
        remaining_memory_points: current.target_count,
        protected_library_matches,
        protected_cue_rows: current.protected_count,
        active_tracks: current.active_tracks,
    }
}
