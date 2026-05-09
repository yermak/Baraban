# Embedded PostgreSQL Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace browser-localStorage game-history persistence with PostgreSQL embedded inside the Go server binary, bundled with the Electron installer. Data lives next to the binary in dev/portable mode and in `%APPDATA%\Baraban\pgdata` when installed.

**Architecture:** The Go `server.exe` owns the Postgres lifecycle via the `fergusstrange/embedded-postgres` library, pointed at pre-extracted binaries shipped under `pgbin/`. Electron only spawns/kills `server.exe` and passes `-pgdata` for the installed-mode override. localStorage is removed entirely; the React app fetches history via `GET /api/games`.

**Tech Stack:** Go 1.26, `github.com/fergusstrange/embedded-postgres` v1.27.0, PostgreSQL 16.6 (zonky binaries), React 19 + TypeScript 6, Electron 42, electron-builder 26.

**Spec:** `docs/superpowers/specs/2026-05-09-embedded-postgres-design.md`

---

## File Structure

### Backend (Go)

| File                                              | Action  | Responsibility |
|---------------------------------------------------|---------|----------------|
| `go.mod`, `go.sum`                                | modify  | Add `embedded-postgres` dep |
| `internal/database/embedded.go`                   | create  | Postgres lifecycle wrapper (`Server.Start`/`Stop`) |
| `internal/database/embedded_test.go`              | create  | Smoke test: start, run query, stop |
| `internal/database/migration.go`                  | modify  | Add `games_created_at_idx` |
| `internal/database/migration_test.go`             | modify  | Cover new index migration |
| `internal/domain/models.go`                       | modify  | `ResultRequest.WinningTeam *int`; new `HistoryResponse` types |
| `internal/repository/game.go`                     | modify  | `UpdateGameResult(*int)`; add `ListGames` |
| `internal/repository/postgres/game.go`            | modify  | Match new interface; implement `ListGames` |
| `internal/repository/postgres/game_test.go`       | modify  | Real integration tests via embedded-postgres |
| `internal/usecase/game.go`                        | modify  | `RecordGameResult(*int)` accepts skip |
| `internal/usecase/game_test.go`                   | modify  | Update mock and tests for `*int` |
| `internal/handler/game.go`                        | modify  | `MakeSpinHandler(repo)`, `MakeHistoryHandler(repo)`; result handler accepts `*int` |
| `internal/handler/game_test.go`                   | modify  | Update tests; add history + skip cases |
| `cmd/main.go`                                     | modify  | Boot embedded postgres, flags, signal handler, repo wiring |

### Frontend (TypeScript / React)

| File                       | Action | Responsibility |
|----------------------------|--------|----------------|
| `src/types/game.ts`        | modify | `winningTeam: 1 \| 2 \| null` in ResultRequest |
| `src/api/client.ts`        | modify | Drop localStorage; add `fetchHistory`; allow null winner |
| `src/App.tsx`              | modify | `useEffect`-based history loading |

### Electron / Build

| File                  | Action | Responsibility |
|-----------------------|--------|----------------|
| `electron/main.cjs`   | modify | Pass `-pgdata` when packaged; SIGTERM-then-SIGKILL shutdown |
| `build.ps1`           | modify | New `Ensure-PostgresBinaries` step |
| `package.json`        | modify | `extraResources` adds `pgbin/`; bump to 1.3.0 |

---

## Tasks

### Task 1: Add embedded-postgres dependency

**Files:**
- Modify: `go.mod`
- Modify: `go.sum`

- [ ] **Step 1: Add the dependency**

Run from repo root:

```powershell
go get github.com/fergusstrange/embedded-postgres@v1.27.0
go mod tidy
```

- [ ] **Step 2: Verify it built**

Run:

```powershell
go build ./...
```

Expected: no errors. `go.mod` should now contain `github.com/fergusstrange/embedded-postgres v1.27.0` in the `require` block, and `go.sum` should be populated.

- [ ] **Step 3: Commit**

```powershell
git add go.mod go.sum
git commit -m "chore: add fergusstrange/embedded-postgres v1.27.0 dependency"
```

---

### Task 2: Implement embedded Postgres wrapper

**Files:**
- Create: `internal/database/embedded.go`
- Create: `internal/database/embedded_test.go`

- [ ] **Step 1: Write the smoke test**

Create `internal/database/embedded_test.go`:

```go
package database

import (
	"context"
	"path/filepath"
	"testing"
	"time"
)

func TestEmbeddedServerStartStop(t *testing.T) {
	if testing.Short() {
		t.Skip("skipping embedded-postgres test in -short mode")
	}

	tempDir := t.TempDir()
	dataPath := filepath.Join(tempDir, "pgdata")

	srv := NewServer(Config{
		BinariesPath: "", // empty -> library uses its own cache (downloads on first run)
		DataPath:     dataPath,
	})

	ctx, cancel := context.WithTimeout(context.Background(), 60*time.Second)
	defer cancel()

	db, err := srv.Start(ctx)
	if err != nil {
		t.Fatalf("Start() error = %v", err)
	}

	if err := db.Ping(); err != nil {
		t.Fatalf("Ping() error = %v", err)
	}

	if err := srv.Stop(); err != nil {
		t.Fatalf("Stop() error = %v", err)
	}
}
```

- [ ] **Step 2: Run test to confirm it fails**

Run:

```powershell
go test ./internal/database -run TestEmbeddedServerStartStop -v
```

Expected: FAIL with `undefined: NewServer` and `undefined: Config`.

- [ ] **Step 3: Implement the wrapper**

Create `internal/database/embedded.go`:

```go
package database

import (
	"context"
	"database/sql"
	"fmt"
	"net"
	"os"
	"time"

	embeddedpostgres "github.com/fergusstrange/embedded-postgres"
	_ "github.com/lib/pq"
)

const (
	dbUser     = "baraban"
	dbPassword = "baraban"
	dbName     = "baraban"
	pgVersion  = embeddedpostgres.V16
)

// Config configures the embedded Postgres server.
type Config struct {
	// BinariesPath points to a pre-extracted Postgres install tree.
	// When empty, embedded-postgres uses its own cache directory (~/AppData/...)
	// and downloads binaries on first run.
	BinariesPath string

	// DataPath is the cluster data directory. initdb runs here on first start.
	DataPath string
}

// Server owns an embedded Postgres process and its sql.DB handle.
type Server struct {
	cfg     Config
	pg      *embeddedpostgres.EmbeddedPostgres
	db      *sql.DB
	port    uint32
	started bool
}

// NewServer constructs a Server. Call Start to actually launch Postgres.
func NewServer(cfg Config) *Server {
	return &Server{cfg: cfg}
}

// Start initializes the data dir if needed, launches Postgres, and returns
// an open *sql.DB connected to the database.
func (s *Server) Start(ctx context.Context) (*sql.DB, error) {
	if s.started {
		return s.db, nil
	}

	port, err := pickFreePort()
	if err != nil {
		return nil, fmt.Errorf("pick port: %w", err)
	}
	s.port = port

	if err := os.MkdirAll(s.cfg.DataPath, 0o755); err != nil {
		return nil, fmt.Errorf("create data dir: %w", err)
	}

	pgCfg := embeddedpostgres.DefaultConfig().
		Username(dbUser).
		Password(dbPassword).
		Database(dbName).
		Version(pgVersion).
		Port(port).
		DataPath(s.cfg.DataPath).
		RuntimePath(s.cfg.DataPath).
		StartTimeout(45 * time.Second)

	if s.cfg.BinariesPath != "" {
		pgCfg = pgCfg.BinariesPath(s.cfg.BinariesPath)
	}

	s.pg = embeddedpostgres.NewDatabase(pgCfg)
	if err := s.pg.Start(); err != nil {
		return nil, fmt.Errorf("start postgres: %w", err)
	}

	dsn := fmt.Sprintf(
		"host=127.0.0.1 port=%d user=%s password=%s dbname=%s sslmode=disable",
		port, dbUser, dbPassword, dbName,
	)
	db, err := sql.Open("postgres", dsn)
	if err != nil {
		_ = s.pg.Stop()
		return nil, fmt.Errorf("open db: %w", err)
	}

	pingCtx, cancel := context.WithTimeout(ctx, 30*time.Second)
	defer cancel()
	if err := db.PingContext(pingCtx); err != nil {
		_ = db.Close()
		_ = s.pg.Stop()
		return nil, fmt.Errorf("ping db: %w", err)
	}

	s.db = db
	s.started = true
	return db, nil
}

// Stop closes the DB handle and stops Postgres. Safe to call multiple times.
func (s *Server) Stop() error {
	if !s.started {
		return nil
	}
	s.started = false

	if s.db != nil {
		_ = s.db.Close()
		s.db = nil
	}
	if s.pg != nil {
		if err := s.pg.Stop(); err != nil {
			return fmt.Errorf("stop postgres: %w", err)
		}
	}
	return nil
}

func pickFreePort() (uint32, error) {
	l, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		return 0, err
	}
	defer l.Close()
	return uint32(l.Addr().(*net.TCPAddr).Port), nil
}
```

