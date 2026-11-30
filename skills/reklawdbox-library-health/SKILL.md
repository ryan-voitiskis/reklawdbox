---
name: reklawdbox-library-health
description: Check the health of a Rekordbox music collection. Use for missing audio, orphan files, tracks outside playlists, likely duplicates, or an explicitly requested byte-identical file check.
---

For a planning question, explain the four quick checks and the optional SHA-256 pass from this guide. A plan requires no library or filesystem access.

For a check on the DJ’s computer, use the installed Rust CLI. If the session has only the Reklawdbox MCP connection, use the corresponding tools below. If neither can reach the local collection, give the DJ the commands to run and ask for their JSON output.

1. Establish scope. If the DJ already named a folder or chose all discovered music folders, use that choice. Otherwise run `reklawdbox health roots` (MCP `read_library`), list the folders and report the single collection-wide track count (factory samplers excluded), and ask which folders to inspect. Wait for their choice. If a folder is unavailable, request a corrected scope.
2. Run `reklawdbox health quick --root "/chosen/folder"` or `reklawdbox health quick --all`. For several named folders, run each separately and label the results. The command emits JSON with a bounded sample and full counts. With MCP, use `scan_broken_links` with `suggest_relocations=false`, `scan_orphan_files`, `scan_playlist_coverage`, and `scan_duplicates` with `detection_level="metadata"`. For one folder, give every tool the same absolute `path_prefix` with a trailing slash. Omit the prefix only for all confirmed folders.
3. Open the report with the selected folder or folders and four labeled counts. Use `broken_count`, `orphan_count`, `uncovered_count`, and the duplicate groups’ `page.total`. Count the first three in tracks or files and the fourth in groups. A track can appear in several checks. Follow with representative examples and any scan errors or missing folders. A metadata match means the artist and title agree. The DJ decides what to keep.
4. For a deeper check, explain that exact mode reads candidate files and rehashes on each request. Get approval for the scope and the hashing before invoking `reklawdbox health exact --root "/chosen/folder"` or `--all` (MCP `scan_duplicates` with `detection_level="exact"`). To show more groups, pass the returned `page.next_offset` as `--offset` (MCP `offset`). Report any read errors. A routine quick check ends at step 3.

Keep the workflow offline and read-only. File moves, playlist edits, deletions and XML exports are separate user decisions.

For individual MCP scan parameters, duplicate pagination and recovery, consult [Library Health](references/library-health.md).
