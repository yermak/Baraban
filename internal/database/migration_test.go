package database

import (
	"strings"
	"testing"
)

func TestMigrationStatementsAreCREATE(t *testing.T) {
	stmts := []string{
		CreateGamesTable(),
		CreateGamePlayersTable(),
		CreateGamesCreatedAtIndex(),
	}

	for i, stmt := range stmts {
		trimmed := strings.TrimSpace(stmt)
		if trimmed == "" {
			t.Errorf("statement %d is empty", i)
		}
		if !strings.HasPrefix(trimmed, "CREATE") {
			t.Errorf("statement %d does not begin with CREATE: %q", i, trimmed[:20])
		}
	}
}
