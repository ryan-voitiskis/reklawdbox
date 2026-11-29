use crate::adapters::rekordbox as db;
use crate::application::audit::health;
use crate::mcp::audit::{
    DuplicateDetectionLevel, ScanBrokenLinksParams, ScanDuplicatesParams, ScanOrphanFilesParams,
    ScanPlaylistCoverageParams,
};
use crate::mcp::error::{db_error, mcp_internal_error, ok_json, ok_structured_json};
use crate::mcp::server::ReklawdboxServer;
pub(in crate::mcp) use health::ScanDuplicatesOutput;
use rmcp::{ErrorData as McpError, model::CallToolResult};

pub(in crate::mcp) fn handle_scan_playlist_coverage(
    conn: std::sync::MutexGuard<'_, rusqlite::Connection>,
    params: ScanPlaylistCoverageParams,
) -> Result<CallToolResult, McpError> {
    let search = params
        .filters
        .into_search_params(true, params.limit, params.offset)
        .map_err(mcp_internal_error)?;
    ok_json(&health::playlist_coverage(&conn, &search).map_err(db_error)?)
}

pub(in crate::mcp) async fn handle_scan_broken_links(
    server: &ReklawdboxServer,
    params: ScanBrokenLinksParams,
) -> Result<CallToolResult, McpError> {
    let (paths, roots) = {
        let conn = server.rekordbox_conn()?;
        let paths = db::all_track_paths(&conn, params.path_prefix.as_deref()).map_err(db_error)?;
        // The API supports arbitrary track path prefixes. Relocations can be in any content root.
        let roots = params
            .suggest_relocations
            .unwrap_or(true)
            .then(|| db::content_roots(&conn, true))
            .transpose()
            .map_err(db_error)?;
        (paths, roots)
    };
    let result = tokio::task::spawn_blocking(move || {
        health::broken_links(
            paths,
            roots,
            params.limit.unwrap_or(200).min(500) as usize,
            params.offset.unwrap_or(0) as usize,
        )
    })
    .await
    .map_err(|e| mcp_internal_error(e.to_string()))?;
    ok_json(&result)
}

pub(in crate::mcp) async fn handle_scan_orphan_files(
    server: &ReklawdboxServer,
    params: ScanOrphanFilesParams,
) -> Result<CallToolResult, McpError> {
    let imported = {
        let conn = server.rekordbox_conn()?;
        let roots = match params.path_prefix {
            Some(root) => vec![root],
            None => db::content_roots(&conn, true).map_err(db_error)?,
        };
        health::imported_paths(&conn, &roots).map_err(db_error)?
    };
    let result = tokio::task::spawn_blocking(move || {
        health::orphan_files(imported, params.limit.unwrap_or(200).min(1000) as usize)
    })
    .await
    .map_err(|e| mcp_internal_error(e.to_string()))?;
    ok_json(&result)
}

pub(in crate::mcp) async fn handle_scan_duplicates(
    server: &ReklawdboxServer,
    params: ScanDuplicatesParams,
) -> Result<CallToolResult, McpError> {
    let limit = params.limit.unwrap_or(50).min(200);
    let offset = params.offset.unwrap_or(0);
    let prefix = params.path_prefix.as_deref();
    let result = match params.detection_level.unwrap_or_default() {
        DuplicateDetectionLevel::Metadata => {
            health::metadata_duplicates(&*server.rekordbox_conn()?, prefix, limit, offset)
        }
        DuplicateDetectionLevel::Exact => {
            let paths =
                db::all_track_paths(&*server.rekordbox_conn()?, prefix).map_err(db_error)?;
            let roots = match prefix {
                Some(prefix) if prefix.ends_with('/') => Some(vec![prefix.to_owned()]),
                Some(_) => None, // Legacy callers can supply a partial filename prefix.
                None => {
                    Some(db::content_roots(&*server.rekordbox_conn()?, true).map_err(db_error)?)
                }
            };
            let matches = health::exact_matches(paths, roots)
                .await
                .map_err(|e| mcp_internal_error(e.to_string()))?;
            health::exact_duplicates(&*server.rekordbox_conn()?, matches, limit, offset)
        }
    };
    ok_structured_json(result.map_err(db_error)?)
}