- [ ] **Step 4: Run test to confirm it passes**

Run:

```powershell
go test ./internal/database -run TestEmbeddedServerStartStop -v -timeout 120s
```

Expected: PASS. First run will download postgres binaries (~80 MB) into `%LOCALAPPDATA%\embedded-postgres-go\v16.6.0` — this can take 30-60 s. Subsequent runs reuse the cache and complete in ~3 s.

- [ ] **Step 5: Commit**

```powershell
git add internal/database/embedded.go internal/database/embedded_test.go
git commit -m "feat: add embedded postgres lifecycle wrapper"
```

---

### Task 3: Add created_at index migration

**Files:**
- Modify: `internal/database/migration.go`
- Modify: `internal/database/migration_test.go`

- [ ] **Step 1: Update the test**

Replace the body of `internal/database/migration_test.go` with:

```go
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
```

- [ ] **Step 2: Run test to confirm it fails**

Run:

```powershell
go test ./internal/database -run TestMigrationStatementsAreCREATE -v
```

Expected: FAIL with `undefined: CreateGamesCreatedAtIndex`.

- [ ] **Step 3: Add the migration function**

Edit `internal/database/migration.go`. Replace the existing `RunMigrations` function and add `CreateGamesCreatedAtIndex` so the file reads:

```go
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
```

- [ ] **Step 4: Run test to confirm it passes**

Run:

```powershell
go test ./internal/database -run TestMigrationStatementsAreCREATE -v
```

Expected: PASS.

- [ ] **Step 5: Commit**

```powershell
git add internal/database/migration.go internal/database/migration_test.go
git commit -m "feat: add games_created_at_idx for history ordering"
```

---

### Task 4: Plumb `*int` skip support across types

**Files:**
- Modify: `internal/domain/models.go`
- Modify: `internal/repository/game.go`
- Modify: `internal/repository/postgres/game.go`
- Modify: `internal/usecase/game.go`
- Modify: `internal/usecase/game_test.go`
- Modify: `internal/handler/game.go`
- Modify: `internal/handler/game_test.go`

This task changes the `winningTeam` type from `int` to `*int` in lockstep across domain, repo interface, postgres impl, usecase, and handler. A skipped game is a completed game with `winning_team = NULL`.

- [ ] **Step 1: Update domain model**

In `internal/domain/models.go` change:

```go
// ResultRequest represents a request to record game result
type ResultRequest struct {
	GameID      string `json:"gameId"`
	WinningTeam int    `json:"winningTeam"`
}
```

to:

```go
// ResultRequest represents a request to record game result.
// WinningTeam is nil when the game is recorded as skipped.
type ResultRequest struct {
	GameID      string `json:"gameId"`
	WinningTeam *int   `json:"winningTeam"`
}
```

- [ ] **Step 2: Update repository interface**

In `internal/repository/game.go` change `UpdateGameResult(gameID string, winningTeam int) error` to:

```go
package repository

import "baraban/internal/domain"

type GameRepository interface {
	CreateGame(game *domain.Game) error
	GetGame(gameID string) (*domain.Game, error)
	UpdateGameResult(gameID string, winningTeam *int) error
}
```

- [ ] **Step 3: Update postgres implementation**

In `internal/repository/postgres/game.go`, replace the `UpdateGameResult` method with:

```go
func (r *GameRepository) UpdateGameResult(gameID string, winningTeam *int) error {
	var team sql.NullInt32
	if winningTeam != nil {
		team = sql.NullInt32{Int32: int32(*winningTeam), Valid: true}
	}
	_, err := r.db.Exec(
		`UPDATE games SET status = $1, winning_team = $2, completed_at = $3 WHERE id = $4`,
		domain.GameStatusCompleted.String(), team, time.Now(), gameID,
	)
	return err
}
```

- [ ] **Step 4: Update usecase**

In `internal/usecase/game.go`, replace the `RecordGameResult` function with:

```go
// RecordGameResult records the outcome of a game. winningTeam may be 1, 2,
// or nil (skipped). The game is marked completed in all valid cases.
func RecordGameResult(repo repository.GameRepository, gameID string, winningTeam *int) error {
	if winningTeam != nil && *winningTeam != 1 && *winningTeam != 2 {
		return domain.ErrInvalidWinningTeam
	}
	return repo.UpdateGameResult(gameID, winningTeam)
}
```

- [ ] **Step 5: Update mock repo and usecase tests**

In `internal/usecase/game_test.go` change the mock's `UpdateGameResult`:

```go
func (m *mockGameRepository) UpdateGameResult(gameID string, winningTeam *int) error {
	if game, ok := m.games[gameID]; ok {
		game.Status = domain.GameStatusCompleted
		if winningTeam != nil {
			for _, team := range game.Teams {
				if team.Number == *winningTeam {
					t := team
					game.WinningTeam = &t
					break
				}
			}
		} else {
			game.WinningTeam = nil
		}
		return nil
	}
	return domain.ErrGameNotFound
}
```

Replace the existing `TestRecordGameResult` and `TestRecordGameResultInvalidTeam` with:

```go
func intPtr(v int) *int { return &v }

func TestRecordGameResultTeam1(t *testing.T) {
	repo := newMockGameRepository()
	game := GenerateGame([]string{"Alice", "Bob"}, []string{"Map1"}, nil)
	repo.CreateGame(game)

	if err := RecordGameResult(repo, game.ID, intPtr(1)); err != nil {
		t.Fatalf("RecordGameResult() error = %v", err)
	}

	updated, _ := repo.GetGame(game.ID)
	if updated.Status != domain.GameStatusCompleted {
		t.Errorf("Game status = %v, want %v", updated.Status, domain.GameStatusCompleted)
	}
	if updated.WinningTeam == nil || updated.WinningTeam.Number != 1 {
		t.Errorf("Winning team = %v, want team 1", updated.WinningTeam)
	}
}

func TestRecordGameResultSkipped(t *testing.T) {
	repo := newMockGameRepository()
	game := GenerateGame([]string{"Alice", "Bob"}, []string{"Map1"}, nil)
	repo.CreateGame(game)

	if err := RecordGameResult(repo, game.ID, nil); err != nil {
		t.Fatalf("RecordGameResult(nil) error = %v", err)
	}

	updated, _ := repo.GetGame(game.ID)
	if updated.Status != domain.GameStatusCompleted {
		t.Errorf("Game status = %v, want completed", updated.Status)
	}
	if updated.WinningTeam != nil {
		t.Errorf("Winning team = %v, want nil for skipped game", updated.WinningTeam)
	}
}

func TestRecordGameResultInvalidTeam(t *testing.T) {
	repo := newMockGameRepository()
	game := GenerateGame([]string{"Alice", "Bob"}, []string{"Map1"}, nil)
	repo.CreateGame(game)

	if err := RecordGameResult(repo, game.ID, intPtr(3)); err == nil {
		t.Error("RecordGameResult() with invalid team should return error")
	}
}
```

