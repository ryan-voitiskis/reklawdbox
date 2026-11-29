use super::Fixture;
use serde_json::json;

#[tokio::test]
async fn health_roots_quick_and_exact_match_mcp() {
    let f = Fixture::new("").await;
    let selected = f.music.join("crate_100%");
    let selected = selected.to_str().unwrap();
    let stats = f.mcp("read_library", json!({})).await;
    let roots = f.cli(&["health", "roots"], true);
    assert_eq!(stats["total_tracks"], 5);
    assert_eq!(
        stats["content_roots"],
        json!([format!("{}/", f.music.display())])
    );
    assert_eq!(roots["total_tracks"], stats["total_tracks"]);
    assert_eq!(roots["content_roots"], stats["content_roots"]);

    // The selected folder contains literal SQL wildcards and shares a prefix with its sibling.
    for (scope, size, groups) in [(vec!["--root", selected], 3, 1), (vec!["--all"], 5, 2)] {
        let args = |command| [&["health", command][..], &scope].concat();
        let quick = f.cli(&args("quick"), true);
        let mut filter = json!({ "limit": 10 });
        if scope[0] == "--root" {
            filter["path_prefix"] = format!("{selected}/").into();
        }
        for (key, tool) in [
            ("broken_links", "scan_broken_links"),
            ("orphan_files", "scan_orphan_files"),
            ("playlist_coverage", "scan_playlist_coverage"),
            ("metadata_duplicates", "scan_duplicates"),
        ] {
            let mut params = filter.clone();
            if tool == "scan_broken_links" {
                params["suggest_relocations"] = false.into();
            }
            if tool == "scan_duplicates" {
                params["detection_level"] = "metadata".into();
            }
            assert_eq!(
                quick[key],
                f.mcp(tool, params).await,
                "quick {scope:?}: {key}"
            );
        }
        assert_eq!(quick["broken_links"]["checked"], size);
        assert_eq!(quick["broken_links"]["broken_count"], 1);
        assert_eq!(quick["broken_links"]["broken_links"][0]["track_id"], "3");
        assert_eq!(quick["orphan_files"]["orphan_count"], 1);
        assert_eq!(
            quick["orphan_files"]["orphans_by_directory"][selected][0]["filename"],
            "Unimported.wav"
        );
        assert_eq!(quick["playlist_coverage"]["uncovered_count"], size - 1);
        assert_eq!(quick["metadata_duplicates"]["group_count"], groups);
        filter["detection_level"] = "exact".into();
        let exact = f.cli(&args("exact"), true);
        assert_eq!(exact, f.mcp("scan_duplicates", filter).await);
        assert_eq!(exact["group_count"], groups);
        assert_eq!(exact["total_duplicate_tracks"], 2 * groups);
    }
    let second = f.cli(
        &["health", "exact", "--all", "--limit", "1", "--offset", "1"],
        true,
    );
    assert_eq!(
        second,
        f.mcp(
            "scan_duplicates",
            json!({"detection_level":"exact", "limit":1, "offset":1})
        )
        .await
    );
    assert_eq!(second["group_count"], 1);
    assert_eq!(second["total_groups_found"], 2);
    for invalid in [
        vec![],
        vec!["--limit", "1"],
        vec!["--all", "--root", selected],
    ] {
        let out = f.cli_output(&[&["health", "quick"][..], &invalid].concat());
        assert!(!out.status.success(), "invalid scope accepted: {invalid:?}");
    }
    f.finish().await;
}

#[cfg(unix)]
#[tokio::test]
async fn health_exact_reports_missing_and_out_of_scope_files() {
    let f = Fixture::new(
        "INSERT INTO djmdContent (ID, UUID, Title, FolderPath) VALUES
        ('6','u6','Escaping link','@MUSIC@/crate_100%/Link.wav'),
        ('7','u7','Escaping parent','@MUSIC@/crate_100%/../crate_100%-archive/Other.wav');",
    )
    .await;
    let selected = f.music.join("crate_100%");
    // Both additional rows resolve to the same outside file. Hashing them would create
    // a second duplicate group even though neither resolved file is inside the scope.
    std::os::unix::fs::symlink(
        f.music.join("crate_100%-archive/Other.wav"),
        selected.join("Link.wav"),
    )
    .unwrap();
    let result = f.cli(
        &["health", "exact", "--root", selected.to_str().unwrap()],
        true,
    );
    let from_mcp = f.mcp("scan_duplicates", json!({
        "detection_level":"exact", "path_prefix":format!("{}/", selected.display()), "limit":10
    })).await;
    assert_eq!(result, from_mcp);
    assert_eq!(result["unavailable_count"], 3); // Missing.wav plus the two escapes.
    assert!(result.get("hash_errors_count").is_none());
    assert_eq!(result["group_count"], 1);
    assert_eq!(result["total_duplicate_tracks"], 2);
    let ids: Vec<_> = result["duplicate_groups"][0]["tracks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["track_id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["1", "2"]);
    f.finish().await;
}

#[tokio::test]
async fn health_scopes_case_and_unicode_aliases_by_filesystem_identity() {
    let f = Fixture::new(
        "INSERT INTO djmdContent (ID, UUID, Title, FolderPath) VALUES
        ('80','u80','Base spelling','@MUSIC@/Fête/Base.wav'),
        ('81','u81','Case alternative','@MUSIC@/FÊTE/Upper.wav'),
        ('82','u82','Unicode alternative','@MUSIC@/Fe\u{302}te/Decomposed.wav');",
    )
    .await;
    let base = f.music.join("Fête");
    std::fs::create_dir(&base).unwrap();
    std::fs::write(base.join("marker.txt"), b"same directory").unwrap();
    std::fs::write(base.join("Base.wav"), b"base").unwrap();
    let mut visible_ids = vec!["80"];
    for (folder, filename, id) in [
        ("FÊTE", "Upper.wav", "81"),
        ("Fe\u{302}te", "Decomposed.wav", "82"),
    ] {
        let folder = f.music.join(folder);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join(filename), filename.as_bytes()).unwrap();
        // Probe the actual filesystem. Case or normalization variants may refer to
        // the same directory on macOS and to distinct directories on Linux.
        if folder.join("marker.txt").is_file() {
            visible_ids.push(id);
        }
    }
    let quick = f.cli(&["health", "quick", "--root", base.to_str().unwrap()], true);
    let expected = f
        .mcp(
            "scan_playlist_coverage",
            json!({
                "limit":10, "path_prefix":format!("{}/", base.display())
            }),
        )
        .await;
    assert_eq!(quick["playlist_coverage"], expected);
    let mut actual_ids: Vec<_> = expected["tracks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|track| track["id"].as_str().unwrap())
        .collect();
    actual_ids.sort_unstable();
    assert_eq!(actual_ids, visible_ids);
    assert_eq!(quick["broken_links"]["checked"], visible_ids.len());
    assert_eq!(quick["orphan_files"]["orphan_count"], 0);
    f.finish().await;
}
