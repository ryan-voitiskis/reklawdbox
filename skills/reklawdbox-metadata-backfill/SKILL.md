---
name: reklawdbox-metadata-backfill
description: Fill missing record labels, release years and albums in Rekordbox using tags and release evidence. Use when the DJ asks to backfill those collection fields or resolve conflicting release metadata.
---

Read [Metadata Backfill](references/metadata-backfill.md) for selection, evidence, previews and the XML handoff. Start from the requested fields and track or folder scope. For a planning request, explain the evidence and approval steps without opening the library or contacting providers.

The backfill tools apply collection-wide and default to staging. For assessment, use `dry_run=true`; keep `auto_enrich` off unless requested. When the DJ selects one playlist, release or folder, skip all three collection-wide backfill calls, including dry runs. Resolve the selection to track IDs and inspect evidence only for those IDs. Carry only those explicit IDs through cache checks and authorized enrichment. Stage only the approved IDs using `update_tracks`.

Use a connected Reklawdbox MCP session for staging. Read Discogs `searched_percent` as the percentage already searched. Check current cache coverage, present conflicting sources or ambiguous album names, and preview the changes. Staged edits belong to that server session. The label-research export gate applies if an earlier `backfill_labels` in that session reported unresolved labels. An unrelated unlabeled track alone does not trigger it. Inspect the entire pending set before any explicitly approved export because it can include other work.
