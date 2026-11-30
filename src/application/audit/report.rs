//! One-time folder inspection using the same filename and tag rules as a ledger scan.
use std::collections::{BTreeMap, HashSet};
use std::path::Path;

use serde::Serialize;
use serde_json::Value;

use super::scan::{detect_issues, walk_audio_files};
use crate::adapters::audio::tags::{FileReadResult, read_file_tags};
use crate::domain::audit::IssueType;
use crate::domain::audit::filename::{classify_track_context, detect_album_dirs};

#[derive(Serialize)]
pub(crate) struct Report {
    directory: String,
    files_in_scope: usize,
    files_read: usize,
    failed_reads: usize,
    pub(crate) complete: bool,
    counts_by_type: BTreeMap<&'static str, usize>,
    findings: Vec<Finding>,
    warnings: Vec<String>,
}

#[derive(Serialize)]
struct Finding {
    path: String,
    issue_type: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    detail: Option<Value>,
}

pub(crate) fn inspect(directory: &Path, skip: &HashSet<IssueType>) -> Result<Report, String> {
    let directory = directory
        .canonicalize()
        .map_err(|e| format!("Cannot open {}: {e}", directory.display()))?;
    if directory.parent().is_none() {
        return Err("Choose a music folder below the filesystem root".into());
    }

    let walk = walk_audio_files(&directory)?;
    let mut warnings = walk.warnings;
    let album_dirs = detect_album_dirs(&walk.files);
    let mut counts_by_type = BTreeMap::new();
    let mut findings = Vec::new();
    let mut failed_reads = 0;
    for path in &walk.files {
        let tags = read_file_tags(path, None, false);
        if let FileReadResult::Error { error, .. } = tags {
            failed_reads += 1;
            warnings.push(format!("Cannot read {}: {error}", path.display()));
            continue;
        }
        let context = classify_track_context(path, &album_dirs);
        for issue in detect_issues(path, &tags, &context, skip) {
            let issue_type = issue.issue_type.as_str();
            *counts_by_type.entry(issue_type).or_default() += 1;
            findings.push(Finding {
                path: path.display().to_string(),
                issue_type,
                detail: issue
                    .detail
                    .map(|s| serde_json::from_str(&s).unwrap_or(Value::String(s))),
            });
        }
    }
    Ok(Report {
        directory: directory.display().to_string(),
        files_in_scope: walk.files.len(),
        files_read: walk.files.len() - failed_reads,
        failed_reads,
        complete: !walk.had_errors && failed_reads == 0,
        counts_by_type,
        findings,
        warnings,
    })
}
