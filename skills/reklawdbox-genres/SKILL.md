---
name: reklawdbox-genres
description: Classify untagged Rekordbox tracks or audit the genres already assigned. Use for missing genre tags, reviewing existing classifications or ambiguous subgenre evidence.
---

Choose the guide from the actual request.

- For tracks with no genre, use [Genre Classification](references/genre-classification.md).
- To evaluate existing tags or a playlist’s genre assignments, use [Genre Audit](references/genre-audit.md).

For missing genres in a playlist or other selection, read its current tracks and keep only IDs whose genre is empty. Pass only those IDs to analysis, enrichment and classification. Omit `auto_stage` for a selected playlist or IDs. Show proposals and stage approved IDs with `update_tracks`.

For an audit within a playlist, folder or track list, keep only IDs with an existing genre and pass those IDs through coverage, analysis, enrichment and audit. Stop if the selection has no tagged tracks.

Respect the DJ’s scope, taxonomy and existing decisions. For a plan, explain the available evidence and review steps without inspecting or enriching tracks. For execution, use the connected MCP session, check analyzer and provider cache readiness, and distinguish missing evidence from a negative match. Alias suggestions and automatic alias staging are collection-wide. For a folder or playlist, review scoped track IDs and use `update_tracks` only for approved changes to those IDs. Preview all staged metadata before exporting XML from that same session.
