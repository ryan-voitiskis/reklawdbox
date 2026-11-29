---
name: reklawdbox-download-intake
description: Prepare new music downloads, loose tracks or albums for Rekordbox import. Use for inspecting audio tags and artwork, organizing an incoming release, or planning its folder and filename handoff.
---

For a plan, describe intake without opening any files. For a loose track or a selected album, start from the files the DJ named and inspect the requested fields. Local CLI examples are `reklawdbox read-tags --fields artist,title --cover-art --json "/path/to/track"` and `reklawdbox read-tags --help`. Use `read_file_tags` in a connected MCP session. Report the returned image format and byte size. To describe the artwork itself, inspect the image.

For a full release, read [Batch Import](references/batch-import.md). It covers provider lookups, previewing tag and art changes, naming, final placement and Rekordbox import. Confirm ambiguous release identity and the destination before moving files. Writing tags or embedding artwork changes audio files directly. Use the documented preview, backup and verification steps. Genre classification is a separate task.
