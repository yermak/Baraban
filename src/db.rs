//! SQLite storage (replaces the old embedded Postgres).

use crate::logic::{COMPUTER, Game, Player};
use rusqlite::{Connection, OptionalExtension, params};
use std::path::Path;

pub const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS games (
    id TEXT PRIMARY KEY,
    status TEXT NOT NULL DEFAULT 'draft',
    winning_team INTEGER CHECK (winning_team IN (1, 2) OR winning_team IS NULL),
    map_name TEXT NOT NULL,
    created_at TEXT NOT NULL,
    completed_at TEXT
);
CREATE TABLE IF NOT EXISTS game_players (
    game_id TEXT NOT NULL REFERENCES games(id) ON DELETE CASCADE,
    team_number INTEGER NOT NULL CHECK (team_number IN (1, 2)),
    player_name TEXT NOT NULL,
    race TEXT NOT NULL,
    is_computer INTEGER NOT NULL DEFAULT 0,
    UNIQUE (game_id, team_number, player_name)
);
CREATE INDEX IF NOT EXISTS games_created_at_idx ON games (created_at DESC);
CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
";

/// UTC timestamps are stored as fixed-width text so they sort as strings.
pub fn now() -> String {
    fmt_utc(chrono::Utc::now())
}

pub fn fmt_utc(t: chrono::DateTime<chrono::Utc>) -> String {
    t.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()
}

pub fn open(path: &Path) -> rusqlite::Result<Connection> {
    let conn = Connection::open(path)?;
    conn.busy_timeout(std::time::Duration::from_secs(10))?;
    conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL;")?;
    conn.execute_batch(SCHEMA)?;
    Ok(conn)
}

pub fn get_setting(conn: &Connection, key: &str) -> Option<String> {
    conn.query_row("SELECT value FROM settings WHERE key = ?1", [key], |r| r.get(0))
        .optional()
        .ok()
        .flatten()
}

pub fn set_setting(conn: &Connection, key: &str, value: &str) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = ?2",
        params![key, value],
    )?;
    Ok(())
}

pub fn create_game(conn: &mut Connection, g: &Game) -> rusqlite::Result<()> {
    let tx = conn.transaction()?;
    tx.execute(
        "INSERT INTO games (id, status, map_name, created_at) VALUES (?1, 'draft', ?2, ?3)",
        params![g.id, g.map, g.created_at],
    )?;
    for (i, team) in g.teams.iter().enumerate() {
        for p in team {
            tx.execute(
                "INSERT INTO game_players (game_id, team_number, player_name, race, is_computer) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![g.id, i as i64 + 1, p.name, p.race, p.name == COMPUTER],
            )?;
        }
    }
    tx.commit()
}

/// Marks the game completed; `winner` None means skipped.
pub fn record_result(conn: &Connection, id: &str, winner: Option<u8>) -> rusqlite::Result<()> {
    conn.execute(
        "UPDATE games SET status = 'completed', winning_team = ?1, completed_at = ?2 WHERE id = ?3",
        params![winner, now(), id],
    )?;
    Ok(())
}

/// Map of the most recently completed game; drafts don't count.
pub fn last_played_map(conn: &Connection) -> rusqlite::Result<Option<String>> {
    conn.query_row(
        "SELECT map_name FROM games WHERE status = 'completed' AND completed_at IS NOT NULL ORDER BY completed_at DESC LIMIT 1",
        [],
        |r| r.get(0),
    )
    .optional()
}

/// Completed games (drafts left out), newest first, players sorted by name within each team.
pub fn list_games(conn: &Connection) -> rusqlite::Result<Vec<Game>> {
    let mut stmt = conn.prepare("SELECT id, map_name, created_at, winning_team FROM games WHERE status = 'completed' ORDER BY created_at DESC")?;
    let mut games: Vec<Game> = stmt
        .query_map([], |r| {
            Ok(Game {
                id: r.get(0)?,
                map: r.get(1)?,
                created_at: r.get(2)?,
                winning_team: r.get(3)?,
                teams: [Vec::new(), Vec::new()],
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    let index: std::collections::HashMap<String, usize> =
        games.iter().enumerate().map(|(i, g)| (g.id.clone(), i)).collect();
    let mut stmt = conn.prepare(
        "SELECT game_id, team_number, player_name, race FROM game_players ORDER BY game_id, team_number, player_name",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?))
    })?;
    for row in rows {
        let (gid, team, name, race) = row?;
        if let (Some(&i), 1..=2) = (index.get(&gid), team) {
            games[i].teams[team as usize - 1].push(Player { name, race });
        }
    }
    Ok(games)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(SCHEMA).unwrap();
        let p = |n: &str| Player { name: n.into(), race: "Zerg".into() };
        let g = Game {
            id: "g1".into(),
            map: "Lost Temple".into(),
            teams: [vec![p("b"), p("a")], vec![p(COMPUTER)]],
            created_at: now(),
            winning_team: None,
        };
        create_game(&mut conn, &g).unwrap();
        assert_eq!(last_played_map(&conn).unwrap(), None);
        assert!(list_games(&conn).unwrap().is_empty(), "drafts stay out of history");
        record_result(&conn, "g1", Some(2)).unwrap();
        assert_eq!(last_played_map(&conn).unwrap().as_deref(), Some("Lost Temple"));
        let list = list_games(&conn).unwrap();
        assert_eq!(list[0].winning_team, Some(2));
        assert_eq!(list[0].teams[0][0].name, "a");
        set_setting(&conn, "k", "v").unwrap();
        set_setting(&conn, "k", "w").unwrap();
        assert_eq!(get_setting(&conn, "k").as_deref(), Some("w"));
    }
}
