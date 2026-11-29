---
name: reklawdbox-file-tag-audit
description: Audit the filenames, embedded tags and artwork of an existing Rekordbox collection or folder. Use when the DJ wants to find or correct naming and file-tag inconsistencies.
---

Use [Collection Audit](references/collection-audit.md) for the scan, issue ledger, review, correction and Rekordbox handoff. Establish the scope first. If a playlist or track selection shares its folders with other tracks, inspect the exact selected paths with `read_file_tags`. The audit ledger scan walks a directory. Explain that scanning records local audit state. For an inspection of one file, use `reklawdbox read-tags --json "/path/to/track"` or MCP `read_file_tags`.

Offer the proposed fixes before writing tags or renaming files. A resolved audit issue is a ledger entry. Verify applied changes on disk and explain which tags the DJ needs to reload in Rekordbox. For missing audio, orphan files, playlist coverage or duplicate analysis, use Library Health.