- [ ] **Step 6: Update result handler**

In `internal/handler/game.go`, replace the `MakeResultHandler` function with:

```go
// MakeResultHandler creates a result handler with repository dependency.
// req.WinningTeam may be 1, 2, or null (skipped).
func MakeResultHandler(repo repository.GameRepository) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		var req domain.ResultRequest

		if err := json.NewDecoder(r.Body).Decode(&req); err != nil {
			http.Error(w, "Invalid request body", http.StatusBadRequest)
			return
		}

		if req.GameID == "" {
			http.Error(w, "gameId is required", http.StatusBadRequest)
			return
		}
		if req.WinningTeam != nil && *req.WinningTeam != 1 && *req.WinningTeam != 2 {
			http.Error(w, "winningTeam must be 1, 2, or null", http.StatusBadRequest)
			return
		}

		if repo != nil {
			if err := usecase.RecordGameResult(repo, req.GameID, req.WinningTeam); err != nil {
				http.Error(w, err.Error(), http.StatusInternalServerError)
				return
			}
		}

		response := domain.ResultResponse{Success: true, Message: "Game recorded"}
		w.Header().Set("Content-Type", "application/json")
		json.NewEncoder(w).Encode(response)
	}
}
```

- [ ] **Step 7: Update postgres repo skip test**

In `internal/repository/postgres/game_test.go` change `TestUpdateGameResult` to use a pointer:

```go
func TestUpdateGameResult(t *testing.T) {
	db := getTestDB(t)
	repo := NewGameRepository(db)

	gameID := "test-id-1"
	winningTeam := 1

	if err := repo.UpdateGameResult(gameID, &winningTeam); err != nil {
		t.Errorf("UpdateGameResult() error = %v", err)
	}
}
```

- [ ] **Step 8: Run all tests**

Run:

```powershell
go test ./...
```

Expected: PASS for `domain`, `usecase`, `handler`, `database`. The `repository/postgres` integration tests still skip themselves via `getTestDB` (we wire them up in Task 6).

- [ ] **Step 9: Commit**

```powershell
git add internal/domain/models.go internal/repository/game.go internal/repository/postgres/game.go internal/repository/postgres/game_test.go internal/usecase/game.go internal/usecase/game_test.go internal/handler/game.go
git commit -m "feat: support skipped games via *int winning team"
```

---

### Task 5: Add ListGames to repository

**Files:**
- Modify: `internal/repository/game.go`
- Modify: `internal/repository/postgres/game.go`
- Modify: `internal/usecase/game_test.go` (mock repo)

- [ ] **Step 1: Extend repository interface**

In `internal/repository/game.go` change to:

```go
package repository

import "baraban/internal/domain"

type GameRepository interface {
	CreateGame(game *domain.Game) error
	GetGame(gameID string) (*domain.Game, error)
	UpdateGameResult(gameID string, winningTeam *int) error
	ListGames() ([]*domain.Game, error)
}
```

- [ ] **Step 2: Add ListGames to mock repo**

In `internal/usecase/game_test.go`, append to the mock methods:

```go
func (m *mockGameRepository) ListGames() ([]*domain.Game, error) {
	games := make([]*domain.Game, 0, len(m.games))
	for _, g := range m.games {
		games = append(games, g)
	}
	return games, nil
}
```

- [ ] **Step 3: Implement ListGames in postgres repo**

In `internal/repository/postgres/game.go`, append:

```go
// ListGames returns all games ordered by created_at descending, with players
// eagerly loaded. Used by the history endpoint.
func (r *GameRepository) ListGames() ([]*domain.Game, error) {
	gameRows, err := r.db.Query(`
		SELECT id, status, map_name, created_at, completed_at, winning_team
		FROM games
		ORDER BY created_at DESC
	`)
	if err != nil {
		return nil, err
	}
	defer gameRows.Close()

	games := make([]*domain.Game, 0)
	gameByID := make(map[string]*domain.Game)

	for gameRows.Next() {
		game := &domain.Game{Teams: []domain.Team{
			{Number: 1, Players: []domain.Player{}},
			{Number: 2, Players: []domain.Player{}},
		}}
		var status string
		var winningTeam sql.NullInt32

		if err := gameRows.Scan(
			&game.ID, &status, &game.Map, &game.CreatedAt, &game.CompletedAt, &winningTeam,
		); err != nil {
			return nil, err
		}
		game.Status = parseGameStatus(status)
		if winningTeam.Valid {
			n := int(winningTeam.Int32)
			for i := range game.Teams {
				if game.Teams[i].Number == n {
					t := game.Teams[i]
					game.WinningTeam = &t
					break
				}
			}
		}
		games = append(games, game)
		gameByID[game.ID] = game
	}
	if err := gameRows.Err(); err != nil {
		return nil, err
	}

	if len(games) == 0 {
		return games, nil
	}

	playerRows, err := r.db.Query(`
		SELECT game_id, team_number, player_name, race, is_computer
		FROM game_players
		ORDER BY game_id, team_number, player_name
	`)
	if err != nil {
		return nil, err
	}
	defer playerRows.Close()

	for playerRows.Next() {
		var gameID, name, raceStr string
		var teamNum int
		var isComputer bool
		if err := playerRows.Scan(&gameID, &teamNum, &name, &raceStr, &isComputer); err != nil {
			return nil, err
		}
		game, ok := gameByID[gameID]
		if !ok {
			continue
		}
		idx := teamNum - 1
		if idx < 0 || idx >= len(game.Teams) {
			continue
		}
		game.Teams[idx].Players = append(game.Teams[idx].Players, domain.Player{
			Name:       name,
			Race:       parseRace(raceStr),
			Team:       teamNum,
			IsComputer: isComputer,
		})
	}
	if err := playerRows.Err(); err != nil {
		return nil, err
	}

	return games, nil
}
```

- [ ] **Step 4: Verify build**

Run:

```powershell
go build ./...
```

Expected: no errors.

- [ ] **Step 5: Run unit tests**

Run:

```powershell
go test ./...
```

Expected: PASS (postgres integration tests still skip; we cover those in Task 6).

- [ ] **Step 6: Commit**

```powershell
git add internal/repository/game.go internal/repository/postgres/game.go internal/usecase/game_test.go
git commit -m "feat: add GameRepository.ListGames for history endpoint"
```

---

### Task 6: Wire postgres integration tests via embedded-postgres

**Files:**
- Modify: `internal/repository/postgres/game_test.go`

- [ ] **Step 1: Replace the test file**

Overwrite `internal/repository/postgres/game_test.go` with:

```go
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
	// Find positions of our two games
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
```

- [ ] **Step 2: Run integration tests**

Run:

```powershell
go test ./internal/repository/postgres/... -v -timeout 180s
```

Expected: PASS. First execution may take 60+ s if embedded-postgres needs to download binaries; subsequent runs are ~5 s.

- [ ] **Step 3: Run full test suite**

Run:

```powershell
go test ./...
```

Expected: PASS across all packages.

- [ ] **Step 4: Commit**

```powershell
git add internal/repository/postgres/game_test.go
git commit -m "test: real postgres integration tests via embedded-postgres"
```

