package database

import (
	"testing"
)

func TestMigrationCreatesSchema(t *testing.T) {
	sqlStatements := []string{
		CreateGamesTable(),
		CreateGamePlayersTable(),
	}

	for _, stmt := range sqlStatements {
		if stmt == "" {
			t.Error("Migration SQL is empty")
		}
		if stmt[:6] != "CREATE" {
			t.Errorf("Expected CREATE statement, got: %s", stmt[:6])
		}
	}
}
