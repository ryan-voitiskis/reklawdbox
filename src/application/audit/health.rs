//! Shared read-only library health queries and filesystem checks.
use crate::adapters::audio::scan_audio_directory;
use crate::adapters::{audio, rekordbox as db};
use crate::domain::pagination::{OffsetPage, offset_page_bounds};
use rusqlite::Connection;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

pub(crate) fn playlist_coverage(
    conn: &Connection,
    search: &db::SearchParams,
) -> rusqlite::Result<Value> {
    let result = db::tracks_not_in_any_playlist(conn, search)?;

    let coverage_pct = if result.total_tracks > 0 {
        ((result.total_tracks - result.uncovered_count) as f64 / result.total_tracks as f64) * 100.0
    } else {
        100.0
    };

    let json_result = serde_json::json!({
        "total_tracks": result.total_tracks,
        "uncovered_count": result.uncovered_count,
        "coverage_pct": (coverage_pct * 10.0).round() / 10.0,
        "tracks": result.tracks,
    });

    Ok(json_result)
}

pub(crate) fn broken_links(
    all_paths: Vec<db::TrackPathEntry>,
    roots: Option<Vec<String>>,
    limit: usize,
    offset: usize,
) -> Value {
    let checked = all_paths.len();
    let mut broken_links: Vec<db::TrackPathEntry> = Vec::new();
    for entry in all_paths {
        if audio::resolve_audio_path(&entry.path).is_err() {
            broken_links.push(entry);
        }
    }

    let relocation_map = if let Some(roots) = roots {
        if !broken_links.is_empty() {
            let mut map: HashMap<String, Vec<String>> = HashMap::new();
            for root in &roots {
                if let Ok(files) = scan_audio_directory(root, true, None) {
                    for file_path in files {
                        if let Some(fname) = std::path::Path::new(&file_path)
                            .file_name()
                            .and_then(|n| n.to_str())
                        {
                            map.entry(fname.to_lowercase()).or_default().push(file_path);
                        }
                    }
                }
            }
            Some(map)
        } else {
            None
        }
    } else {
        None
    };

    let total_broken = broken_links.len();
    let paginated = broken_links.iter().skip(offset).take(limit);

    let broken_results: Vec<serde_json::Value> = paginated
        .map(|entry| {
            let mut obj = serde_json::json!({
                "track_id": entry.id,
                "artist": entry.artist,
                "title": entry.title,
                "db_path": entry.path,
            });
            if let Some(ref map) = relocation_map {
                let filename = std::path::Path::new(entry.path.as_str())
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("");
                let decoded = percent_encoding::percent_decode_str(filename)
                    .decode_utf8()
                    .map(|s| s.to_string())
                    .unwrap_or_default();
                let mut suggestions: Vec<String> = Vec::new();
                if let Some(paths) = map.get(&filename.to_lowercase()) {
                    suggestions.extend(paths.iter().cloned());
                }
                if !decoded.is_empty()
                    && decoded != filename
                    && let Some(paths) = map.get(&decoded.to_lowercase())
                {
                    for p in paths {
                        if !suggestions.contains(p) {
                            suggestions.push(p.clone());
                        }
                    }
                }
                obj["suggested_relocations"] = serde_json::json!(suggestions);
            }
            obj
        })
        .collect();

    serde_json::json!({
        "checked": checked,
        "broken_count": total_broken,
        "broken_links": broken_results,
    })
}

pub(crate) type ImportedPaths = Vec<(String, usize, HashSet<String>)>;

pub(crate) fn imported_paths(
    conn: &Connection,
    roots: &[String],
) -> rusqlite::Result<ImportedPaths> {
    let mut imported_by_root: Vec<(String, usize, HashSet<String>)> = Vec::new();
    for root in roots {
        let imported = db::paths_imported_in_scope(conn, root)?;
        let mut expanded = HashSet::new();
        let mut raw_count = 0;
        for path in &imported {
            if db::is_sampler_path(path) {
                continue;
            }
            raw_count += 1;
            expanded.insert(path.clone());
            if let Ok(decoded) = percent_encoding::percent_decode_str(path).decode_utf8() {
                let decoded = decoded.to_string();
                if decoded != *path {
                    expanded.insert(decoded);
                }
            }
        }
        imported_by_root.push((root.clone(), raw_count, expanded));
    }
    Ok(imported_by_root)
}

