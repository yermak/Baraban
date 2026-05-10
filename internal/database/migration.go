package database

import "database/sql"

// CreateGamesTable returns SQL to create the games table
func CreateGamesTable() string {
	return `CREATE TABLE IF NOT EXISTS games (
	id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
	status VARCHAR(20) NOT NULL DEFAULT 'draft',
	winning_team INT CHECK (winning_team IN (1, 2) OR winning_team IS NULL),
	map_name VARCHAR(255) NOT NULL,
	created_at TIMESTAMP NOT NULL DEFAULT NOW(),
	completed_at TIMESTAMP
);`
}

// CreateGamePlayersTable returns SQL to create the game_players table
func CreateGamePlayersTable() string {
	return `CREATE TABLE IF NOT EXISTS game_players (
	id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
	game_id UUID NOT NULL REFERENCES games(id) ON DELETE CASCADE,
	team_number INT NOT NULL CHECK (team_number IN (1, 2)),
	player_name VARCHAR(255) NOT NULL,
	race VARCHAR(20) NOT NULL,
	is_computer BOOLEAN NOT NULL DEFAULT FALSE,
	UNIQUE (game_id, team_number, player_name)
);`
}

// CreateGamesCreatedAtIndex returns SQL to create the descending created_at index for history queries
func CreateGamesCreatedAtIndex() string {
	return `CREATE INDEX IF NOT EXISTS games_created_at_idx ON games (created_at DESC);`
}

// RunMigrations executes all schema migrations in order
func RunMigrations(db *sql.DB) error {
	migrations := []string{
		CreateGamesTable(),
		CreateGamePlayersTable(),
		CreateGamesCreatedAtIndex(),
	}

	for _, migration := range migrations {
		if _, err := db.Exec(migration); err != nil {
			return err
		}
	}
	return nil
}