---

### Task 7: Refactor SpinHandler to MakeSpinHandler(repo)

**Files:**
- Modify: `internal/handler/game.go`
- Modify: `internal/handler/game_test.go`

- [ ] **Step 1: Update spin handler tests**

Replace the body of `internal/handler/game_test.go` with:

```go
package handler

import (
	"baraban/internal/domain"
	"baraban/internal/repository"
	"bytes"
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"testing"
)

// memRepo is an in-memory repository for handler tests.
type memRepo struct {
	created map[string]*domain.Game
	updated map[string]*int
}

func newMemRepo() *memRepo {
	return &memRepo{
		created: make(map[string]*domain.Game),
		updated: make(map[string]*int),
	}
}

func (m *memRepo) CreateGame(game *domain.Game) error {
	m.created[game.ID] = game
	return nil
}

func (m *memRepo) GetGame(id string) (*domain.Game, error) {
	g, ok := m.created[id]
	if !ok {
		return nil, domain.ErrGameNotFound
	}
	return g, nil
}

func (m *memRepo) UpdateGameResult(id string, winningTeam *int) error {
	if _, ok := m.created[id]; !ok {
		return domain.ErrGameNotFound
	}
	m.updated[id] = winningTeam
	return nil
}

func (m *memRepo) ListGames() ([]*domain.Game, error) {
	out := make([]*domain.Game, 0, len(m.created))
	for _, g := range m.created {
		out = append(out, g)
	}
	return out, nil
}

var _ repository.GameRepository = (*memRepo)(nil)

func TestMakeSpinHandlerPersists(t *testing.T) {
	repo := newMemRepo()
	h := MakeSpinHandler(repo)

	req := httptest.NewRequest("POST", "/api/games/spin", bytes.NewBufferString(`{
		"players": ["Alice","Bob","Charlie","Dave"],
		"maps": ["Lost Temple","Destination"]
	}`))
	req.Header.Set("Content-Type", "application/json")
	w := httptest.NewRecorder()

	h.ServeHTTP(w, req)

	if w.Code != http.StatusOK {
		t.Fatalf("status = %d, want 200", w.Code)
	}
	var resp domain.SpinResponse
	if err := json.NewDecoder(w.Body).Decode(&resp); err != nil {
		t.Fatalf("decode: %v", err)
	}
	if resp.GameID == "" {
		t.Error("response missing gameId")
	}
	if _, ok := repo.created[resp.GameID]; !ok {
		t.Errorf("repo missing created game %q", resp.GameID)
	}
}

func TestMakeSpinHandlerNoRepoStillWorks(t *testing.T) {
	h := MakeSpinHandler(nil)
	req := httptest.NewRequest("POST", "/api/games/spin", bytes.NewBufferString(`{
		"players": ["Alice","Bob"],
		"maps": ["Map1"]
	}`))
	req.Header.Set("Content-Type", "application/json")
	w := httptest.NewRecorder()

	h.ServeHTTP(w, req)

	if w.Code != http.StatusOK {
		t.Fatalf("status = %d, want 200", w.Code)
	}
}

func TestMakeSpinHandlerBadJSON(t *testing.T) {
	h := MakeSpinHandler(nil)
	req := httptest.NewRequest("POST", "/api/games/spin", bytes.NewBufferString(`bad`))
	w := httptest.NewRecorder()

	h.ServeHTTP(w, req)

	if w.Code != http.StatusBadRequest {
		t.Errorf("status = %d, want 400", w.Code)
	}
}

func TestMakeSpinHandlerNoPlayers(t *testing.T) {
	h := MakeSpinHandler(nil)
	req := httptest.NewRequest("POST", "/api/games/spin", bytes.NewBufferString(`{
		"players": [],
		"maps": ["Lost Temple"]
	}`))
	req.Header.Set("Content-Type", "application/json")
	w := httptest.NewRecorder()

	h.ServeHTTP(w, req)

	if w.Code != http.StatusBadRequest {
		t.Errorf("status = %d, want 400", w.Code)
	}
}

func TestMakeSpinHandlerNoMaps(t *testing.T) {
	h := MakeSpinHandler(nil)
	req := httptest.NewRequest("POST", "/api/games/spin", bytes.NewBufferString(`{
		"players": ["Alice","Bob"],
		"maps": []
	}`))
	req.Header.Set("Content-Type", "application/json")
	w := httptest.NewRecorder()

	h.ServeHTTP(w, req)

	if w.Code != http.StatusBadRequest {
		t.Errorf("status = %d, want 400", w.Code)
	}
}

func TestMakeResultHandlerSkipped(t *testing.T) {
	repo := newMemRepo()
	repo.created["game-1"] = &domain.Game{ID: "game-1"}
	h := MakeResultHandler(repo)

	req := httptest.NewRequest("POST", "/api/games/result", bytes.NewBufferString(`{
		"gameId": "game-1",
		"winningTeam": null
	}`))
	req.Header.Set("Content-Type", "application/json")
	w := httptest.NewRecorder()

	h.ServeHTTP(w, req)

	if w.Code != http.StatusOK {
		t.Fatalf("status = %d, want 200", w.Code)
	}
	got, ok := repo.updated["game-1"]
	if !ok {
		t.Fatal("repo did not record an update")
	}
	if got != nil {
		t.Errorf("winning team = %v, want nil for skipped game", *got)
	}
}

func TestMakeResultHandlerInvalidTeam(t *testing.T) {
	h := MakeResultHandler(newMemRepo())
	req := httptest.NewRequest("POST", "/api/games/result", bytes.NewBufferString(`{
		"gameId": "game-1",
		"winningTeam": 7
	}`))
	req.Header.Set("Content-Type", "application/json")
	w := httptest.NewRecorder()

	h.ServeHTTP(w, req)

	if w.Code != http.StatusBadRequest {
		t.Errorf("status = %d, want 400", w.Code)
	}
}
```

- [ ] **Step 2: Run tests to confirm they fail**

Run:

```powershell
go test ./internal/handler -v
```

Expected: FAIL with `undefined: MakeSpinHandler`.

- [ ] **Step 3: Convert SpinHandler to a constructor**

In `internal/handler/game.go`, replace the existing `SpinHandler` function with:

```go
// MakeSpinHandler creates a spin handler that persists generated games.
// If repo is nil the handler still responds successfully but does not persist.
func MakeSpinHandler(repo repository.GameRepository) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		var req domain.SpinRequest

		if err := json.NewDecoder(r.Body).Decode(&req); err != nil {
			http.Error(w, "Invalid request body", http.StatusBadRequest)
			return
		}

		if len(req.Players) == 0 {
			http.Error(w, "At least one player is required", http.StatusBadRequest)
			return
		}
		if len(req.Maps) == 0 {
			http.Error(w, "At least one map is required", http.StatusBadRequest)
			return
		}

		game := usecase.GenerateGame(req.Players, req.Maps, req.PreviousTeams)

		if repo != nil {
			if err := repo.CreateGame(game); err != nil {
				http.Error(w, err.Error(), http.StatusInternalServerError)
				return
			}
		}

		response := domain.SpinResponse{
			GameID:    game.ID,
			Timestamp: game.CreatedAt.Format("2006-01-02T15:04:05Z"),
			Map:       game.Map,
		}

		for _, team := range game.Teams {
			teamResp := domain.TeamResponse{Number: team.Number}
			for _, player := range team.Players {
				teamResp.Players = append(teamResp.Players, domain.PlayerResponse{
					Name: player.Name,
					Race: player.Race.String(),
				})
			}
			response.Teams = append(response.Teams, teamResp)
		}

		w.Header().Set("Content-Type", "application/json")
		json.NewEncoder(w).Encode(response)
	}
}
```