pub(crate) fn orphan_files(imported_by_root: ImportedPaths, limit: usize) -> Value {
    let mut scanned_files = 0usize;
    let mut imported_count = 0usize;
    let mut orphans: Vec<(String, u64)> = Vec::new();
    let mut scan_errors: Vec<(String, String)> = Vec::new();

    for (root, raw_count, imported) in &imported_by_root {
        let disk_files = match scan_audio_directory(root, true, None) {
            Ok(f) => f,
            Err(e) => {
                scan_errors.push((root.clone(), e));
                continue;
            }
        };
        scanned_files += disk_files
            .iter()
            .filter(|p| !db::is_sampler_path(p))
            .count();
        imported_count += raw_count;

        let unmatched: Vec<_> = disk_files
            .iter()
            .filter(|file| !imported.contains(*file) && !db::is_sampler_path(file))
            .collect();
        if unmatched.is_empty() {
            continue;
        }
        let disk_paths: HashSet<_> = disk_files.iter().collect();
        let canonical_imports: HashSet<_> = imported
            .iter()
            .filter(|p| !disk_paths.contains(p))
            .filter_map(|p| std::fs::canonicalize(p).ok())
            .collect();
        for file_path in unmatched {
            if !std::fs::canonicalize(file_path).is_ok_and(|p| {
                p.to_str().is_some_and(|s| imported.contains(s)) || canonical_imports.contains(&p)
            }) {
                let size = std::fs::metadata(file_path).map(|m| m.len()).unwrap_or(0);
                orphans.push((file_path.clone(), size));
            }
        }
    }

    let orphan_count = orphans.len();

    let mut by_dir: BTreeMap<String, Vec<serde_json::Value>> = BTreeMap::new();
    for (reported, (path, size)) in orphans.iter().enumerate() {
        if reported >= limit {
            break;
        }
        let parent = std::path::Path::new(path)
            .parent()
            .map(|p| p.display().to_string())
            .unwrap_or_default();
        let filename = std::path::Path::new(path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        by_dir.entry(parent).or_default().push(serde_json::json!({
            "filename": filename,
            "size_bytes": size,
        }));
    }

    let mut result = serde_json::json!({
        "scanned_files": scanned_files,
        "imported_count": imported_count,
        "orphan_count": orphan_count,
        "orphans_by_directory": by_dir,
    });

    if !scan_errors.is_empty() {
        result["scan_errors"] = serde_json::json!(
            scan_errors
                .iter()
                .map(|(root, err)| serde_json::json!({ "root": root, "error": err }))
                .collect::<Vec<_>>()
        );
    }

    result
}

#[derive(Debug, serde::Serialize, schemars::JsonSchema)]
pub(crate) struct ScanDuplicatesOutput {
    detection_level: String,
    group_count: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    total_groups_found: Option<usize>,
    total_duplicate_tracks: usize,
    duplicate_groups: Vec<serde_json::Value>,
    page: OffsetPage,
    #[serde(skip_serializing_if = "Option::is_none")]
    hash_errors_count: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    unavailable_count: Option<usize>,
}

fn sort_exact_duplicate_groups(groups: &mut [(String, Vec<String>)]) {
    for (_, ids) in groups.iter_mut() {
        ids.sort();
    }
    groups.sort_by(|(left_hash, left_ids), (right_hash, right_ids)| {
        right_ids
            .len()
            .cmp(&left_ids.len())
            .then_with(|| left_hash.cmp(right_hash))
    });
}

pub(crate) fn metadata_duplicates(
    conn: &Connection,
    prefix: Option<&str>,
    limit: u32,
    offset: u32,
) -> rusqlite::Result<ScanDuplicatesOutput> {
    let duplicate_page = db::find_metadata_duplicates_page(conn, prefix, limit, offset)?;
    let (_, page) = offset_page_bounds(duplicate_page.total, offset as usize, limit as usize);

    let groups = duplicate_page
        .groups
        .into_iter()
        .map(|g| (format!("{} - {}", g.artist, g.title), g.track_ids))
        .collect::<Vec<_>>();
    duplicate_report(conn, &groups, page, "metadata", None, 0)
}

pub(crate) struct ExactMatches {
    groups: Vec<(String, Vec<String>)>,
    hash_errors: usize,
    unavailable: usize,
}

pub(crate) async fn exact_matches(
    track_paths: Vec<db::TrackPathEntry>,
    roots: Option<Vec<String>>,
) -> Result<ExactMatches, tokio::task::JoinError> {
    let (size_groups, unavailable) = tokio::task::spawn_blocking(move || {
        let roots = roots.map(|roots| {
            roots
                .into_iter()
                .filter_map(|root| std::fs::canonicalize(root).ok())
                .collect::<Vec<_>>()
        });
        let mut unavailable = 0;
        let mut sizes: HashMap<u64, Vec<(std::path::PathBuf, String)>> = HashMap::new();
        for entry in &track_paths {
            if let Ok(resolved) = audio::resolve_audio_path(&entry.path)
                && let Ok(path) = std::fs::canonicalize(&resolved)
                && roots
                    .as_ref()
                    .is_none_or(|roots| roots.iter().any(|root| path.starts_with(root)))
                && let Ok(meta) = std::fs::metadata(&path)
                && meta.is_file()
            {
                sizes
                    .entry(meta.len())
                    .or_default()
                    .push((path, entry.id.clone()));
            } else {
                unavailable += 1;
            }
        }
        sizes.retain(|_, v| v.len() > 1);
        (sizes, unavailable)
    })
    .await?;

    let sem = Arc::new(tokio::sync::Semaphore::new(8));
    let mut handles = Vec::new();

    for entries in size_groups.values() {
        for (path, track_id) in entries {
            let sem = sem.clone();
            let path = path.clone();
            let tid = track_id.clone();
            handles.push(tokio::spawn(async move {
                let _permit = sem.acquire().await.expect("semaphore closed");
                let hash = tokio::task::spawn_blocking(move || hash_file(&path))
                    .await
                    .unwrap_or_else(|e| Err(std::io::Error::other(e)));
                (tid, hash)
            }));
        }
    }

    let mut hash_errors_count = 0;
    let mut hash_groups: HashMap<String, Vec<String>> = HashMap::new();
    for handle in handles {
        let (track_id, hash_result) = handle.await?;
        match hash_result {
            Ok(hash) => {
                hash_groups.entry(hash).or_default().push(track_id);
            }
            Err(_) => {
                hash_errors_count += 1;
            }
        }
    }
    hash_groups.retain(|_, v| v.len() > 1);

    let mut ordered_hash_groups: Vec<_> = hash_groups.into_iter().collect();
    sort_exact_duplicate_groups(&mut ordered_hash_groups);

    Ok(ExactMatches {
        groups: ordered_hash_groups,
        hash_errors: hash_errors_count,
        unavailable,
    })
}

pub(crate) fn exact_duplicates(
    conn: &Connection,
    matches: ExactMatches,
    limit: u32,
    offset: u32,
) -> rusqlite::Result<ScanDuplicatesOutput> {
    let total = matches.groups.len();
    let (range, page) = offset_page_bounds(total, offset as usize, limit as usize);
    let groups = matches
        .groups
        .into_iter()
        .skip(range.start)
        .take(range.len())
        .map(|(hash, ids)| (format!("sha256:{hash}"), ids))
        .collect::<Vec<_>>();
    let mut report = duplicate_report(
        conn,
        &groups,
        page,
        "exact",
        Some(total),
        matches.hash_errors,
    )?;
    report.unavailable_count = (matches.unavailable > 0).then_some(matches.unavailable);
    Ok(report)
}

fn duplicate_report(
    conn: &Connection,
    groups: &[(String, Vec<String>)],
    mut page: OffsetPage,
    level: &str,
    exact_total: Option<usize>,
    errors: usize,
) -> rusqlite::Result<ScanDuplicatesOutput> {
    let all_ids: Vec<String> = groups
        .iter()
        .flat_map(|(_, ids)| ids.iter().cloned())
        .collect();
    let tracks = db::get_tracks_by_ids(conn, &all_ids)?;
    let memberships = db::playlist_membership_counts(conn, &all_ids)?;

    let track_map: HashMap<&str, &crate::domain::library::Track> =
        tracks.iter().map(|t| (t.id.as_str(), t)).collect();

    let mut total_dup_tracks = 0usize;
    let mut dup_groups = Vec::new();

    for (key, ids) in groups {
        let group_tracks: Vec<&crate::domain::library::Track> = ids
            .iter()
            .filter_map(|id| track_map.get(id.as_str()).copied())
            .collect();
        if group_tracks.len() < 2 {
            continue;
        }
        total_dup_tracks += group_tracks.len();
        let suggested = pick_suggested_keep(&group_tracks);
        let entries: Vec<serde_json::Value> = group_tracks
            .iter()
            .map(|t| track_to_dup_entry(t, memberships.get(&t.id).copied().unwrap_or(0)))
            .collect();
        dup_groups.push(serde_json::json!({
            "key": key,
            "suggested_keep": suggested,
            "tracks": entries,
        }));
    }

    page.returned = dup_groups.len();

    Ok(ScanDuplicatesOutput {
        detection_level: level.to_owned(),
        group_count: dup_groups.len(),
        total_groups_found: exact_total,
        total_duplicate_tracks: total_dup_tracks,
        duplicate_groups: dup_groups,
        page,
        hash_errors_count: (errors > 0).then_some(errors),
        unavailable_count: None,
    })
}

fn hash_file(path: &std::path::Path) -> std::io::Result<String> {
    use sha2::{Digest, Sha256};
    use std::io::Read;
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 8192];
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        hasher.update(&buffer[..n]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

fn pick_suggested_keep(tracks: &[&crate::domain::library::Track]) -> Option<String> {
    tracks
        .iter()
        .max_by(|a, b| {
            a.bit_rate
                .cmp(&b.bit_rate)
                .then(a.sample_rate.cmp(&b.sample_rate))
                .then(a.play_count.cmp(&b.play_count))
                .then(a.rating.cmp(&b.rating))
        })
        .map(|t| t.id.clone())
}

fn track_to_dup_entry(
    track: &crate::domain::library::Track,
    in_playlists: i32,
) -> serde_json::Value {
    serde_json::json!({
        "track_id": track.id,
        "artist": track.artist,
        "title": track.title,
        "file_path": track.file_path,
        "bitrate": track.bit_rate,
        "sample_rate": track.sample_rate,
        "file_type": track.file_kind,
        "rating": track.rating,
        "play_count": track.play_count,
        "in_playlists": in_playlists,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::library::{FileKind, Track};

    fn make_track(id: &str, bit_rate: i32, sample_rate: i32, play_count: i32, rating: u8) -> Track {
        Track {
            id: id.to_string(),
            title: String::new(),
            artist: String::new(),
            album: String::new(),
            genre: String::new(),
            bpm: 0.0,
            key: String::new(),
            rating,
            comments: String::new(),
            color: String::new(),
            color_code: 0,
            label: String::new(),
            remixer: String::new(),
            year: 0,
            length: 0,
            file_path: String::new(),
            play_count,
            bit_rate,
            sample_rate,
            file_kind: FileKind::Unknown(0),
            date_added: String::new(),
            position: None,
            played_at: None,
        }
    }

    #[test]
    fn test_pick_suggested_keep_prefers_higher_bitrate() {
        let low = make_track("low", 320, 44100, 10, 5);
        let high = make_track("high", 1411, 44100, 0, 0);
        assert_eq!(
            pick_suggested_keep(&[&low, &high]),
            Some("high".to_string())
        );
    }

    #[test]
    fn test_pick_suggested_keep_cascades_tiebreakers() {
        let a = make_track("a", 1411, 44100, 5, 3);
        let b = make_track("b", 1411, 44100, 5, 4); // same except higher rating
        assert_eq!(pick_suggested_keep(&[&a, &b]), Some("b".to_string()));
    }

    #[test]
    fn test_pick_suggested_keep_empty() {
        let result: Option<String> = pick_suggested_keep(&[]);
        assert_eq!(result, None);
    }

    #[test]
    fn scan_duplicates_page_exact_order_is_stable_and_non_overlapping() {
        let mut groups = vec![
            (
                "hash-z".to_string(),
                vec!["t4".to_string(), "t3".to_string()],
            ),
            (
                "hash-a".to_string(),
                vec!["t2".to_string(), "t1".to_string(), "t0".to_string()],
            ),
            (
                "hash-b".to_string(),
                vec!["t6".to_string(), "t5".to_string()],
            ),
        ];
        sort_exact_duplicate_groups(&mut groups);
        assert_eq!(
            groups
                .iter()
                .map(|(hash, _)| hash.as_str())
                .collect::<Vec<_>>(),
            ["hash-a", "hash-b", "hash-z"]
        );
        assert_eq!(groups[0].1, ["t0", "t1", "t2"]);

        let (first, first_page) = offset_page_bounds(groups.len(), 0, 2);
        let (second, second_page) = offset_page_bounds(groups.len(), 2, 2);
        assert_eq!(first, 0..2);
        assert_eq!(second, 2..3);
        assert_eq!(first_page.next_offset, Some(2));
        assert!(first_page.has_more);
        assert_eq!(second_page.next_offset, None);
        assert!(!second_page.has_more);
    }

    #[test]
    fn scan_duplicates_page_zero_and_beyond_end_are_terminal() {
        let (zero, zero_page) = offset_page_bounds(5, 2, 0);
        assert_eq!(zero, 2..2);
        assert_eq!(zero_page.returned, 0);
        assert_eq!(zero_page.next_offset, None);
        assert!(!zero_page.has_more);

        let (beyond, beyond_page) = offset_page_bounds(5, usize::MAX, 50);
        assert_eq!(beyond, 5..5);
        assert_eq!(beyond_page.returned, 0);
        assert_eq!(beyond_page.next_offset, None);
        assert!(!beyond_page.has_more);
    }
}
