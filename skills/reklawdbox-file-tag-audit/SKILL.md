---
name: reklawdbox-file-tag-audit
description: Audit the filenames, embedded tags and artwork of an existing Rekordbox collection or folder. Use when the DJ wants to find or correct naming and file-tag inconsistencies.
---

For a one-time report on a chosen folder, run `reklawdbox audit-files "/path/to/crate" --skip-issue-type GENRE_SET`. Check `complete` and report unreadable paths alongside the findings. The command inspects filenames and tags without changing music files or opening a ledger. For a large report, read `counts_by_type` first and select representative findings. On older installations, inspect selected regular files with `reklawdbox read-tags --cover-art --json "/path/to/track"` for raw tags and artwork. A filename finding does not establish import status: before a rename, check every affected track in Rekordbox. Keep the existing path if import status is unknown.

Use [Collection Audit](references/collection-audit.md) for tracked scans, issue review, corrections and the Rekordbox handoff. Establish the scope first. If a playlist or track selection shares its folders with other tracks, inspect the exact selected paths with `read_file_tags`. The audit ledger scan walks a directory. Explain that scanning records local audit state. For an inspection of one file, use `reklawdbox read-tags --json "/path/to/track"` or MCP `read_file_tags`.

Offer the proposed fixes before writing tags or renaming files. A resolved audit issue is a ledger entry. Verify applied changes on disk and explain which tags the DJ needs to reload in Rekordbox. For missing audio, orphan files, playlist coverage or duplicate analysis, use Library Health.