- [ ] **Step 4: Run tests to confirm they pass**

Run:

```powershell
go test ./internal/handler -v
```

Expected: PASS.

- [ ] **Step 5: Run full test suite**

Run:

```powershell
go test ./...
```

Expected: PASS.

- [ ] **Step 6: Commit**

```powershell
git add internal/handler/game.go internal/handler/game_test.go
git commit -m "refactor: convert SpinHandler to MakeSpinHandler(repo) and persist games"
```

---

### Task 8: Add MakeHistoryHandler

**Files:**
- Modify: `internal/domain/models.go`
- Modify: `internal/handler/game.go`
- Modify: `internal/handler/game_test.go`

- [ ] **Step 1: Add HistoryEntry response shape to domain**

Append to `internal/domain/models.go`:

```go
// HistoryEntryResponse is the JSON shape returned by GET /api/games.
// The field names match the frontend's HistoryEntry type.
type HistoryEntryResponse struct {
	GameID      string         `json:"gameId"`
	Map         string         `json:"map"`
	Date        string         `json:"date"`
	Teams       []TeamResponse `json:"teams"`
	WinningTeam *int           `json:"winningTeam"`
}
```

- [ ] **Step 2: Add the failing handler test**

Append to `internal/handler/game_test.go`:

```go
func TestMakeHistoryHandlerEmpty(t *testing.T) {
	h := MakeHistoryHandler(newMemRepo())
	req := httptest.NewRequest("GET", "/api/games", nil)
	w := httptest.NewRecorder()

	h.ServeHTTP(w, req)

	if w.Code != http.StatusOK {
		t.Fatalf("status = %d, want 200", w.Code)
	}
	var entries []domain.HistoryEntryResponse
	if err := json.NewDecoder(w.Body).Decode(&entries); err != nil {
		t.Fatalf("decode: %v", err)
	}
	if len(entries) != 0 {
		t.Errorf("entries len = %d, want 0", len(entries))
	}
}

func TestMakeHistoryHandlerWithGames(t *testing.T) {
	repo := newMemRepo()
	winner := 1
	repo.created["g1"] = &domain.Game{
		ID:     "g1",
		Status: domain.GameStatusCompleted,
		Map:    "Destination",
		Teams: []domain.Team{
			{Number: 1, Players: []domain.Player{{Name: "Alice", Race: domain.RaceTerran, Team: 1}}},
			{Number: 2, Players: []domain.Player{{Name: "Bob", Race: domain.RaceZerg, Team: 2}}},
		},
		WinningTeam: &domain.Team{Number: 1},
	}
	_ = winner

	h := MakeHistoryHandler(repo)
	req := httptest.NewRequest("GET", "/api/games", nil)
	w := httptest.NewRecorder()

	h.ServeHTTP(w, req)

	if w.Code != http.StatusOK {
		t.Fatalf("status = %d, want 200", w.Code)
	}
	var entries []domain.HistoryEntryResponse
	if err := json.NewDecoder(w.Body).Decode(&entries); err != nil {
		t.Fatalf("decode: %v", err)
	}
	if len(entries) != 1 {
		t.Fatalf("entries len = %d, want 1", len(entries))
	}
	e := entries[0]
	if e.GameID != "g1" {
		t.Errorf("gameId = %q, want g1", e.GameID)
	}
	if e.WinningTeam == nil || *e.WinningTeam != 1 {
		t.Errorf("winningTeam = %v, want 1", e.WinningTeam)
	}
	if e.Map != "Destination" {
		t.Errorf("map = %q, want Destination", e.Map)
	}
	if len(e.Teams) != 2 {
		t.Fatalf("teams len = %d, want 2", len(e.Teams))
	}
	if e.Teams[0].Players[0].Race != "Terran" {
		t.Errorf("team1 player race = %q, want Terran", e.Teams[0].Players[0].Race)
	}
}
```

- [ ] **Step 3: Run tests to confirm they fail**

Run:

```powershell
go test ./internal/handler -v -run TestMakeHistoryHandler
```

Expected: FAIL with `undefined: MakeHistoryHandler`.

- [ ] **Step 4: Implement MakeHistoryHandler**

Append to `internal/handler/game.go`:

```go
// MakeHistoryHandler serves GET /api/games — full game history, newest first.
func MakeHistoryHandler(repo repository.GameRepository) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		games, err := repo.ListGames()
		if err != nil {
			http.Error(w, err.Error(), http.StatusInternalServerError)
			return
		}

		entries := make([]domain.HistoryEntryResponse, 0, len(games))
		for _, g := range games {
			teams := make([]domain.TeamResponse, 0, len(g.Teams))
			for _, team := range g.Teams {
				tr := domain.TeamResponse{Number: team.Number}
				for _, p := range team.Players {
					tr.Players = append(tr.Players, domain.PlayerResponse{
						Name: p.Name,
						Race: p.Race.String(),
					})
				}
				teams = append(teams, tr)
			}

			var winner *int
			if g.WinningTeam != nil {
				n := g.WinningTeam.Number
				winner = &n
			}

			entries = append(entries, domain.HistoryEntryResponse{
				GameID:      g.ID,
				Map:         g.Map,
				Date:        g.CreatedAt.UTC().Format("2006-01-02T15:04:05Z"),
				Teams:       teams,
				WinningTeam: winner,
			})
		}

		w.Header().Set("Content-Type", "application/json")
		json.NewEncoder(w).Encode(entries)
	}
}
```

- [ ] **Step 5: Run tests to confirm they pass**

Run:

```powershell
go test ./internal/handler -v
```

Expected: PASS.

- [ ] **Step 6: Commit**

```powershell
git add internal/domain/models.go internal/handler/game.go internal/handler/game_test.go
git commit -m "feat: add GET /api/games history handler"
```

---

### Task 9: Wire embedded postgres in main.go

**Files:**
- Modify: `cmd/main.go`

- [ ] **Step 1: Replace cmd/main.go**

Overwrite `cmd/main.go` with:

```go
package main

import (
	"context"
	"errors"
	"flag"
	"fmt"
	"log"
	"net/http"
	"os"
	"os/signal"
	"path/filepath"
	"syscall"
	"time"

	"baraban/internal/database"
	"baraban/internal/handler"
	"baraban/internal/repository/postgres"
)

func main() {
	port := flag.String("port", "8080", "HTTP port to listen on")
	pgBin := flag.String("pgbin", "", "Path to pre-extracted Postgres binaries (default: <exe dir>/pgbin)")
	pgData := flag.String("pgdata", "", "Path to Postgres data directory (default: <exe dir>/pgdata)")
	flag.Parse()

	exeDir, err := executableDir()
	if err != nil {
		log.Fatalf("resolve executable dir: %v", err)
	}

	binPath := *pgBin
	if binPath == "" {
		binPath = filepath.Join(exeDir, "pgbin")
	}
	dataPath := *pgData
	if dataPath == "" {
		dataPath = filepath.Join(exeDir, "pgdata")
	}

	log.Printf("starting embedded postgres: bin=%s data=%s", binPath, dataPath)

	srv := database.NewServer(database.Config{
		BinariesPath: binPath,
		DataPath:     dataPath,
	})

	startCtx, startCancel := context.WithTimeout(context.Background(), 90*time.Second)
	defer startCancel()
	db, err := srv.Start(startCtx)
	if err != nil {
		log.Fatalf("start postgres: %v", err)
	}
	defer func() {
		if err := srv.Stop(); err != nil {
			log.Printf("stop postgres: %v", err)
		}
	}()

	if err := database.RunMigrations(db); err != nil {
		log.Fatalf("run migrations: %v", err)
	}

	repo := postgres.NewGameRepository(db)

	shutdownCh := make(chan struct{}, 1)

	mux := http.NewServeMux()
	mux.HandleFunc("POST /api/games/spin", handler.MakeSpinHandler(repo))
	mux.HandleFunc("POST /api/games/result", handler.MakeResultHandler(repo))
	mux.HandleFunc("GET /api/games", handler.MakeHistoryHandler(repo))
	mux.HandleFunc("POST /api/shutdown", func(w http.ResponseWriter, r *http.Request) {
		w.WriteHeader(http.StatusNoContent)
		select {
		case shutdownCh <- struct{}{}:
		default:
		}
	})

	distDir := filepath.Join(exeDir, "dist")
	mux.HandleFunc("/", func(w http.ResponseWriter, r *http.Request) {
		filePath := filepath.Join(distDir, r.URL.Path)

		if r.URL.Path == "/" || r.URL.Path == "" {
			w.Header().Set("Cache-Control", "no-cache, no-store, must-revalidate")
			http.ServeFile(w, r, filepath.Join(distDir, "index.html"))
			return
		}

		if _, err := os.Stat(filePath); err == nil {
			http.ServeFile(w, r, filePath)
		} else {
			w.Header().Set("Cache-Control", "no-cache, no-store, must-revalidate")
			http.ServeFile(w, r, filepath.Join(distDir, "index.html"))
		}
	})

	httpServer := &http.Server{
		Addr:    ":" + *port,
		Handler: mux,
	}

	serverErrCh := make(chan error, 1)
	go func() {
		log.Printf("server listening on http://localhost:%s", *port)
		if err := httpServer.ListenAndServe(); err != nil && !errors.Is(err, http.ErrServerClosed) {
			serverErrCh <- err
		}
		close(serverErrCh)
	}()

	sigCh := make(chan os.Signal, 1)
	signal.Notify(sigCh, syscall.SIGINT, syscall.SIGTERM)

	select {
	case err := <-serverErrCh:
		if err != nil {
			log.Fatalf("http server: %v", err)
		}
	case sig := <-sigCh:
		log.Printf("received %s, shutting down", sig)
	case <-shutdownCh:
		log.Printf("received /api/shutdown, shutting down")
	}

	shutCtx, shutCancel := context.WithTimeout(context.Background(), 5*time.Second)
	defer shutCancel()
	if err := httpServer.Shutdown(shutCtx); err != nil {
		log.Printf("http shutdown: %v", err)
	}
}

func executableDir() (string, error) {
	exe, err := os.Executable()
	if err != nil {
		return "", err
	}
	resolved, err := filepath.EvalSymlinks(exe)
	if err != nil {
		return "", fmt.Errorf("resolve symlinks: %w", err)
	}
	return filepath.Dir(resolved), nil
}
```

- [ ] **Step 2: Build the server binary**

Run:

```powershell
go build -o bin/server.exe ./cmd/
```

Expected: builds without errors.

- [ ] **Step 3: Smoke-test the server (manual)**

This step requires `pgbin/` to exist. Run `Ensure-PostgresBinaries` from Task 14 first if you want a fully offline run, or rely on the embedded-postgres library's cache (first run will download). For now skip this step — the smoke test happens after Task 14.

- [ ] **Step 4: Commit**

```powershell
git add cmd/main.go
git commit -m "feat: bootstrap embedded postgres and wire repo into main"
```

---

### Task 10: Update frontend types

**Files:**
- Modify: `src/types/game.ts`

- [ ] **Step 1: Allow null winningTeam in ResultRequest**

In `src/types/game.ts` change:

```ts
export interface ResultRequest {
  gameId: string;
  winningTeam: number;
}
```

to:

```ts
export interface ResultRequest {
  gameId: string;
  winningTeam: 1 | 2 | null;
}
```

- [ ] **Step 2: Verify TypeScript compiles**

Run:

```powershell
npx tsc --noEmit
```

Expected: no errors.

- [ ] **Step 3: Commit**

```powershell
git add src/types/game.ts
git commit -m "feat(types): allow null winningTeam for skipped games"
```

---

### Task 11: Replace localStorage with backend history fetch

**Files:**
- Modify: `src/api/client.ts`

- [ ] **Step 1: Replace src/api/client.ts**

Overwrite `src/api/client.ts` with:

```ts
import { SpinRequest, SpinResponse, ResultRequest, ResultResponse, HistoryEntry } from '../types/game';

const API_BASE = '/api';

export async function spin(request: SpinRequest): Promise<SpinResponse> {
  const response = await fetch(`${API_BASE}/games/spin`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(request),
  });

  if (!response.ok) {
    throw new Error(`Spin failed: ${response.statusText}`);
  }

  return response.json();
}

export async function recordResult(request: ResultRequest): Promise<ResultResponse> {
  const response = await fetch(`${API_BASE}/games/result`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(request),
  });

  if (!response.ok) {
    throw new Error(`Record result failed: ${response.statusText}`);
  }

  return response.json();
}

export async function fetchHistory(): Promise<HistoryEntry[]> {
  const response = await fetch(`${API_BASE}/games`);

  if (!response.ok) {
    throw new Error(`Fetch history failed: ${response.statusText}`);
  }

  return response.json();
}
```

Note: `getHistory` and `saveHistoryEntry` are deliberately removed. Any caller will be updated in Task 12.

- [ ] **Step 2: Verify the type compiles (callers will fail until Task 12)**

Run:

```powershell
npx tsc --noEmit
```

Expected: errors in `src/App.tsx` referencing the removed `getHistory`/`saveHistoryEntry`. That's fine; the next task fixes them. **Do not commit yet.**

---

### Task 12: Update App.tsx to load history asynchronously

**Files:**
- Modify: `src/App.tsx`

- [ ] **Step 1: Replace src/App.tsx**

Overwrite `src/App.tsx` with:

```tsx
import { useEffect, useState } from 'react';
import { GameForm } from './components/GameForm';
import { GameDisplay } from './components/GameDisplay';
import { ResultSelector } from './components/ResultSelector';
import { GameHistory } from './components/GameHistory';
import { GameState, HistoryEntry } from './types/game';
import { spin, recordResult, fetchHistory } from './api/client';

type AppState = 'form' | 'display' | 'result' | 'history';

function teamsToNames(game: GameState): string[][] {
  return game.teams.map(t => t.players.map(p => p.name));
}

const STATE_LABEL: Record<AppState, string> = {
  form:    'CONFIGURE MATCH',
  display: 'REVIEW TEAMS',
  result:  'RECORD RESULT',
  history: 'MATCH HISTORY',
};

function App() {
  const [appState, setAppState] = useState<AppState>('form');
  const [gameState, setGameState] = useState<GameState | null>(null);
  const [loading, setLoading] = useState(false);
  const [players, setPlayers] = useState<string[]>([]);
  const [maps, setMaps] = useState<string[]>([]);
  const [previousTeams, setPreviousTeams] = useState<string[][] | undefined>(undefined);
  const [history, setHistory] = useState<HistoryEntry[]>([]);

  const refreshHistory = async () => {
    try {
      setHistory(await fetchHistory());
    } catch (err) {
      console.error('fetchHistory failed:', err);
    }
  };

  useEffect(() => {
    refreshHistory();
  }, []);

  const handleGameCreated = (game: GameState, originalPlayers: string[], originalMaps: string[]) => {
    setGameState(game);
    setPlayers(originalPlayers);
    setMaps(originalMaps);
    setPreviousTeams(teamsToNames(game));
    setAppState('display');
  };

  const handleReSpin = async () => {
    if (!players.length || !maps.length) return;
    setLoading(true);
    try {
      const newGame = await spin({ players, maps, previousTeams });
      setGameState(newGame);
      setPreviousTeams(teamsToNames(newGame));
    } catch (err) {
      console.error('Re-spin failed:', err);
    } finally {
      setLoading(false);
    }
  };

  const handleConfirm = () => setAppState('result');

  const handleResult = async (winningTeam: 1 | 2 | null) => {
    if (gameState) {
      try {
        await recordResult({ gameId: gameState.gameId, winningTeam });
      } catch (err) {
        console.error('recordResult failed:', err);
      }
      await refreshHistory();
    }
    setGameState(null);
    setAppState('form');
  };

  const handleShowHistory = async () => {
    await refreshHistory();
    setAppState('history');
  };

  return (
    <div className="sc-app">
      <header className="sc-topbar">
        <div className="sc-logo">
          <div className="sc-logo-text">SC<br/>BW</div>
        </div>
        <div className="sc-title">Baraban</div>
        <div className="sc-subtitle">Team Generator</div>
        <div className="sc-topbar-space" />
        <div className="sc-status">{STATE_LABEL[appState]}</div>
        <button className="sc-btn sc-history-btn" onClick={handleShowHistory}>
          History
        </button>
      </header>

      <div className="sc-content">
        {appState === 'form' && (
          <GameForm onGameCreated={handleGameCreated} previousTeams={previousTeams} />
        )}
        {appState === 'display' && gameState && (
          <GameDisplay
            gameState={gameState}
            onReSpin={handleReSpin}
            onConfirm={handleConfirm}
            loading={loading}
          />
        )}
        {appState === 'result' && gameState && (
          <ResultSelector gameState={gameState} onResult={handleResult} />
        )}
        {appState === 'history' && (
          <GameHistory history={history} onBack={() => setAppState('form')} />
        )}
      </div>
    </div>
  );
}

export default App;
```

