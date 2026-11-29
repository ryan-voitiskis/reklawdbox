use super::transport::{ListCuesParams, PreviewCueRemovalParams, VerifyCueRemovalParams};
use crate::adapters::rekordbox::cues;
use crate::application::cues as removal;
use crate::mcp::{db_error, ok_json};
use rmcp::{ErrorData as McpError, model::CallToolResult};
use rusqlite::Connection;

pub(in crate::mcp) fn list(
    conn: &Connection,
    p: ListCuesParams,
) -> Result<CallToolResult, McpError> {
    ok_json(
        &cues::list_cues(
            conn,
            p.track_id.as_deref(),
            p.comment_exact.as_deref(),
            p.memory_points_only.unwrap_or(false),
            p.limit.unwrap_or(50).min(cues::MAX_PAGE_SIZE),
            p.offset.unwrap_or(0),
        )
        .map_err(db_error)?,
    )
}

fn inventory(
    conn: &Connection,
    track: Option<&str>,
    comment: &str,
) -> Result<cues::RemovalInventory, McpError> {
    removal::parse_comment(comment).map_err(|message| McpError::invalid_params(message, None))?;
    cues::removal_inventory(conn, track, comment).map_err(db_error)
}

pub(in crate::mcp) fn preview(
    conn: &Connection,
    p: PreviewCueRemovalParams,
) -> Result<CallToolResult, McpError> {
    ok_json(&removal::preview(inventory(
        conn,
        p.track_id.as_deref(),
        &p.comment_exact,
    )?))
}

pub(in crate::mcp) fn verify(
    conn: &Connection,
    p: VerifyCueRemovalParams,
) -> Result<CallToolResult, McpError> {
    removal::parse_fingerprint(&p.verification_fingerprint)
        .map_err(|message| McpError::invalid_params(message, None))?;
    ok_json(&removal::verify(
        inventory(conn, p.track_id.as_deref(), &p.comment_exact)?,
        &p.verification_fingerprint,
    ))
}
