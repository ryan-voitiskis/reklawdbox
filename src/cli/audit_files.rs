//! Report filename and embedded tag issues without opening a library or ledger.
use std::path::PathBuf;

use clap::Args;

use crate::application::audit::report;
use crate::domain::audit::IssueType;

#[derive(Args)]
pub(crate) struct AuditFilesArgs {
    /// Music directory to inspect recursively
    directory: PathBuf,
    /// Omit an audit issue type, for example GENRE_SET (repeatable)
    #[arg(long, value_name = "TYPE")]
    skip_issue_type: Vec<IssueType>,
}

pub(super) fn run(args: AuditFilesArgs) -> Result<(), Box<dyn std::error::Error>> {
    let skip = args.skip_issue_type.into_iter().collect();
    let result = match report::inspect(&args.directory, &skip) {
        Ok(report) => report,
        Err(error) => {
            let failure = serde_json::json!({
                "directory": args.directory.display().to_string(),
                "complete": false,
                "error": error,
            });
            println!("{failure}");
            std::process::exit(2);
        }
    };
    println!("{}", serde_json::to_string_pretty(&result)?);
    if !result.complete {
        return Err("File audit incomplete. See the warnings in the JSON report.".into());
    }
    Ok(())
}
