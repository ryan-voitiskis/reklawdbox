//! Standalone Library Health commands.
use crate::adapters::rekordbox as db;
use crate::application::audit::health;
use clap::{Args, Subcommand};
use serde_json::json;
use std::path::{Component, Path};

#[derive(Args)]
pub(crate) struct HealthArgs {
    #[command(subcommand)]
    command: HealthCommand,
}

#[derive(Subcommand)]
enum HealthCommand {
    /// Discover music folders from the database without scanning files
    Roots,
    /// Check broken links, orphan files, playlist coverage and metadata duplicates
    Quick(Scope),
    /// Find byte-identical files using SHA-256 (rehashes on each call)
    Exact {
        #[command(flatten)]
        scope: Scope,
        /// Number of duplicate groups to skip
        #[arg(long, default_value_t = 0)]
        offset: u32,
    },
}

#[derive(Args)]
struct Scope {
    /// Absolute music directory, as spelled in Rekordbox
    #[arg(long, required_unless_present = "all", conflicts_with = "all")]
    root: Option<String>,
    /// Use all discovered music folders
    #[arg(long, required_unless_present = "root")]
    all: bool,
    /// Maximum examples per check (full totals are always reported)
    #[arg(long, default_value_t = 10, value_parser = clap::value_parser!(u32).range(0..=200))]
    limit: u32,
}

impl Scope {
    fn directories(
        &self,
        conn: &rusqlite::Connection,
    ) -> Result<(Vec<String>, Option<String>), Box<dyn std::error::Error>> {
        let prefix = match self.root.as_deref() {
            Some(root) => {
                let path = Path::new(root);
                if !path.is_absolute() || path.components().any(|c| c == Component::ParentDir) {
                    return Err("--root needs an absolute directory path without '..'".into());
                }
                let normalized: std::path::PathBuf = path.components().collect();
                Some(format!(
                    "{}/",
                    normalized
                        .to_str()
                        .ok_or("Invalid root path")?
                        .trim_end_matches('/')
                ))
            }
            None => None,
        };
        let roots = match &prefix {
            Some(root) => vec![root.clone()],
            None => db::content_roots(conn, true)?,
        };
        let missing: Vec<_> = roots
            .iter()
            .filter(|root| !Path::new(root).is_dir())
            .cloned()
            .collect();
        if !missing.is_empty() {
            return Err(format!("Music folder is unavailable: {}", missing.join(", ")).into());
        }
        Ok((roots, prefix))
    }
}

pub(super) async fn run(args: HealthArgs) -> Result<(), Box<dyn std::error::Error>> {
    let conn = super::library::open()?;
    let result = match args.command {
        HealthCommand::Roots => json!({
            "content_roots": db::content_roots(&conn, true)?,
            "total_tracks": db::non_sampler_track_count(&conn)?,
        }),
        HealthCommand::Quick(scope) => {
            let (roots, prefix) = scope.directories(&conn)?;
            let search = db::SearchParams {
                path_prefix: prefix.clone(),
                exclude_samples: true,
                limit: Some(scope.limit),
                ..Default::default()
            };
            let prefix = prefix.as_deref();
            let paths = db::all_track_paths(&conn, prefix)?;
            let imported = health::imported_paths(&conn, &roots)?;
            let coverage = health::playlist_coverage(&conn, &search)?;
            let duplicates = health::metadata_duplicates(&conn, prefix, scope.limit, 0)?;
            let limit = scope.limit as usize;
            json!({
                "content_roots": roots,
                "broken_links": health::broken_links(paths, None, limit, 0),
                "orphan_files": health::orphan_files(imported, limit),
                "playlist_coverage": coverage,
                "metadata_duplicates": duplicates,
            })
        }
        HealthCommand::Exact { scope, offset } => {
            let (roots, prefix) = scope.directories(&conn)?;
            let paths = db::all_track_paths(&conn, prefix.as_deref())?;
            let matches = health::exact_matches(paths, Some(roots)).await?;
            serde_json::to_value(health::exact_duplicates(
                &conn,
                matches,
                scope.limit,
                offset,
            )?)?
        }
    };
    println!("{}", serde_json::to_string_pretty(&result)?);
    Ok(())
}
