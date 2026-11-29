//! Open the same read-only library used by the local MCP server.
use crate::adapters::rekordbox as db;
use rusqlite::Connection;

pub(super) fn open() -> Result<Connection, Box<dyn std::error::Error>> {
    let path = db::resolve_effective_db_path(db::resolve_db_path().as_deref())?;
    Ok(db::open(
        path.to_str().ok_or("Database path is not valid UTF-8")?,
    )?)
}
