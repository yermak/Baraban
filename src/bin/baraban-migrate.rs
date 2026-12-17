//! One-time migration: reads the old Baraban Postgres data (and saved player/map
//! lists) and writes them into the new SQLite file. Safe to run again: games
//! already present are skipped.
//!
//! Usage: baraban-migrate [--pgdata DIR] [--pgbin DIR] [--data DIR]

#[path = "../db.rs"]
#[allow(dead_code)]
mod db;
#[path = "../localstore.rs"]
mod localstore;
#[path = "../logic.rs"]
#[allow(dead_code)]
mod logic;
#[path = "../paths.rs"]
#[allow(dead_code)]
mod paths;

use std::io::{IsTerminal, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (code, msg) = match run(&args) {
        Ok(msg) => (0, msg),
        Err(e) => (1, format!("Migration failed: {e}")),
    };
    println!("{msg}");
    // The app runs this tool hidden on first start and reads the outcome from here.
    let _ = std::fs::write(paths::data_dir(&args).join("migrate.log"), &msg);
    if std::io::stdin().is_terminal() && !args.iter().any(|a| a == "--no-pause") {
        println!("\nPress Enter to close.");
        let _ = std::io::stdin().read(&mut [0u8]);
    }
    std::process::exit(code);
}

fn run(args: &[String]) -> Result<String, String> {
    let old = paths::old_dir();
    let pgdata = paths::flag(args, "--pgdata").map(PathBuf::from).unwrap_or_else(|| old.join("pgdata"));
    let dir = paths::data_dir(args);
    std::fs::create_dir_all(&dir).map_err(|e| format!("create {}: {e}", dir.display()))?;
    let db_path = dir.join("baraban.db");
    let mut conn = db::open(&db_path).map_err(|e| format!("open {}: {e}", db_path.display()))?;
    let mut report = vec![format!("New database: {}", db_path.display())];

    // Saved player/map lists from the old window's local storage.
    let (players, maps) = localstore::read(&old.join("Local Storage").join("leveldb"));
    for (key, val) in [("players", players), ("maps", maps)] {
        match val {
            Some(v) if db::get_setting(&conn, key).is_none_or(|s| s.trim().is_empty()) => {
                db::set_setting(&conn, key, &v).map_err(|e| e.to_string())?;
                report.push(format!("Copied saved {key} list ({} lines).", v.lines().count()));
            }
            _ => {}
        }
    }

    if !pgdata.join("PG_VERSION").exists() {
        report.push(format!("No old games found at {} - nothing to migrate.", pgdata.display()));
        db::set_setting(&conn, "migrated", &db::now()).map_err(|e| e.to_string())?;
        return Ok(report.join("\n"));
    }
    let pgbin = match paths::flag(args, "--pgbin") {
        Some(p) => PathBuf::from(p),
        None => find_pgbin().ok_or(
            "old games exist, but the old app's database program (pgbin) wasn't found. \
             Keep the old Baraban installed or pass --pgbin <folder>.",
        )?,
    };
    let n = migrate_games(&mut conn, &pgdata, &pgbin)?;
    db::set_setting(&conn, "migrated", &db::now()).map_err(|e| e.to_string())?;
    report.push(format!("Migrated {n} new game(s) from {}.", pgdata.display()));
    Ok(report.join("\n"))
}

fn find_pgbin() -> Option<PathBuf> {
    let env = |k: &str| std::env::var_os(k).map(PathBuf::from);
    let exe_dir = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf));
    [
        env("LOCALAPPDATA").map(|p| p.join("Programs").join("Baraban").join("resources").join("pgbin")),
        env("ProgramFiles").map(|p| p.join("Baraban").join("resources").join("pgbin")),
        exe_dir.map(|p| p.join("pgbin")),
    ]
    .into_iter()
    .flatten()
    .find(|p| p.join("bin").join(pg_ctl_name()).exists())
}

fn pg_ctl_name() -> &'static str {
    if cfg!(windows) { "pg_ctl.exe" } else { "pg_ctl" }
}

fn quiet(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    // Null stdio: postgres inherits handles and would keep a pipe open forever.
    cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())
}

/// Temporary copy of the old cluster, served by the old Postgres on a free port.
/// Dropping it stops that server and removes the copy.
struct TempServer {
    pg_ctl: PathBuf,
    work: PathBuf,
    running: bool,
}

