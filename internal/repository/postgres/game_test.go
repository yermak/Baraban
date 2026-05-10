package postgres

import (
	"context"
	"database/sql"
	"os"
	"path/filepath"
	"testing"
	"time"

	"baraban/internal/database"
	"baraban/internal/domain"

	_ "github.com/lib/pq"
	"github.com/google/uuid"
)

var testDB *sql.DB

func TestMain(m *testing.M) {
	tempDir, err := os.MkdirTemp("", "baraban-pg-test-*")
	if err != nil {
		panic(err)
	}
	defer os.RemoveAll(tempDir)

	srv := database.NewServer(database.Config{
		DataPath: filepath.Join(tempDir, "pgdata"),
	})

	ctx, cancel := context.WithTimeout(context.Background(), 90*time.Second)
	defer cancel()

	db, err := srv.Start(ctx)
	if err != nil {
		panic("failed to start embedded postgres: " + err.Error())
	}
	testDB = db

	if err := database.RunMigrations(db); err != nil {
		_ = srv.Stop()
		panic("failed to run migrations: " + err.Error())
	}

	code := m.Run()
	_ = srv.Stop()
	os.Exit(code)
}

func newSampleGame(t *testing.T) *domain.Game {
	t.Helper()
	return &domain.Game{
		ID:     uuid.New().String(),
		Status: domain.GameStatusDraft,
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
		CreatedAt: time.Now().UTC().Truncate(time.Microsecond),
	}
}

func TestCreateAndGetGame(t *testing.T) {
	repo := NewGameRepository(testDB)
	game := newSampleGame(t)

	if err := repo.CreateGame(game); err != nil {
		t.Fatalf("CreateGame error: %v", err)
	}

	got, err := repo.GetGame(game.ID)
	if err != nil {
		t.Fatalf("GetGame error: %v", err)
	}
	if got.ID != game.ID {
		t.Errorf("ID = %q, want %q", got.ID, game.ID)
	}
	if got.Map != game.Map {
		t.Errorf("Map = %q, want %q", got.Map, game.Map)
	}
	if got.Status != domain.GameStatusDraft {
		t.Errorf("Status = %v, want draft", got.Status)
	}
	if len(got.Teams) != 2 {
		t.Fatalf("Teams len = %d, want 2", len(got.Teams))
	}
	if len(got.Teams[0].Players) != 2 || len(got.Teams[1].Players) != 2 {
		t.Errorf("team sizes = %d/%d, want 2/2", len(got.Teams[0].Players), len(got.Teams[1].Players))
	}
}

func TestUpdateGameResultWithWinner(t *testing.T) {
	repo := NewGameRepository(testDB)
	game := newSampleGame(t)
	if err := repo.CreateGame(game); err != nil {
		t.Fatalf("CreateGame error: %v", err)
	}

	winner := 1
	if err := repo.UpdateGameResult(game.ID, &winner); err != nil {
		t.Fatalf("UpdateGameResult error: %v", err)
	}

	got, _ := repo.GetGame(game.ID)
	if got.Status != domain.GameStatusCompleted {
		t.Errorf("Status = %v, want completed", got.Status)
	}
	if got.CompletedAt == nil {
		t.Error("CompletedAt is nil, want a timestamp")
	}
}

func TestUpdateGameResultSkipped(t *testing.T) {
	repo := NewGameRepository(testDB)
	game := newSampleGame(t)
	if err := repo.CreateGame(game); err != nil {
		t.Fatalf("CreateGame error: %v", err)
	}

	if err := repo.UpdateGameResult(game.ID, nil); err != nil {
		t.Fatalf("UpdateGameResult(nil) error: %v", err)
	}

	got, _ := repo.GetGame(game.ID)
	if got.Status != domain.GameStatusCompleted {
		t.Errorf("Status = %v, want completed", got.Status)
	}
	var winningTeam sql.NullInt32
	if err := testDB.QueryRow(`SELECT winning_team FROM games WHERE id = $1`, game.ID).Scan(&winningTeam); err != nil {
		t.Fatalf("query winning_team: %v", err)
	}
	if winningTeam.Valid {
		t.Errorf("winning_team = %d, want NULL", winningTeam.Int32)
	}
}

func TestListGamesOrdersByCreatedAtDesc(t *testing.T) {
	repo := NewGameRepository(testDB)

	older := newSampleGame(t)
	older.CreatedAt = time.Now().UTC().Add(-1 * time.Hour).Truncate(time.Microsecond)
	if err := repo.CreateGame(older); err != nil {
		t.Fatalf("CreateGame older: %v", err)
	}

	newer := newSampleGame(t)
	newer.CreatedAt = time.Now().UTC().Truncate(time.Microsecond)
	if err := repo.CreateGame(newer); err != nil {
		t.Fatalf("CreateGame newer: %v", err)
	}

	games, err := repo.ListGames()
	if err != nil {
		t.Fatalf("ListGames error: %v", err)
	}
	if len(games) < 2 {
		t.Fatalf("ListGames len = %d, want at least 2", len(games))
	}
	posNewer, posOlder := -1, -1
	for i, g := range games {
		if g.ID == newer.ID {
			posNewer = i
		}
		if g.ID == older.ID {
			posOlder = i
		}
	}
	if posNewer == -1 || posOlder == -1 {
		t.Fatalf("created games missing from list (newer=%d, older=%d)", posNewer, posOlder)
	}
	if posNewer >= posOlder {
		t.Errorf("newer at index %d should precede older at index %d", posNewer, posOlder)
	}
}

func TestListGamesPopulatesWinningTeamPlayers(t *testing.T) {
	repo := NewGameRepository(testDB)

	g := newSampleGame(t)
	if err := repo.CreateGame(g); err != nil {
		t.Fatalf("CreateGame: %v", err)
	}
	winner := 2
	if err := repo.UpdateGameResult(g.ID, &winner); err != nil {
		t.Fatalf("UpdateGameResult: %v", err)
	}

	games, err := repo.ListGames()
	if err != nil {
		t.Fatalf("ListGames: %v", err)
	}
	var found *domain.Game
	for _, list := range games {
		if list.ID == g.ID {
			found = list
			break
		}
	}
	if found == nil {
		t.Fatal("game missing from ListGames")
	}
	if found.WinningTeam == nil {
		t.Fatal("WinningTeam is nil, want non-nil for completed game")
	}
	if found.WinningTeam.Number != 2 {
		t.Errorf("WinningTeam.Number = %d, want 2", found.WinningTeam.Number)
	}
	if len(found.WinningTeam.Players) != 2 {
		t.Errorf("WinningTeam.Players len = %d, want 2 (Charlie, Dave)", len(found.WinningTeam.Players))
	}
}
