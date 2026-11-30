## Constraints

- **Read-only scanning.** No files are modified, moved, or deleted by these tools.
- **No staging or export.** Do not stage metadata, do not export XML, and do not create workflow state.
- **Offline.** Do not use online services for any Library Health tier.
- **Results are point-in-time snapshots.** Run scans after any Rekordbox import/export or file system changes.
- **Samplers excluded.** All scans ignore Rekordbox factory sampler files.
- **Manual decisions.** Metadata matches are clues; exact hashes establish identical bytes. Neither result authorizes deletion. The user decides every follow-up, and no deletion occurs in this workflow.

## Prerequisites

- A local Reklawdbox CLI or a connected Reklawdbox MCP server. For standalone commands, see the [CLI reference](https://reklawdbox.com/cli/#health).
- Read access to every music folder the user wants to inspect
- No external tools required — all scanning is built in

## Quick check (default)

For a generic health-check request, use Quick check. Do not include exact duplicate hashing unless the user explicitly chooses a deeper tier.

### 1. Load the library and confirm scope

```
read_library
```

List the discovered `content_roots`. Report `total_tracks` once for the collection, excluding factory sampler tracks. The response has no per-folder counts. Use the folders the DJ selected. If the scope is still open, ask which folders to check and wait for the answer before scanning files. If a discovered music folder is missing, ask the user to correct or narrow the scope.

For all confirmed roots, omit `path_prefix`. For one folder, pass its absolute path with a trailing slash as `path_prefix` in every scoped call below. For several selected folders, run and report each folder separately.

### 2. Scan for broken links

```
scan_broken_links(path_prefix="/confirmed/scope/", suggest_relocations=false, limit=200)
```

Checks whether the recorded audio paths resolve on disk. Quick check leaves relocation suggestions off so the scan stays within the chosen folders. A separately requested relocation search can inspect all content roots.

**If broken links are found:** Review the reported paths. File moves must be done manually in Rekordbox (Preferences > Advanced > Database Management > Relocate) or by correcting the directory structure.

### 3. Scan for orphan files

```
scan_orphan_files(path_prefix="/confirmed/scope/", limit=200)
```

Finds audio files on disk that are not imported into Rekordbox and groups results by directory.

**If orphans are found:** Review them. The user can later import wanted files into Rekordbox via drag-and-drop, or decide manually whether an unwanted file should be deleted outside this workflow.

### 4. Check playlist coverage

```
scan_playlist_coverage(path_prefix="/confirmed/scope/", limit=200)
```

Finds tracks not assigned to any playlist. It also accepts the shared search filters (`genre`, `artist`, `bpm_min`, `bpm_max`, `has_label`, and others) when the user asks for a narrower subset.

**If uncovered tracks are found:** Review and assign wanted tracks to playlists, or accept that some tracks are intentionally unplaylisted.

### 5. Find likely metadata duplicates

```
scan_duplicates(detection_level="metadata", path_prefix="/confirmed/scope/", limit=50)
```

Groups tracks by matching artist and title. Each group includes a `suggested_keep` recommendation based on audio quality (bitrate > sample rate > play count > rating), but this is only a review clue.

Use the first page for representative examples. When the DJ asks for more groups, continue with `offset=page.next_offset` while `page.has_more` is true. `group_count` and `total_duplicate_tracks` describe the returned page; `page.total` is the full group count for the selected scope.

### 6. Summarize

Report the four labeled counts first for the confirmed scope: broken links, orphan files, tracks outside playlists, and likely metadata-duplicate groups. A track can appear in several checks, and one duplicate group can contain multiple tracks. Follow with a small number of representative examples, the confirmed scope, and relevant limitations such as unreadable folders, capped result pages, or sampler exclusions. Suggest next questions, but ask before any follow-up action.

Do not run exact duplicate hashing during Quick check, even when the user asked for a “health check” without further qualification.

## Exact duplicate check (optional)

This follow-up hashes audio files and reports only byte-identical groups. Report `unavailable_count` when a file is unavailable or resolves outside the selected folders. It can take materially longer than Quick check.

Confirm the folder scope again. Explain that exact mode rehashes on every request, so a large scope can take a while. Receive explicit approval immediately before this call:

```
scan_duplicates(detection_level="exact", path_prefix="/confirmed/scope/", limit=50)
```

For all confirmed music folders, omit `path_prefix`; for one folder, use the exact confirmed root with a trailing slash. Do not guess or broaden the scope.

Traverse results with `offset=page.next_offset` while `page.has_more` is true. Exact mode rehashes on every request, so do not modify files or the Rekordbox scope during traversal. If either changes, restart at offset zero. A zero limit returns an empty terminal page. Exact mode still computes the total and can read candidate files.

Show duplicate groups and explain why `suggested_keep` appears safer, while making clear that identical bytes do not prove which path the user wants to retain. The user decides, and no deletion occurs in this workflow.

## Complete guided check (optional)

Run Quick check first. Display its count summary, representative examples, confirmed scope, and limitations. Then ask the user explicitly whether to run Exact duplicate check for that scope. Start exact hashing only after the user says yes; otherwise stop after the quick summary.

## Manual follow-up and recovery

- Broken links: use Rekordbox's relocation flow or correct the directory structure manually.
- Orphan files: import wanted files by drag-and-drop, or decide outside this workflow whether unwanted files should be removed.
- Playlist gaps: assign tracks to playlists or leave intentionally unplaylisted tracks alone.
- Duplicate groups: use metadata and exact results as evidence, review `suggested_keep`, and make the final keep/remove decision manually in Rekordbox or the filesystem.
- After any import, move, deletion, scope change, or access fix, rerun the affected scans before trusting the new totals.