impl Drop for TempServer {
    fn drop(&mut self) {
        if self.running {
            let _ = quiet(Command::new(&self.pg_ctl).arg("-D").arg(self.work.join("pgdata")).args(["-m", "immediate", "-w", "stop"])).status();
        }
        let _ = std::fs::remove_dir_all(&self.work);
    }
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let name = entry.file_name();
        // The old app may be running: its lock file must not come along.
        if name == "postmaster.pid" {
            continue;
        }
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &to.join(&name))?;
        } else {
            std::fs::copy(entry.path(), to.join(&name))?;
        }
    }
    Ok(())
}

fn migrate_games(conn: &mut rusqlite::Connection, pgdata: &Path, pgbin: &Path) -> Result<usize, String> {
    let mut srv = TempServer {
        pg_ctl: pgbin.join("bin").join(pg_ctl_name()),
        work: std::env::temp_dir().join(format!("baraban-migrate-{}", std::process::id())),
        running: false,
    };
    println!("Copying old data...");
    copy_dir(pgdata, &srv.work.join("pgdata")).map_err(|e| format!("copy old data: {e}"))?;
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .and_then(|l| l.local_addr())
        .map_err(|e| e.to_string())?
        .port();
    println!("Starting the old database on a copy...");
    srv.running = true;
    let status = quiet(
        Command::new(&srv.pg_ctl)
            .arg("-D")
            .arg(srv.work.join("pgdata"))
            .arg("-o")
            .arg(format!("-p {port} -c listen_addresses=127.0.0.1"))
            .arg("-l")
            .arg(srv.work.join("postgres.log"))
            .args(["-w", "-t", "90", "start"]),
    )
    .status()
    .map_err(|e| format!("run pg_ctl: {e}"))?;
    if !status.success() {
        let log = std::fs::read_to_string(srv.work.join("postgres.log")).unwrap_or_default();
        let tail: Vec<&str> = log.lines().rev().take(5).collect();
        return Err(format!("old database didn't start ({status}):\n{}", tail.into_iter().rev().collect::<Vec<_>>().join("\n")));
    }

    let mut pg = postgres::Config::new()
        .host("127.0.0.1")
        .port(port)
        .user("baraban")
        .password("baraban")
        .dbname("baraban")
        .connect_timeout(std::time::Duration::from_secs(30))
        .connect(postgres::NoTls)
        .map_err(|e| format!("connect to old database: {e}"))?;
    let games = pg
        .query(
            "SELECT id::text, status, map_name, created_at::text, completed_at::text, winning_team FROM games",
            &[],
        )
        .map_err(|e| e.to_string())?;
    let players = pg
        .query("SELECT game_id::text, team_number, player_name, race, is_computer FROM game_players", &[])
        .map_err(|e| e.to_string())?;
    drop(pg);

    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let mut added = 0;
    for g in &games {
        let created: String = g.get(3);
        let completed: Option<String> = g.get(4);
        let created = to_utc(&created).ok_or_else(|| format!("bad date {created}"))?;
        added += tx
            .execute(
                "INSERT OR IGNORE INTO games (id, status, map_name, created_at, completed_at, winning_team) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                rusqlite::params![
                    g.get::<_, String>(0),
                    g.get::<_, String>(1),
                    g.get::<_, String>(2),
                    created,
                    completed.as_deref().and_then(to_utc),
                    g.get::<_, Option<i32>>(5),
                ],
            )
            .map_err(|e| e.to_string())?;
    }
    for p in &players {
        tx.execute(
            "INSERT OR IGNORE INTO game_players (game_id, team_number, player_name, race, is_computer) VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![
                p.get::<_, String>(0),
                p.get::<_, i32>(1),
                p.get::<_, String>(2),
                p.get::<_, String>(3),
                p.get::<_, bool>(4),
            ],
        )
        .map_err(|e| e.to_string())?;
    }
    tx.commit().map_err(|e| e.to_string())?;
    Ok(added)
}

/// Old timestamps have no zone; they hold this computer's local wall-clock time.
fn to_utc(s: &str) -> Option<String> {
    use chrono::TimeZone;
    let naive = chrono::NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S%.f").ok()?;
    let local = chrono::Local.from_local_datetime(&naive).earliest()?;
    Some(db::fmt_utc(local.with_timezone(&chrono::Utc)))
}
