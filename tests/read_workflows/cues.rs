use super::Fixture;
use serde_json::{Value, json};

const COMMENT: &str = "CUE(Auto)";
const CUE_FIXTURE: &str = include_str!("cues.sql");

async fn verify(f: &Fixture, fingerprint: &str, verified: bool, protected_match: bool) {
    let cli = f.cli(
        &[
            "cues",
            "verify-removal",
            "--track-id",
            "1",
            "--comment",
            COMMENT,
            "--fingerprint",
            fingerprint,
        ],
        verified,
    );
    let mcp = f
        .mcp(
            "verify_cue_removal",
            json!({
                "track_id":"1", "comment_exact":COMMENT, "verification_fingerprint":fingerprint
            }),
        )
        .await;
    assert_eq!(cli, mcp);
    assert_eq!(cli["verified"], verified);
    assert_eq!(cli["protected_library_matches"], protected_match);
}

#[tokio::test]
async fn cues_pagination_and_removal_verification_match_mcp() {
    let before = Fixture::new(CUE_FIXTURE).await;
    let all = before.cli(&["cues", "list"], true);
    assert_eq!(all, before.mcp("list_cues", json!({})).await);
    assert_eq!(all["total_cues"], 6);

    let pages: &[(u32, u32, &[&str])] =
        &[(0, 1, &["101"]), (1, 1, &["102"]), (2, 1, &[]), (0, 0, &[])];
    for &(offset, limit, ids) in pages {
        let page = before.cli(
            &[
                "cues",
                "list",
                "--track-id",
                "1",
                "--comment",
                COMMENT,
                "--memory-points-only",
                "--offset",
                &offset.to_string(),
                "--limit",
                &limit.to_string(),
            ],
            true,
        );
        assert_eq!(page, before.mcp("list_cues", json!({
            "track_id":"1","comment_exact":COMMENT,"memory_points_only":true,"offset":offset,"limit":limit
        })).await);
        assert_eq!(page["total_cues"], 2);
        let actual_ids: Vec<_> = page["cues"]
            .as_array()
            .unwrap()
            .iter()
            .map(|cue| cue["cue_id"].as_str().unwrap())
            .collect();
        assert_eq!(actual_ids, ids);
    }

    let inventory = before.cli(&["cues", "preview-removal", "--comment", COMMENT], true);
    assert_eq!(
        inventory,
        before
            .mcp("preview_cue_removal", json!({"comment_exact":COMMENT}))
            .await
    );
    assert_eq!(inventory["matched_memory_points"], 3);
    assert_eq!(inventory["matched_tracks"], 2);
    let preview = before.cli(
        &[
            "cues",
            "preview-removal",
            "--comment",
            COMMENT,
            "--track-id",
            "1",
        ],
        true,
    );
    assert_eq!(
        preview,
        before
            .mcp(
                "preview_cue_removal",
                json!({"track_id":"1","comment_exact":COMMENT})
            )
            .await
    );
    assert_eq!(preview["matched_memory_points"], 2);
    assert_eq!(preview["protected_cue_rows"], 4);
    let fingerprint = preview["verification_fingerprint"].as_str().unwrap();
    assert_eq!(fingerprint.len(), 64);
    verify(&before, fingerprint, false, true).await;
    before.finish().await;

    // Build separate simulated post-edit snapshots. Never edit a database the tested
    // programs have read, and compare their digest over the untouched protected rows.
    let after_sql = format!("{CUE_FIXTURE} DELETE FROM djmdCue WHERE ID IN ('101','102');");
    let after = Fixture::new(&after_sql).await;
    verify(&after, fingerprint, true, true).await;
    let empty = after.cli(
        &[
            "cues",
            "preview-removal",
            "--comment",
            COMMENT,
            "--track-id",
            "1",
        ],
        true,
    );
    assert_eq!(empty["matched_memory_points"], 0);
    assert_eq!(empty["verification_fingerprint"], Value::Null);
    assert_eq!(
        empty,
        after
            .mcp(
                "preview_cue_removal",
                json!({"track_id":"1","comment_exact":COMMENT})
            )
            .await
    );
    // Zero remaining matches in a different scope must still reject the saved fingerprint.
    let wrong_scope = after.cli(
        &[
            "cues",
            "verify-removal",
            "--track-id",
            "3",
            "--comment",
            COMMENT,
            "--fingerprint",
            fingerprint,
        ],
        false,
    );
    assert_eq!(
        wrong_scope,
        after
            .mcp(
                "verify_cue_removal",
                json!({
                    "track_id":"3", "comment_exact":COMMENT, "verification_fingerprint":fingerprint
                })
            )
            .await
    );
    assert_eq!(wrong_scope["remaining_memory_points"], 0);
    assert_eq!(wrong_scope["protected_library_matches"], false);
    assert_eq!(wrong_scope["verified"], false);
    after.finish().await;

    let damaged = Fixture::new(&format!(
        "{after_sql} UPDATE djmdCue SET Color=7 WHERE ID='104';"
    ))
    .await;
    verify(&damaged, fingerprint, false, false).await;
    damaged.finish().await;
}
