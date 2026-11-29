//! Read cue rows and compare library snapshots after a manual Rekordbox edit.
use crate::adapters::rekordbox::cues;
use crate::application::cues as removal;
use clap::{Args, Subcommand};

#[derive(Args)]
pub(crate) struct CueArgs {
    #[command(subcommand)]
    command: CueCommand,
}

#[derive(Subcommand)]
enum CueCommand {
    /// List cue rows with stable pagination and full matching totals
    List {
        /// Rekordbox track ID (omit for the entire collection)
        #[arg(long)]
        track_id: Option<String>,
        /// Exact, case-sensitive cue comment (preserves white space)
        #[arg(long)]
        comment: Option<String>,
        /// Exclude loops and hot cues
        #[arg(long)]
        memory_points_only: bool,
        /// Number of rows (0 returns totals only, capped at 200)
        #[arg(long, default_value_t = 50)]
        limit: u32,
        /// Number of matching rows to skip
        #[arg(long, default_value_t = 0)]
        offset: u32,
    },
    /// Count matching memory points and fingerprint the protected rows
    PreviewRemoval(RemovalScope),
    /// Verify the preview after manual edits; a mismatch returns a nonzero exit
    VerifyRemoval {
        #[command(flatten)]
        scope: RemovalScope,
        /// Lowercase SHA-256 verification_fingerprint from the original preview
        #[arg(long,value_parser = removal::parse_fingerprint)]
        fingerprint: String,
    },
}

#[derive(Args)]
struct RemovalScope {
    /// Exact nonblank comment on the memory points
    #[arg(long,value_parser = removal::parse_comment)]
    comment: String,
    /// Rekordbox track ID (omit for the entire collection)
    #[arg(long)]
    track_id: Option<String>,
}

pub(super) fn run(args: CueArgs) -> Result<(), Box<dyn std::error::Error>> {
    let conn = super::library::open()?;
    match args.command {
        CueCommand::List {
            track_id,
            comment,
            memory_points_only,
            limit,
            offset,
        } => {
            let page = cues::list_cues(
                &conn,
                track_id.as_deref(),
                comment.as_deref(),
                memory_points_only,
                limit.min(cues::MAX_PAGE_SIZE),
                offset,
            )?;
            println!("{}", serde_json::to_string_pretty(&page)?);
        }
        CueCommand::PreviewRemoval(scope) => {
            let inventory =
                cues::removal_inventory(&conn, scope.track_id.as_deref(), &scope.comment)?;
            println!(
                "{}",
                serde_json::to_string_pretty(&removal::preview(inventory))?
            );
        }
        CueCommand::VerifyRemoval { scope, fingerprint } => {
            let inventory =
                cues::removal_inventory(&conn, scope.track_id.as_deref(), &scope.comment)?;
            let result = removal::verify(inventory, &fingerprint);
            println!("{}", serde_json::to_string_pretty(&result)?);
            if !result.verified {
                return Err("Cue removal did not match the preview".into());
            }
        }
    }
    Ok(())
}
