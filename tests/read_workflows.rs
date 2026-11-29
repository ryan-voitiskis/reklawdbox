//! Black-box parity checks for the shipped CLI and stdio MCP server.
//! The only databases these binaries can discover are newly generated test fixtures.
use rmcp::{RoleClient, ServiceExt, model::CallToolRequestParams, service::RunningService};
use rusqlite::Connection;
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    time::Duration,
};
use tempfile::TempDir;
use tokio::{process::Child, time::timeout};

#[path = "read_workflows/cues.rs"]
mod cues;
#[path = "read_workflows/health.rs"]
mod health;

const BINARY: &str = env!("CARGO_BIN_EXE_reklawdbox");
const DEADLINE: Duration = Duration::from_secs(20);
// The public Rekordbox 6/7 passphrase used by the production read-only adapter.
const PASSPHRASE: &str = "402fd482c38817c35ffa8ffb8c7d93143b749e7d315df7a81732a1ff43608497";

struct Fixture {
    _directory: TempDir,
    home: PathBuf,
    music: PathBuf,
    original_database: Vec<u8>,
    client: RunningService<RoleClient, ()>,
    server: Child,
}

fn isolated_command(home: &Path) -> Command {
    let mut cmd = Command::new(BINARY);
    cmd.env_clear()
        .current_dir(home)
        .env("HOME", home)
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_CACHE_HOME", home.join("cache"))
        .env("REKORDBOX_DB_PATH", home.join("master.db"));
    cmd
}

impl Fixture {
    async fn new(extra_sql: &str) -> Self {
        let directory = tempfile::tempdir().unwrap();
        let home = directory.path().canonicalize().unwrap();
        let music = home.join("Music");
        let crate_dir = music.join("crate_100%");
        let archive = music.join("crate_100%-archive");
        fs::create_dir_all(&crate_dir).unwrap();
        fs::create_dir(&archive).unwrap();
        // The scanners inspect extensions and bytes. Two pairs have identical contents.
        for (path, contents) in [
            (crate_dir.join("Original.wav"), "same bytes"),
            (crate_dir.join("Copy.wav"), "same bytes"),
            (crate_dir.join("Unimported.wav"), "unimported"),
            (archive.join("Other.wav"), "other bytes"),
            (archive.join("Other copy.wav"), "other bytes"),
        ] {
            fs::write(path, contents).unwrap();
        }
        let path = home.join("master.db");
        let db = Connection::open(&path).unwrap();
        db.pragma_update(None, "key", PASSPHRASE).unwrap();
        let escaped_music = music.to_str().unwrap().replace('\'', "''");
        for sql in [include_str!("read_workflows/library.sql"), extra_sql] {
            db.execute_batch(&sql.replace("@MUSIC@", &escaped_music))
                .unwrap();
        }
        drop(db);
        let original_database = fs::read(&path).unwrap();
        let mut cmd = isolated_command(&home);
        cmd.arg("mcp").stdin(Stdio::piped()).stdout(Stdio::piped());
        let mut server = tokio::process::Command::from(cmd)
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        let transport = (server.stdout.take().unwrap(), server.stdin.take().unwrap());
        let client = timeout(DEADLINE, ().serve(transport))
            .await
            .unwrap()
            .unwrap();
        Self {
            _directory: directory,
            home,
            music,
            original_database,
            client,
            server,
        }
    }

    fn cli_output(&self, args: &[&str]) -> Output {
        isolated_command(&self.home).args(args).output().unwrap()
    }

    fn cli(&self, args: &[&str], success: bool) -> Value {
        let out = self.cli_output(args);
        assert_eq!(
            out.status.success(),
            success,
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        serde_json::from_slice(&out.stdout).expect("CLI stdout must contain one JSON value")
    }

    async fn mcp(&self, tool: &'static str, args: Value) -> Value {
        let request =
            CallToolRequestParams::new(tool).with_arguments(args.as_object().unwrap().clone());
        let reply = timeout(DEADLINE, self.client.call_tool(request))
            .await
            .unwrap()
            .unwrap();
        assert_ne!(reply.is_error, Some(true), "{tool}: {reply:?}");
        reply.structured_content.unwrap_or_else(|| {
            serde_json::from_str(&reply.content[0].as_text().unwrap().text).unwrap()
        })
    }

    async fn finish(mut self) {
        self.client.cancel().await.unwrap();
        let status = timeout(DEADLINE, self.server.wait())
            .await
            .unwrap()
            .unwrap();
        assert!(status.success(), "MCP server exit: {status}");
        assert_eq!(
            fs::read(self.home.join("master.db")).unwrap(),
            self.original_database,
            "A read operation changed the encrypted fixture database"
        );
    }
}