- [ ] **Step 2: Build the frontend**

Run:

```powershell
npm run build
```

Expected: TypeScript compiles, Vite builds `dist/` without errors.

- [ ] **Step 3: Commit (covers Task 11 + Task 12)**

```powershell
git add src/api/client.ts src/App.tsx
git commit -m "feat(frontend): replace localStorage history with backend fetchHistory"
```

---

### Task 13: Update electron/main.cjs

**Files:**
- Modify: `electron/main.cjs`

- [ ] **Step 1: Overwrite electron/main.cjs**

Replace the file content with:

```js
'use strict';

const { app, BrowserWindow, dialog } = require('electron');
const { spawn } = require('child_process');
const fs = require('fs');
const http = require('http');
const net = require('net');
const path = require('path');

let serverProcess = null;
let serverPort = null;

function findFreePort() {
  return new Promise((resolve, reject) => {
    const srv = net.createServer();
    srv.listen(0, '127.0.0.1', () => {
      const port = srv.address().port;
      srv.close(() => resolve(port));
    });
    srv.on('error', reject);
  });
}

function serverBin() {
  const exe = process.platform === 'win32' ? 'server.exe' : 'server';
  if (app.isPackaged) {
    return path.join(process.resourcesPath, exe);
  }
  return path.join(__dirname, '..', 'bin', exe);
}

function serverCwd() {
  if (app.isPackaged) {
    return process.resourcesPath;
  }
  return path.join(__dirname, '..');
}

function pgDataPath() {
  if (!app.isPackaged) {
    return null; // server uses default (next to binary) in dev/portable
  }
  const dir = path.join(app.getPath('appData'), 'Baraban');
  fs.mkdirSync(dir, { recursive: true });
  return path.join(dir, 'pgdata');
}

function buildServerArgs(port) {
  const args = ['-port', String(port)];
  const data = pgDataPath();
  if (data) {
    args.push('-pgdata', data);
  }
  return args;
}

function startServer(port) {
  return new Promise((resolve, reject) => {
    const args = buildServerArgs(port);
    serverProcess = spawn(serverBin(), args, {
      cwd: serverCwd(),
      windowsHide: true,
    });

    serverProcess.on('error', reject);
    serverProcess.on('exit', (code, signal) => {
      console.error(`[server] exited code=${code} signal=${signal}`);
    });
    serverProcess.stderr.on('data', (d) => console.error('[server]', d.toString().trimEnd()));
    serverProcess.stdout.on('data', (d) => console.log('[server]', d.toString().trimEnd()));

    const poll = (attempts) => {
      if (attempts > 200) {
        reject(new Error('Server did not start in time'));
        return;
      }
      const req = http.get(`http://127.0.0.1:${port}/`, () => resolve());
      req.on('error', () => setTimeout(() => poll(attempts + 1), 250));
      req.end();
    };

    setTimeout(() => poll(0), 250);
  });
}

function requestShutdown(port) {
  return new Promise((resolve) => {
    const req = http.request({
      hostname: '127.0.0.1',
      port,
      path: '/api/shutdown',
      method: 'POST',
      timeout: 2000,
    }, (res) => {
      res.resume();
      res.on('end', resolve);
    });
    req.on('error', resolve);
    req.on('timeout', () => { req.destroy(); resolve(); });
    req.end();
  });
}

// Note: Node's child_process.kill('SIGTERM') on Windows is TerminateProcess —
// a force-kill, not a graceful signal. So we ask the server to shut itself
// down via HTTP, then wait for its 'exit' event. Only fall back to kill()
// if the server doesn't exit on its own within 5 s.
function shutdownServer() {
  return new Promise((resolve) => {
    if (!serverProcess || serverProcess.exitCode !== null) {
      resolve();
      return;
    }

    let resolved = false;
    const finish = () => {
      if (!resolved) {
        resolved = true;
        resolve();
      }
    };

    const timer = setTimeout(() => {
      try { serverProcess.kill(); } catch (e) { /* ignore */ }
      finish();
    }, 5000);

    serverProcess.once('exit', () => {
      clearTimeout(timer);
      finish();
    });

    if (serverPort) {
      requestShutdown(serverPort).catch(() => { /* ignore */ });
    } else {
      try { serverProcess.kill(); } catch (e) { /* ignore */ }
    }
  });
}

function createWindow(port) {
  const win = new BrowserWindow({
    width: 1280,
    height: 860,
    minWidth: 800,
    minHeight: 600,
    title: 'Baraban',
    backgroundColor: '#060912',
    webPreferences: {
      nodeIntegration: false,
      contextIsolation: true,
    },
  });

  win.setMenuBarVisibility(false);
  win.loadURL(`http://127.0.0.1:${port}/`);
}

app.whenReady().then(async () => {
  try {
    const port = await findFreePort();
    serverPort = port;
    await startServer(port);
    createWindow(port);
  } catch (err) {
    dialog.showErrorBox('Startup failed', String(err));
    app.quit();
  }
});

app.on('window-all-closed', async () => {
  await shutdownServer();
  app.quit();
});
```

Notes on the changes:
- New `pgDataPath()` returns `%APPDATA%\Baraban\pgdata` only when packaged, ensuring the parent directory exists.
- New `buildServerArgs()` adds `-pgdata` when packaged.
- New `requestShutdown(port)` POSTs to `/api/shutdown`. The server's signal handling can't be reached on Windows (Node's `kill('SIGTERM')` becomes `TerminateProcess`), so we use an HTTP shutdown endpoint instead. The 5 s fallback `serverProcess.kill()` covers the case where the server is hung.
- `app.on('window-all-closed', ...)` is now async and awaits shutdown before quitting.
- `poll(attempts)` increased from 50 to 200 (with 250 ms interval = 50 s budget) to absorb postgres initdb on first run in installed mode.

- [ ] **Step 2: Run electron in dev to confirm startup**

Run from another terminal (this also requires Task 14 if you want offline-clean behavior; if `pgbin/` is missing the server falls back to the embedded-postgres cache):

```powershell
npm run electron:dev
```

Expected: Electron window opens; server logs show `starting embedded postgres` and `server listening on http://localhost:<port>`. Close the window — process exits cleanly within 5 s.

