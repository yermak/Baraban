package postgres

import (
	"baraban/internal/domain"
	"database/sql"
	"testing"
	"time"

	_ "github.com/lib/pq"
)

func getTestDB(t *testing.T) *sql.DB {
	t.Skip("Integration test - requires PostgreSQL")
	return nil
}

func TestCreateGame(t *testing.T) {
	db := getTestDB(t)
	repo := NewGameRepository(db)

	game := &domain.Game{
		ID:     "test-id-1",
		Status: domain.GameStatusPending,
		Teams: []domain.Team{
			{
				Number: 1,
				Players: []domain.Player{
					{Name: "Alice", Race: domain.RaceTerran, Team: 1},
					{Name: "Bob", Race: domain.RaceProtoss, Team: 1},
				},
			},
			{
				Number: 2,
				Players: []domain.Player{
					{Name: "Charlie", Race: domain.RaceZerg, Team: 2},
					{Name: "Dave", Race: domain.RaceRandom, Team: 2},
				},
			},
		},
		Map:       "Destination",
		CreatedAt: time.Now(),
	}

	err := repo.CreateGame(game)
	if err != nil {
		t.Errorf("CreateGame() error = %v", err)
	}
}

func TestGetGame(t *testing.T) {
	db := getTestDB(t)
	repo := NewGameRepository(db)

	gameID := "test-id-1"

	retrieved, err := repo.GetGame(gameID)
	if err != nil {
		t.Errorf("GetGame() error = %v", err)
	}
	if retrieved == nil {
		t.Error("GetGame() returned nil game")
	}
	if retrieved.ID != gameID {
		t.Errorf("Retrieved game ID = %v, want %v", retrieved.ID, gameID)
	}
}

func TestUpdateGameResult(t *testing.T) {
	db := getTestDB(t)
	repo := NewGameRepository(db)

	gameID := "test-id-1"
	winningTeam := 1

	err := repo.UpdateGameResult(gameID, winningTeam)
	if err != nil {
		t.Errorf("UpdateGameResult() error = %v", err)
	}
}