- [ ] **Step 3: Commit**

```powershell
git add electron/main.cjs
git commit -m "feat(electron): pgdata override + graceful SIGTERM shutdown"
```

---

### Task 14: Add Ensure-PostgresBinaries to build.ps1

**Files:**
- Modify: `build.ps1`

- [ ] **Step 1: Add the function and call it in the entry point**

Edit `build.ps1`. Insert the following block immediately after the existing `Ensure-Node` function and before `Build-GoServer`:

```powershell
# ── Postgres binaries (zonky.io / fergusstrange embedded-postgres) ─────────────
$PG_VERSION = '16.6.0'

function Ensure-PostgresBinaries {
    Write-Step "Checking embedded Postgres binaries  (pgbin\)"

    $pgBinDir = Join-Path $PSScriptRoot 'pgbin'
    $initdb   = Join-Path $pgBinDir 'bin\initdb.exe'

    if (Test-Path $initdb) {
        Write-Ok "pgbin already populated  ($PG_VERSION)"
        return
    }

    if (Test-Path $pgBinDir) { Remove-Item $pgBinDir -Recurse -Force }
    New-Item -ItemType Directory -Path $pgBinDir | Out-Null

    $tmpRoot = Join-Path $env:TEMP "baraban-pgbin-$([guid]::NewGuid())"
    New-Item -ItemType Directory -Path $tmpRoot | Out-Null

    try {
        $jarUrl  = "https://repo1.maven.org/maven2/io/zonky/test/postgres/embedded-postgres-binaries-windows-amd64/$PG_VERSION/embedded-postgres-binaries-windows-amd64-$PG_VERSION.jar"
        $jarPath = Join-Path $tmpRoot 'pg.jar'
        Write-Host "    Downloading $jarUrl" -ForegroundColor DarkCyan
        Invoke-WebRequest -Uri $jarUrl -OutFile $jarPath -UseBasicParsing
        if (-not (Test-Path $jarPath)) { Write-Fatal "download failed: $jarUrl" }

        # The jar is a zip; extract it then locate the inner .txz
        $jarExtract = Join-Path $tmpRoot 'jar'
        Expand-Archive -Path $jarPath -DestinationPath $jarExtract -Force
        $txz = Get-ChildItem -Path $jarExtract -Filter '*.txz' -Recurse | Select-Object -First 1
        if (-not $txz) { Write-Fatal "no .txz found in $jarPath" }

        Write-Host "    Extracting $($txz.Name) -> pgbin\" -ForegroundColor DarkCyan
        & tar.exe -xf $txz.FullName -C $pgBinDir
        if ($LASTEXITCODE -ne 0) { Write-Fatal "tar.exe failed (exit $LASTEXITCODE) extracting $($txz.FullName)" }

        if (-not (Test-Path $initdb)) {
            Write-Fatal "initdb.exe not found at $initdb after extraction"
        }

        Write-Ok "pgbin populated  ($PG_VERSION)"
    } finally {
        Remove-Item $tmpRoot -Recurse -Force -ErrorAction SilentlyContinue
    }
}
```

Then add the call in the entry-point block at the bottom of the file. Change:

```powershell
Ensure-Go
Ensure-Node
Build-GoServer
Build-Frontend
Build-Installer
```

to:

```powershell
Ensure-Go
Ensure-Node
Ensure-PostgresBinaries
Build-GoServer
Build-Frontend
Build-Installer
```

- [ ] **Step 2: Run only the binary-fetching step manually**

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -Command "& { . .\build.ps1; Ensure-PostgresBinaries }"
```

Expected: downloads and extracts `pgbin/`. Verify `pgbin\bin\initdb.exe` exists. Re-run — should report "pgbin already populated" without re-downloading.

- [ ] **Step 3: Commit**

```powershell
git add build.ps1
git commit -m "build: download and extract embedded postgres binaries to pgbin/"
```

---

### Task 15: Bundle pgbin in the installer

**Files:**
- Modify: `package.json`

- [ ] **Step 1: Add pgbin to extraResources and bump version**

In `package.json`:
- change `"version": "1.2.1"` to `"version": "1.3.0"`
- in the `build.extraResources` array, add an entry for `pgbin`. The full array should be:

```json
"extraResources": [
  {
    "from": "bin/server.exe",
    "to": "server.exe"
  },
  {
    "from": "dist",
    "to": "dist"
  },
  {
    "from": "pgbin",
    "to": "pgbin"
  }
]
```

Also bump `package-lock.json`:

```json
{
  "name": "baraban",
  "version": "1.3.0",
  ...
  "packages": {
    "": {
      "name": "baraban",
      "version": "1.3.0",
      ...
```

- [ ] **Step 2: Verify package.json is valid JSON**

Run:

```powershell
node -e "JSON.parse(require('fs').readFileSync('package.json','utf8'))"
```

Expected: no output (valid).

- [ ] **Step 3: Commit**

```powershell
git add package.json package-lock.json
git commit -m "build: bundle pgbin in electron installer; bump to 1.3.0"
```

---

### Task 16: Full build and smoke test

**Files:** none (build + manual verification)

- [ ] **Step 1: Run the full build**

```powershell
.\build.ps1
```

Expected: each step completes; final NSIS installer at `release\Baraban Setup 1.3.0.exe` and portable at `release\Baraban 1.3.0.exe`.

- [ ] **Step 2: Smoke test — portable mode**

Run the portable exe in a fresh empty directory:

```powershell
Copy-Item release\"Baraban 1.3.0.exe" $env:TEMP\baraban-portable-test\
Start-Process $env:TEMP\baraban-portable-test\"Baraban 1.3.0.exe"
```

Expected:
- App window opens within ~5–10 s on first launch (initdb runs).
- Spin a game (e.g. players "Alice, Bob, Charlie, Dave"; map "Lost Temple"), record team 1 as winner.
- Click History → game appears.
- Close app.
- Restart app → History still shows the recorded game.
- Verify `pgdata/` exists in the same directory as the portable exe.

- [ ] **Step 3: Smoke test — installed mode**

Run the NSIS installer; install to default per-user location. Launch from Start Menu.

Expected:
- App opens; spin, record, restart — history persists across restarts.
- Verify `%APPDATA%\Baraban\pgdata\` was created.
- Uninstall via Add/Remove Programs. Verify `%APPDATA%\Baraban\pgdata\` is **preserved** (NSIS does not delete user data outside the install dir).

- [ ] **Step 4: Final commit (if any docs/version cleanup)**

If the smoke test exposed nothing requiring a change, no commit needed. Otherwise commit fixes individually.

---

## Manual verification checklist

After Task 16:

- [ ] Portable exe creates `pgdata/` next to the binary on first run
- [ ] Installed exe creates `%APPDATA%\Baraban\pgdata\` on first run
- [ ] Spin → game shows in history with `winningTeam` populated correctly
- [ ] Skip (record without choosing winner) → game shows in history with `winningTeam` null and "SKIPPED" tag
- [ ] Re-spin avoids identical team composition
- [ ] App startup time on warm cache ≤ 3 s
- [ ] App shuts down within 5 s when window is closed (no orphaned `postgres.exe` in Task Manager)
- [ ] Two simultaneous instances → second one shows "Startup failed" dialog (data dir lock collision)
- [ ] Uninstall (NSIS) leaves user data in `%APPDATA%\Baraban\pgdata\` intact

## Out of scope (do not implement)

- localStorage migration of pre-1.3.0 game history (per spec — drop)
- macOS / Linux installer support
- Backup / restore UI
- Multi-user or cloud sync
- Singleton-instance enforcement at the Electron layer
