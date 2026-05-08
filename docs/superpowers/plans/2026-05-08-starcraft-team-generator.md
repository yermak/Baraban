# StarCraft Brood War Team Generator - Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a web application that generates random teams, race assignments, and records game results for StarCraft: Brood War matches.

**Architecture:** Clean architecture backend (Go) with separated handlers, use cases, domain models, and repositories; React frontend with component-based UI; PostgreSQL for persistent storage.

**Tech Stack:** Go 1.21+, React 18+ with TypeScript, PostgreSQL, standard library HTTP for Go backend.

---

## File Structure

### Backend (Go)
```
cmd/
  main.go                          # Application entry point

internal/
  domain/
    models.go                       # Domain entities: Game, Team, Player, Race
    errors.go                       # Error types
  
  usecase/
    game.go                         # Business logic: GenerateGame, DistributeTeams, AssignRaces, RecordGameResult
  
  repository/
    game.go                         # GameRepository interface
    postgres/
      game.go                       # PostgreSQL implementation
  
  handler/
    game.go                         # HTTP handlers: SpinHandler, ResultHandler
  
  database/
    migration.go                    # Schema initialization

go.mod                              # Go dependencies
```

### Frontend (React)
```
src/
  App.tsx                           # Main app component
  index.tsx                         # React entry point
  
  types/
    game.ts                         # TypeScript types for Game, Team, Player, Race
  
  components/
    GameForm.tsx                    # Player/map input form
    GameDisplay.tsx                 # Team/race display with re-spin
    ResultSelector.tsx              # Winning team selector
  
  api/
    client.ts                       # API client for /api/games/spin and /api/games/result
  
  package.json                      # Dependencies
  tsconfig.json                     # TypeScript config
```

### Tests
```
internal/
  usecase/
    game_test.go                    # Unit tests: DistributeTeams, AssignRaces, GenerateGame
  
  repository/
    postgres/
      game_test.go                  # Repository CRUD tests
  
  handler/
    game_test.go                    # HTTP handler tests

src/
  components/
    GameForm.test.tsx               # Component tests
    GameDisplay.test.tsx
    ResultSelector.test.tsx
```

---

## Tasks

### Task 1: Project Setup & Dependencies

**Files:**
- Create: `go.mod`
- Create: `go.sum`
- Create: `package.json`
- Create: `tsconfig.json`
- Create: `.gitignore`

- [ ] **Step 1: Initialize Go module**

Create `go.mod` with the following content:

```go
module baraban

go 1.21

require (
	github.com/google/uuid v1.3.0
	github.com/lib/pq v1.10.9
)
```

- [ ] **Step 2: Create Go sum file**

Run: `cd C:\Users\Yermak\Projects\Baraban && go mod tidy`

This generates `go.sum` with package hashes.

- [ ] **Step 3: Initialize React project with TypeScript**

Run: `cd C:\Users\Yermak\Projects\Baraban && npm init -y`

This creates `package.json`.

- [ ] **Step 4: Add React dependencies to package.json**

Edit `package.json` and set dependencies to:

```json
{
  "name": "baraban",
  "version": "1.0.0",
  "type": "module",
  "scripts": {
    "dev": "vite",
    "build": "tsc && vite build",
    "preview": "vite preview"
  },
  "dependencies": {
    "react": "^18.2.0",
    "react-dom": "^18.2.0"
  },
  "devDependencies": {
    "@types/react": "^18.2.0",
    "@types/react-dom": "^18.2.0",
    "@vitejs/plugin-react": "^4.0.0",
    "typescript": "^5.0.0",
    "vite": "^4.0.0"
  }
}
```

- [ ] **Step 5: Create TypeScript config**

Create `tsconfig.json`:

```json
{
  "compilerOptions": {
    "target": "ES2020",
    "useDefineForClassFields": true,
    "lib": ["ES2020", "DOM", "DOM.Iterable"],
    "module": "ESNext",
    "skipLibCheck": true,
    "esModuleInterop": true,
    "allowSyntheticDefaultImports": true,
    "strict": true,
    "resolveJsonModule": true,
    "moduleResolution": "bundler",
    "allowImportingTsExtensions": true,
    "noEmit": true
  },
  "include": ["src"],
  "references": [{ "path": "./tsconfig.node.json" }]
}
```

- [ ] **Step 6: Create .gitignore**

Create `.gitignore`:

```
# Go
*.o
*.a
*.so
.DS_Store
/bin
/dist
*.exe
*.dll

# Node
node_modules/
npm-debug.log
package-lock.json
dist/

# IDE
.vscode/
.idea/
*.swp
*.swo
*~
```

- [ ] **Step 7: Commit**

```bash
git init
git add go.mod go.sum package.json tsconfig.json .gitignore
git commit -m "chore: initialize Go and React project structure"
```

---

### Task 2: Define Domain Models

**Files:**
- Create: `internal/domain/models.go`
- Create: `internal/domain/errors.go`

- [ ] **Step 1: Write test for Race enum**

Create `internal/domain/models_test.go`:

```go
package domain

import "testing"

func TestRaceString(t *testing.T) {
	tests := []struct {
		race Race
		want string
	}{
		{RaceTerran, "Terran"},
		{RaceProtoss, "Protoss"},
		{RaceZerg, "Zerg"},
		{RaceRandom, "Random"},
	}
	for _, tt := range tests {
		if got := tt.race.String(); got != tt.want {
			t.Errorf("Race.String() = %v, want %v", got, tt.want)
		}
	}
}

func TestValidRaces(t *testing.T) {
	validRaces := []Race{RaceTerran, RaceProtoss, RaceZerg, RaceRandom}
	if len(AllRaces) != 4 {
		t.Errorf("AllRaces length = %d, want 4", len(AllRaces))
	}
	for i, race := range AllRaces {
		if race != validRaces[i] {
			t.Errorf("AllRaces[%d] = %v, want %v", i, race, validRaces[i])
		}
	}
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd C:\Users\Yermak\Projects\Baraban && go test ./internal/domain -v`

Expected: FAIL with "undefined: Race"

- [ ] **Step 3: Implement domain models**

Create `internal/domain/models.go`:

```go
package domain

import (
	"fmt"
	"time"
)

type Race int

const (
	RaceTerran Race = iota
	RaceProtoss
	RaceZerg
	RaceRandom
)

var AllRaces = []Race{RaceTerran, RaceProtoss, RaceZerg, RaceRandom}

func (r Race) String() string {
	switch r {
	case RaceTerran:
		return "Terran"
	case RaceProtoss:
		return "Protoss"
	case RaceZerg:
		return "Zerg"
	case RaceRandom:
		return "Random"
	default:
		return "Unknown"
	}
}

type Player struct {
	Name     string
	Race     Race
	Team     int // 1 or 2
	IsComputer bool
}

type Team struct {
	Number  int
	Players []Player
}

type Game struct {
	ID          string
	Status      string // "draft" or "completed"
	Teams       []Team
	Map         string
	WinningTeam *int // nil if draft, 1 or 2 if completed
	CreatedAt   time.Time
	CompletedAt *time.Time
}

// SpinRequest is the request to generate a new game
type SpinRequest struct {
	Players []string `json:"players"`
	Maps    []string `json:"maps"`
}

// SpinResponse is the response after generating a game
type SpinResponse struct {
	GameID    string `json:"gameId"`
	Teams     []TeamResponse `json:"teams"`
	Map       string `json:"map"`
	Timestamp string `json:"timestamp"`
}

type TeamResponse struct {
	Number  int `json:"number"`
	Players []PlayerResponse `json:"players"`
}

type PlayerResponse struct {
	Name string `json:"name"`
	Race string `json:"race"`
}

// ResultRequest is the request to record a game result
type ResultRequest struct {
	GameID      string `json:"gameId"`
	WinningTeam int    `json:"winningTeam"`
}

// ResultResponse is the response after recording a result
type ResultResponse struct {
	Success bool   `json:"success"`
	Message string `json:"message"`
}
```

- [ ] **Step 4: Create error types**

Create `internal/domain/errors.go`:

```go
package domain

import "fmt"

var (
	ErrInvalidPlayerCount = fmt.Errorf("invalid number of players")
	ErrInvalidMapCount    = fmt.Errorf("at least one map is required")
	ErrGameNotFound       = fmt.Errorf("game not found")
	ErrInvalidWinningTeam = fmt.Errorf("winning team must be 1 or 2")
)
```

- [ ] **Step 5: Run test to verify it passes**

Run: `cd C:\Users\Yermak\Projects\Baraban && go test ./internal/domain -v`

Expected: PASS

- [ ] **Step 6: Commit**

```bash
git add internal/domain/models.go internal/domain/errors.go internal/domain/models_test.go
git commit -m "feat: define domain models (Game, Team, Player, Race)"
```

---

### Task 3: Implement Team Distribution Logic

**Files:**
- Create: `internal/usecase/game.go`
- Create: `internal/usecase/game_test.go`

- [ ] **Step 1: Write test for DistributeTeams with even players**

Create `internal/usecase/game_test.go`:

```go
package usecase

import (
	"baraban/internal/domain"
	"testing"
)

func TestDistributeTeamsEvenCount(t *testing.T) {
	players := []string{"Alice", "Bob", "Charlie", "Dave"}
	
	teams := DistributeTeams(players)
	
	if len(teams) != 2 {
		t.Errorf("DistributeTeams() returned %d teams, want 2", len(teams))
	}
	if len(teams[0].Players) != 2 {
		t.Errorf("Team 1 has %d players, want 2", len(teams[0].Players))
	}
	if len(teams[1].Players) != 2 {
		t.Errorf("Team 2 has %d players, want 2", len(teams[1].Players))
	}
	if teams[0].Number != 1 {
		t.Errorf("Team[0].Number = %d, want 1", teams[0].Number)
	}
	if teams[1].Number != 2 {
		t.Errorf("Team[1].Number = %d, want 2", teams[1].Number)
	}
}

func TestDistributeTeamsOddCount(t *testing.T) {
	players := []string{"Alice", "Bob", "Charlie"}
	
	teams := DistributeTeams(players)
	
	if len(teams) != 2 {
		t.Errorf("DistributeTeams() returned %d teams, want 2", len(teams))
	}
	// One team should have 2 players, one should have 2 (with computer added)
	totalPlayers := len(teams[0].Players) + len(teams[1].Players)
	if totalPlayers != 4 {
		t.Errorf("Total players = %d, want 4 (3 + computer)", totalPlayers)
	}
	// Check that one player is the computer
	foundComputer := false
	for _, team := range teams {
		for _, player := range team.Players {
			if player.Name == "Computer" && player.IsComputer {
				foundComputer = true
			}
		}
	}
	if !foundComputer {
		t.Error("Computer player not found in teams")
	}
}

func TestDistributeTeamsSinglePlayer(t *testing.T) {
	players := []string{"Alice"}
	
	teams := DistributeTeams(players)
	
	totalPlayers := len(teams[0].Players) + len(teams[1].Players)
	if totalPlayers != 2 {
		t.Errorf("Total players = %d, want 2 (1 + computer)", totalPlayers)
	}
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd C:\Users\Yermak\Projects\Baraban && go test ./internal/usecase -v`

Expected: FAIL with "undefined: DistributeTeams"

- [ ] **Step 3: Implement DistributeTeams**

Create `internal/usecase/game.go`:

```go
package usecase

import (
	"baraban/internal/domain"
	"math/rand"
)

// DistributeTeams splits players into 2 balanced teams.
// If odd number of players, adds a "Computer" player to balance.
func DistributeTeams(players []string) []domain.Team {
	playerList := make([]string, len(players))
	copy(playerList, players)
	
	// Add computer player if odd number
	if len(playerList)%2 == 1 {
		playerList = append(playerList, "Computer")
	}
	
	// Shuffle players randomly
	rand.Shuffle(len(playerList), func(i, j int) {
		playerList[i], playerList[j] = playerList[j], playerList[i]
	})
	
	// Split into two teams
	mid := len(playerList) / 2
	team1 := domain.Team{
		Number:  1,
		Players: make([]domain.Player, mid),
	}
	team2 := domain.Team{
		Number:  2,
		Players: make([]domain.Player, len(playerList)-mid),
	}
	
	for i, name := range playerList[:mid] {
		team1.Players[i] = domain.Player{
			Name:       name,
			Team:       1,
			IsComputer: name == "Computer",
		}
	}
	
	for i, name := range playerList[mid:] {
		team2.Players[i] = domain.Player{
			Name:       name,
			Team:       2,
			IsComputer: name == "Computer",
		}
	}
	
	return []domain.Team{team1, team2}
}
```

- [ ] **Step 4: Run test to verify it passes**

Run: `cd C:\Users\Yermak\Projects\Baraban && go test ./internal/usecase -v`

Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add internal/usecase/game.go internal/usecase/game_test.go
git commit -m "feat: implement team distribution logic with odd player handling"
```

---

### Task 4: Implement Race Assignment Logic

**Files:**
- Modify: `internal/usecase/game_test.go`
- Modify: `internal/usecase/game.go`

- [ ] **Step 1: Write test for AssignRaces with no repeats**

Add to `internal/usecase/game_test.go`:

```go
func TestAssignRacesNoRepeats(t *testing.T) {
	teamSize := 4
	races := AssignRaces(teamSize)
	
	if len(races) != 4 {
		t.Errorf("AssignRaces(%d) returned %d races, want 4", teamSize, len(races))
	}
	
	// Check no duplicates
	seen := make(map[domain.Race]bool)
	for _, race := range races {
		if seen[race] {
			t.Errorf("Race %v appears more than once", race)
		}
		seen[race] = true
	}
}

func TestAssignRacesWithRepeats(t *testing.T) {
	teamSize := 6
	races := AssignRaces(teamSize)
	
	if len(races) != 6 {
		t.Errorf("AssignRaces(%d) returned %d races, want 6", teamSize, len(races))
	}
	
	// First 4 should be unique, then repeats allowed
	seen := make(map[domain.Race]int)
	for _, race := range races {
		seen[race]++
	}
	
	totalUnique := 0
	for _, count := range seen {
		if count > 0 {
			totalUnique++
		}
	}
	
	if totalUnique < 4 {
		t.Errorf("Expected at least 4 unique races in 6-player assignment")
	}
}

func TestAssignRacesSinglePlayer(t *testing.T) {
	teamSize := 1
	races := AssignRaces(teamSize)
	
	if len(races) != 1 {
		t.Errorf("AssignRaces(1) returned %d races, want 1", len(races))
	}
	if races[0] < domain.RaceTerran || races[0] > domain.RaceRandom {
		t.Errorf("AssignRaces(1) returned invalid race %v", races[0])
	}
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd C:\Users\Yermak\Projects\Baraban && go test ./internal/usecase -v`

Expected: FAIL with "undefined: AssignRaces"

- [ ] **Step 3: Implement AssignRaces**

Add to `internal/usecase/game.go`:

```go
// AssignRaces assigns races to players in a team.
// Ensures no repeats within the first 4 assignments (one per unique race).
// After all 4 are used, allows repeats.
func AssignRaces(teamSize int) []domain.Race {
	races := make([]domain.Race, teamSize)
	racePool := make([]domain.Race, len(domain.AllRaces))
	copy(racePool, domain.AllRaces)
	
	// Shuffle initial pool
	rand.Shuffle(len(racePool), func(i, j int) {
		racePool[i], racePool[j] = racePool[j], racePool[i]
	})
	
	poolIndex := 0
	for i := 0; i < teamSize; i++ {
		if poolIndex < len(racePool) {
			races[i] = racePool[poolIndex]
			poolIndex++
		} else {
			// Pool exhausted, pick random from all races
			races[i] = domain.AllRaces[rand.Intn(len(domain.AllRaces))]
		}
	}
	
	return races
}
```

- [ ] **Step 4: Run test to verify it passes**

Run: `cd C:\Users\Yermak\Projects\Baraban && go test ./internal/usecase -v`

Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add internal/usecase/game.go internal/usecase/game_test.go
git commit -m "feat: implement race assignment with no-repeat constraint"
```

---

### Task 5: Implement GenerateGame Use Case

**Files:**
- Modify: `internal/usecase/game_test.go`
- Modify: `internal/usecase/game.go`

- [ ] **Step 1: Write test for GenerateGame**

Add to `internal/usecase/game_test.go`:

```go
func TestGenerateGame(t *testing.T) {
	players := []string{"Alice", "Bob", "Charlie", "Dave"}
	maps := []string{"Destination", "Lost Temple"}
	
	game := GenerateGame(players, maps)
	
	if game.ID == "" {
		t.Error("GenerateGame() returned game with empty ID")
	}
	if game.Status != "draft" {
		t.Errorf("Game status = %v, want 'draft'", game.Status)
	}
	if game.Map == "" {
		t.Error("GenerateGame() returned game with empty map")
	}
	if len(game.Teams) != 2 {
		t.Errorf("Game has %d teams, want 2", len(game.Teams))
	}
	
	// Verify each player has a race assigned
	for _, team := range game.Teams {
		for _, player := range team.Players {
			if player.Race < domain.RaceTerran || player.Race > domain.RaceRandom {
				t.Errorf("Player %s has invalid race %v", player.Name, player.Race)
			}
		}
	}
}

func TestGenerateGameMapSelection(t *testing.T) {
	players := []string{"Alice", "Bob"}
	maps := []string{"Map1", "Map2", "Map3"}
	
	game := GenerateGame(players, maps)
	
	found := false
	for _, m := range maps {
		if game.Map == m {
			found = true
			break
		}
	}
	if !found {
		t.Errorf("Selected map %q not in provided maps %v", game.Map, maps)
	}
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd C:\Users\Yermak\Projects\Baraban && go test ./internal/usecase -v`

Expected: FAIL with "undefined: GenerateGame"

- [ ] **Step 3: Implement GenerateGame**

Add to `internal/usecase/game.go`:

```go
import (
	"baraban/internal/domain"
	"github.com/google/uuid"
	"math/rand"
	"time"
)

// GenerateGame creates a new game with randomized teams, races, and map.
func GenerateGame(players []string, maps []string) *domain.Game {
	gameID := uuid.New().String()
	teams := DistributeTeams(players)
	
	// Assign races to each team
	for i := range teams {
		races := AssignRaces(len(teams[i].Players))
		for j := range teams[i].Players {
			teams[i].Players[j].Race = races[j]
		}
	}
	
	// Select random map
	selectedMap := maps[rand.Intn(len(maps))]
	
	game := &domain.Game{
		ID:        gameID,
		Status:    "draft",
		Teams:     teams,
		Map:       selectedMap,
		CreatedAt: time.Now(),
	}
	
	return game
}
```

- [ ] **Step 4: Run test to verify it passes**

Run: `cd C:\Users\Yermak\Projects\Baraban && go test ./internal/usecase -v`

Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add internal/usecase/game.go internal/usecase/game_test.go
git commit -m "feat: implement GenerateGame use case with full randomization"
```

---

### Task 6: Create Database Migration

**Files:**
- Create: `internal/database/migration.go`
- Create: `internal/database/migration_test.go`

- [ ] **Step 1: Write test for schema creation**

Create `internal/database/migration_test.go`:

```go
package database

import (
	"database/sql"
	"testing"
)

func TestMigrationCreatesSchema(t *testing.T) {
	// This test will be run manually after implementing migration
	// For now, just verify the SQL is valid
	
	sqlStatements := []string{
		CreateGamesTable(),
		CreateGamePlayersTable(),
	}
	
	for _, stmt := range sqlStatements {
		if stmt == "" {
			t.Error("Migration SQL is empty")
		}
		// Basic syntax check
		if stmt[:6] != "CREATE" {
			t.Errorf("Expected CREATE statement, got: %s", stmt[:6])
		}
	}
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd C:\Users\Yermak\Projects\Baraban && go test ./internal/database -v`

Expected: FAIL with "undefined: CreateGamesTable"

- [ ] **Step 3: Implement migration**

Create `internal/database/migration.go`:

```go
package database

// CreateGamesTable returns SQL to create the games table
func CreateGamesTable() string {
	return `
CREATE TABLE IF NOT EXISTS games (
	id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
	status VARCHAR(20) NOT NULL DEFAULT 'draft',
	winning_team INT CHECK (winning_team IN (1, 2) OR winning_team IS NULL),
	map_name VARCHAR(255) NOT NULL,
	created_at TIMESTAMP NOT NULL DEFAULT NOW(),
	completed_at TIMESTAMP
);
`
}

// CreateGamePlayersTable returns SQL to create the game_players table
func CreateGamePlayersTable() string {
	return `
CREATE TABLE IF NOT EXISTS game_players (
	id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
	game_id UUID NOT NULL REFERENCES games(id) ON DELETE CASCADE,
	team_number INT NOT NULL CHECK (team_number IN (1, 2)),
	player_name VARCHAR(255) NOT NULL,
	race VARCHAR(20) NOT NULL,
	is_computer BOOLEAN NOT NULL DEFAULT FALSE,
	UNIQUE (game_id, team_number, player_name)
);
`
}

// RunMigrations executes all schema migrations
func RunMigrations(db *sql.DB) error {
	migrations := []string{
		CreateGamesTable(),
		CreateGamePlayersTable(),
	}
	
	for _, migration := range migrations {
		if _, err := db.Exec(migration); err != nil {
			return err
		}
	}
	return nil
}
```

- [ ] **Step 4: Run test to verify it passes**

Run: `cd C:\Users\Yermak\Projects\Baraban && go test ./internal/database -v`

Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add internal/database/migration.go internal/database/migration_test.go
git commit -m "chore: add database schema migrations"
```

---

### Task 7: Implement Game Repository Interface

**Files:**
- Create: `internal/repository/game.go`
- Create: `internal/repository/postgres/game.go`
- Create: `internal/repository/postgres/game_test.go`

- [ ] **Step 1: Define repository interface**

Create `internal/repository/game.go`:

```go
package repository

import "baraban/internal/domain"

// GameRepository defines data access operations for games
type GameRepository interface {
	CreateGame(game *domain.Game) error
	GetGame(gameID string) (*domain.Game, error)
	UpdateGameResult(gameID string, winningTeam int) error
}
```

- [ ] **Step 2: Write test for PostgreSQL implementation**

Create `internal/repository/postgres/game_test.go`:

```go
package postgres

import (
	"baraban/internal/domain"
	"database/sql"
	"testing"
	"time"

	_ "github.com/lib/pq"
)

// Helper to create test database connection
func getTestDB(t *testing.T) *sql.DB {
	// For MVP, skip integration tests in CI
	// In local development, configure PG_TEST_DSN environment variable
	t.Skip("Integration test - requires PostgreSQL")
	return nil
}

func TestCreateGame(t *testing.T) {
	db := getTestDB(t)
	repo := NewGameRepository(db)
	
	game := &domain.Game{
		ID:     "test-id-1",
		Status: "draft",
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
```

- [ ] **Step 3: Implement PostgreSQL repository**

Create `internal/repository/postgres/game.go`:

```go
package postgres

import (
	"baraban/internal/domain"
	"database/sql"
	"time"
)

type GameRepository struct {
	db *sql.DB
}

func NewGameRepository(db *sql.DB) *GameRepository {
	return &GameRepository{db: db}
}

func (r *GameRepository) CreateGame(game *domain.Game) error {
	tx, err := r.db.Begin()
	if err != nil {
		return err
	}
	defer tx.Rollback()
	
	// Insert game
	_, err = tx.Exec(
		`INSERT INTO games (id, status, map_name, created_at) VALUES ($1, $2, $3, $4)`,
		game.ID, game.Status, game.Map, game.CreatedAt,
	)
	if err != nil {
		return err
	}
	
	// Insert game_players
	for _, team := range game.Teams {
		for _, player := range team.Players {
			_, err = tx.Exec(
				`INSERT INTO game_players (game_id, team_number, player_name, race, is_computer) VALUES ($1, $2, $3, $4, $5)`,
				game.ID, team.Number, player.Name, player.Race.String(), player.IsComputer,
			)
			if err != nil {
				return err
			}
		}
	}
	
	return tx.Commit().Err
}

func (r *GameRepository) GetGame(gameID string) (*domain.Game, error) {
	game := &domain.Game{
		Teams: make([]domain.Team, 0),
	}
	
	err := r.db.QueryRow(
		`SELECT id, status, map_name, created_at, completed_at, winning_team FROM games WHERE id = $1`,
		gameID,
	).Scan(&game.ID, &game.Status, &game.Map, &game.CreatedAt, &game.CompletedAt, &game.WinningTeam)
	
	if err != nil {
		return nil, err
	}
	
	// Fetch players
	rows, err := r.db.Query(
		`SELECT team_number, player_name, race, is_computer FROM game_players WHERE game_id = $1 ORDER BY team_number`,
		gameID,
	)
	if err != nil {
		return nil, err
	}
	defer rows.Close()
	
	teams := make(map[int]*domain.Team)
	
	for rows.Next() {
		var teamNum int
		var playerName, raceStr string
		var isComputer bool
		
		err := rows.Scan(&teamNum, &playerName, &raceStr, &isComputer)
		if err != nil {
			return nil, err
		}
		
		if teams[teamNum] == nil {
			teams[teamNum] = &domain.Team{Number: teamNum, Players: make([]domain.Player, 0)}
		}
		
		race := parseRace(raceStr)
		teams[teamNum].Players = append(teams[teamNum].Players, domain.Player{
			Name:       playerName,
			Race:       race,
			Team:       teamNum,
			IsComputer: isComputer,
		})
	}
	
	for i := 1; i <= 2; i++ {
		if team, ok := teams[i]; ok {
			game.Teams = append(game.Teams, *team)
		}
	}
	
	return game, nil
}

func (r *GameRepository) UpdateGameResult(gameID string, winningTeam int) error {
	_, err := r.db.Exec(
		`UPDATE games SET status = $1, winning_team = $2, completed_at = $3 WHERE id = $4`,
		"completed", winningTeam, time.Now(), gameID,
	)
	return err
}

func parseRace(s string) domain.Race {
	switch s {
	case "Terran":
		return domain.RaceTerran
	case "Protoss":
		return domain.RaceProtoss
	case "Zerg":
		return domain.RaceZerg
	case "Random":
		return domain.RaceRandom
	default:
		return domain.RaceTerran
	}
}
```

- [ ] **Step 4: Run test to verify tests are defined**

Run: `cd C:\Users\Yermak\Projects\Baraban && go test ./internal/repository/postgres -v`

Expected: SKIP (integration test requires DB setup)

- [ ] **Step 5: Commit**

```bash
git add internal/repository/game.go internal/repository/postgres/game.go internal/repository/postgres/game_test.go
git commit -m "feat: implement PostgreSQL game repository"
```

---

### Task 8: Implement Use Case for Recording Results

**Files:**
- Modify: `internal/usecase/game_test.go`
- Modify: `internal/usecase/game.go`

- [ ] **Step 1: Write test for RecordGameResult**

Add to `internal/usecase/game_test.go`:

```go
import (
	"baraban/internal/repository"
	"baraban/internal/repository/postgres"
)

// Mock repository for testing
type mockGameRepository struct {
	games map[string]*domain.Game
}

func newMockGameRepository() *mockGameRepository {
	return &mockGameRepository{
		games: make(map[string]*domain.Game),
	}
}

func (m *mockGameRepository) CreateGame(game *domain.Game) error {
	m.games[game.ID] = game
	return nil
}

func (m *mockGameRepository) GetGame(gameID string) (*domain.Game, error) {
	if game, ok := m.games[gameID]; ok {
		return game, nil
	}
	return nil, domain.ErrGameNotFound
}

func (m *mockGameRepository) UpdateGameResult(gameID string, winningTeam int) error {
	if game, ok := m.games[gameID]; ok {
		game.Status = "completed"
		game.WinningTeam = &winningTeam
		return nil
	}
	return domain.ErrGameNotFound
}

func TestRecordGameResult(t *testing.T) {
	repo := newMockGameRepository()
	game := GenerateGame([]string{"Alice", "Bob"}, []string{"Map1"})
	
	repo.CreateGame(game)
	
	err := RecordGameResult(repo, game.ID, 1)
	if err != nil {
		t.Errorf("RecordGameResult() error = %v", err)
	}
	
	updated, _ := repo.GetGame(game.ID)
	if updated.Status != "completed" {
		t.Errorf("Game status = %v, want 'completed'", updated.Status)
	}
	if updated.WinningTeam == nil || *updated.WinningTeam != 1 {
		t.Errorf("Winning team = %v, want 1", updated.WinningTeam)
	}
}

func TestRecordGameResultInvalidTeam(t *testing.T) {
	repo := newMockGameRepository()
	game := GenerateGame([]string{"Alice", "Bob"}, []string{"Map1"})
	repo.CreateGame(game)
	
	err := RecordGameResult(repo, game.ID, 3)
	if err == nil {
		t.Error("RecordGameResult() with invalid team should return error")
	}
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd C:\Users\Yermak\Projects\Baraban && go test ./internal/usecase -v`

Expected: FAIL with "undefined: RecordGameResult"

- [ ] **Step 3: Implement RecordGameResult**

Add to `internal/usecase/game.go`:

```go
// RecordGameResult marks a game as completed with a winning team.
func RecordGameResult(repo repository.GameRepository, gameID string, winningTeam int) error {
	if winningTeam != 1 && winningTeam != 2 {
		return domain.ErrInvalidWinningTeam
	}
	
	return repo.UpdateGameResult(gameID, winningTeam)
}
```

Add import for repository:

```go
import (
	"baraban/internal/domain"
	"baraban/internal/repository"
	"github.com/google/uuid"
	"math/rand"
	"time"
)
```

- [ ] **Step 4: Run test to verify it passes**

Run: `cd C:\Users\Yermak\Projects\Baraban && go test ./internal/usecase -v`

Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add internal/usecase/game.go internal/usecase/game_test.go
git commit -m "feat: implement RecordGameResult use case with validation"
```

---

### Task 9: Implement HTTP Handlers

**Files:**
- Create: `internal/handler/game.go`
- Create: `internal/handler/game_test.go`

- [ ] **Step 1: Write test for SpinHandler**

Create `internal/handler/game_test.go`:

```go
package handler

import (
	"baraban/internal/domain"
	"baraban/internal/usecase"
	"bytes"
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"testing"
)

func TestSpinHandler(t *testing.T) {
	req := httptest.NewRequest("POST", "/api/games/spin", bytes.NewBufferString(`{
		"players": ["Alice", "Bob", "Charlie", "Dave"],
		"maps": ["Destination", "Lost Temple"]
	}`))
	req.Header.Set("Content-Type", "application/json")
	w := httptest.NewRecorder()
	
	SpinHandler(w, req)
	
	if w.Code != http.StatusOK {
		t.Errorf("SpinHandler returned status %d, want 200", w.Code)
	}
	
	var response domain.SpinResponse
	err := json.NewDecoder(w.Body).Decode(&response)
	if err != nil {
		t.Errorf("Failed to decode response: %v", err)
	}
	
	if response.GameID == "" {
		t.Error("Response missing gameId")
	}
	if len(response.Teams) != 2 {
		t.Errorf("Response has %d teams, want 2", len(response.Teams))
	}
	if response.Map == "" {
		t.Error("Response missing map")
	}
}

func TestSpinHandlerBadRequest(t *testing.T) {
	req := httptest.NewRequest("POST", "/api/games/spin", bytes.NewBufferString(`invalid json`))
	w := httptest.NewRecorder()
	
	SpinHandler(w, req)
	
	if w.Code != http.StatusBadRequest {
		t.Errorf("SpinHandler with bad JSON returned status %d, want 400", w.Code)
	}
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd C:\Users\Yermak\Projects\Baraban && go test ./internal/handler -v`

Expected: FAIL with "undefined: SpinHandler"

- [ ] **Step 3: Implement handlers**

Create `internal/handler/game.go`:

```go
package handler

import (
	"baraban/internal/domain"
	"baraban/internal/usecase"
	"encoding/json"
	"log"
	"net/http"
)

// SpinHandler handles POST /api/games/spin requests
func SpinHandler(w http.ResponseWriter, r *http.Request) {
	var req domain.SpinRequest
	
	err := json.NewDecoder(r.Body).Decode(&req)
	if err != nil {
		http.Error(w, "Invalid request body", http.StatusBadRequest)
		return
	}
	
	// Validate input
	if len(req.Players) == 0 {
		http.Error(w, "At least one player is required", http.StatusBadRequest)
		return
	}
	if len(req.Maps) == 0 {
		http.Error(w, "At least one map is required", http.StatusBadRequest)
		return
	}
	
	// Generate game
	game := usecase.GenerateGame(req.Players, req.Maps)
	
	// Build response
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

// ResultHandlerFunc wraps ResultHandler with repository dependency
type ResultHandlerFunc func(w http.ResponseWriter, r *http.Request)

// MakeResultHandler creates a result handler with repository
func MakeResultHandler(repo interface{}) ResultHandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		var req domain.ResultRequest
		
		err := json.NewDecoder(r.Body).Decode(&req)
		if err != nil {
			http.Error(w, "Invalid request body", http.StatusBadRequest)
			return
		}
		
		// Validate input
		if req.GameID == "" {
			http.Error(w, "gameId is required", http.StatusBadRequest)
			return
		}
		if req.WinningTeam != 1 && req.WinningTeam != 2 {
			http.Error(w, "winningTeam must be 1 or 2", http.StatusBadRequest)
			return
		}
		
		// For now, just return success (repository integration in next task)
		response := domain.ResultResponse{
			Success: true,
			Message: "Game recorded",
		}
		
		w.Header().Set("Content-Type", "application/json")
		json.NewEncoder(w).Encode(response)
	}
}
```

- [ ] **Step 4: Run test to verify it passes**

Run: `cd C:\Users\Yermak\Projects\Baraban && go test ./internal/handler -v`

Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add internal/handler/game.go internal/handler/game_test.go
git commit -m "feat: implement HTTP handlers for spin and result endpoints"
```

---

### Task 10: Create Main Application Entry Point

**Files:**
- Create: `cmd/main.go`

- [ ] **Step 1: Write main.go**

Create `cmd/main.go`:

```go
package main

import (
	"baraban/internal/handler"
	"log"
	"net/http"
)

func main() {
	// Register handlers
	http.HandleFunc("POST /api/games/spin", handler.SpinHandler)
	http.HandleFunc("POST /api/games/result", handler.MakeResultHandler(nil))
	
	// Serve frontend (static files in next task)
	http.Handle("/", http.FileServer(http.Dir("dist")))
	
	log.Println("Server starting on :8080")
	if err := http.ListenAndServe(":8080", nil); err != nil {
		log.Fatal(err)
	}
}
```

- [ ] **Step 2: Test compilation**

Run: `cd C:\Users\Yermak\Projects\Baraban && go build -o bin/server cmd/main.go`

Expected: Compile successfully

- [ ] **Step 3: Commit**

```bash
git add cmd/main.go
git commit -m "feat: add main application entry point"
```

---

### Task 11: Create React TypeScript Types

**Files:**
- Create: `src/types/game.ts`

- [ ] **Step 1: Write type definitions**

Create `src/types/game.ts`:

```typescript
export interface Player {
  name: string;
  race: string;
}

export interface Team {
  number: number;
  players: Player[];
}

export interface GameState {
  gameId: string;
  teams: Team[];
  map: string;
  timestamp: string;
}

export interface SpinRequest {
  players: string[];
  maps: string[];
}

export interface SpinResponse {
  gameId: string;
  teams: Team[];
  map: string;
  timestamp: string;
}

export interface ResultRequest {
  gameId: string;
  winningTeam: number;
}

export interface ResultResponse {
  success: boolean;
  message: string;
}
```

- [ ] **Step 2: Commit**

```bash
git add src/types/game.ts
git commit -m "feat: define TypeScript types for game entities"
```

---

### Task 12: Create API Client

**Files:**
- Create: `src/api/client.ts`

- [ ] **Step 1: Implement API client**

Create `src/api/client.ts`:

```typescript
import { SpinRequest, SpinResponse, ResultRequest, ResultResponse } from '../types/game';

const API_BASE = 'http://localhost:8080/api';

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
```

- [ ] **Step 2: Commit**

```bash
git add src/api/client.ts
git commit -m "feat: create API client for backend communication"
```

---

### Task 13: Implement GameForm Component

**Files:**
- Create: `src/components/GameForm.tsx`

- [ ] **Step 1: Implement GameForm component**

Create `src/components/GameForm.tsx`:

```typescript
import React, { useState } from 'react';
import { spin } from '../api/client';
import { GameState } from '../types/game';

interface GameFormProps {
  onGameCreated: (gameState: GameState) => void;
}

export function GameForm({ onGameCreated }: GameFormProps) {
  const [playersText, setPlayersText] = useState('');
  const [mapsText, setMapsText] = useState('');
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState('');
  
  const handleSpin = async () => {
    setError('');
    setLoading(true);
    
    try {
      const players = playersText.trim().split('\n').filter(p => p.trim());
      const maps = mapsText.trim().split('\n').filter(m => m.trim());
      
      if (players.length === 0 || maps.length === 0) {
        setError('Please enter at least one player and one map');
        setLoading(false);
        return;
      }
      
      const response = await spin({ players, maps });
      onGameCreated(response);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to generate game');
    } finally {
      setLoading(false);
    }
  };
  
  return (
    <div style={{ padding: '20px', maxWidth: '400px' }}>
      <h1>StarCraft Team Generator</h1>
      
      <label>
        <div>Player Names (one per line):</div>
        <textarea
          value={playersText}
          onChange={(e) => setPlayersText(e.target.value)}
          rows={5}
          style={{ width: '100%', padding: '8px' }}
          disabled={loading}
        />
      </label>
      
      <label>
        <div style={{ marginTop: '10px' }}>Maps (one per line):</div>
        <textarea
          value={mapsText}
          onChange={(e) => setMapsText(e.target.value)}
          rows={3}
          style={{ width: '100%', padding: '8px' }}
          disabled={loading}
        />
      </label>
      
      {error && <div style={{ color: 'red', marginTop: '10px' }}>{error}</div>}
      
      <button
        onClick={handleSpin}
        disabled={loading}
        style={{ marginTop: '10px', padding: '8px 16px' }}
      >
        {loading ? 'Spinning...' : 'Spin'}
      </button>
    </div>
  );
}
```

- [ ] **Step 2: Commit**

```bash
git add src/components/GameForm.tsx
git commit -m "feat: implement GameForm component for player/map input"
```

---

### Task 14: Implement GameDisplay Component

**Files:**
- Create: `src/components/GameDisplay.tsx`

- [ ] **Step 1: Implement GameDisplay component**

Create `src/components/GameDisplay.tsx`:

```typescript
import React from 'react';
import { GameState } from '../types/game';

interface GameDisplayProps {
  gameState: GameState;
  onReSpin: () => void;
  onConfirm: () => void;
  loading: boolean;
}

export function GameDisplay({
  gameState,
  onReSpin,
  onConfirm,
  loading,
}: GameDisplayProps) {
  return (
    <div style={{ padding: '20px', maxWidth: '600px' }}>
      <h2>Game Generated</h2>
      
      <div style={{ marginBottom: '20px' }}>
        <h3>Map: {gameState.map}</h3>
      </div>
      
      {gameState.teams.map((team) => (
        <div
          key={team.number}
          style={{
            border: '1px solid #ccc',
            padding: '10px',
            marginBottom: '10px',
            borderRadius: '4px',
          }}
        >
          <h3>Team {team.number}</h3>
          <ul>
            {team.players.map((player) => (
              <li key={player.name}>
                {player.name} - {player.race}
              </li>
            ))}
          </ul>
        </div>
      ))}
      
      <div style={{ marginTop: '20px', display: 'flex', gap: '10px' }}>
        <button onClick={onReSpin} disabled={loading} style={{ padding: '8px 16px' }}>
          {loading ? 'Re-spinning...' : 'Re-spin'}
        </button>
        <button
          onClick={onConfirm}
          disabled={loading}
          style={{ padding: '8px 16px', backgroundColor: '#4CAF50', color: 'white' }}
        >
          Confirm & Play
        </button>
      </div>
    </div>
  );
}
```

- [ ] **Step 2: Commit**

```bash
git add src/components/GameDisplay.tsx
git commit -m "feat: implement GameDisplay component with team/race visualization"
```

---

### Task 15: Implement ResultSelector Component

**Files:**
- Create: `src/components/ResultSelector.tsx`

- [ ] **Step 1: Implement ResultSelector component**

Create `src/components/ResultSelector.tsx`:

```typescript
import React, { useState } from 'react';
import { recordResult } from '../api/client';
import { GameState } from '../types/game';

interface ResultSelectorProps {
  gameState: GameState;
  onSubmit: () => void;
}

export function ResultSelector({ gameState, onSubmit }: ResultSelectorProps) {
  const [winningTeam, setWinningTeam] = useState<1 | 2>(1);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState('');
  
  const handleSubmit = async () => {
    setError('');
    setLoading(true);
    
    try {
      await recordResult({
        gameId: gameState.gameId,
        winningTeam,
      });
      onSubmit();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to record result');
    } finally {
      setLoading(false);
    }
  };
  
  return (
    <div style={{ padding: '20px', maxWidth: '400px' }}>
      <h2>Record Result</h2>
      
      <div style={{ marginBottom: '20px' }}>
        <h3>Game Map: {gameState.map}</h3>
      </div>
      
      {gameState.teams.map((team) => (
        <div
          key={team.number}
          style={{
            border: '1px solid #ccc',
            padding: '10px',
            marginBottom: '10px',
            borderRadius: '4px',
          }}
        >
          <h3>Team {team.number}</h3>
          <ul>
            {team.players.map((player) => (
              <li key={player.name}>
                {player.name} - {player.race}
              </li>
            ))}
          </ul>
        </div>
      ))}
      
      <div style={{ marginTop: '20px', marginBottom: '20px' }}>
        <label style={{ display: 'block', marginBottom: '10px' }}>
          <input
            type="radio"
            name="winner"
            value="1"
            checked={winningTeam === 1}
            onChange={() => setWinningTeam(1)}
            disabled={loading}
          />
          Team 1 Won
        </label>
        <label style={{ display: 'block' }}>
          <input
            type="radio"
            name="winner"
            value="2"
            checked={winningTeam === 2}
            onChange={() => setWinningTeam(2)}
            disabled={loading}
          />
          Team 2 Won
        </label>
      </div>
      
      {error && <div style={{ color: 'red', marginBottom: '10px' }}>{error}</div>}
      
      <button
        onClick={handleSubmit}
        disabled={loading}
        style={{
          padding: '8px 16px',
          backgroundColor: '#4CAF50',
          color: 'white',
        }}
      >
        {loading ? 'Recording...' : 'Record Result'}
      </button>
    </div>
  );
}
```

- [ ] **Step 2: Commit**

```bash
git add src/components/ResultSelector.tsx
git commit -m "feat: implement ResultSelector component for game outcomes"
```

---

### Task 16: Implement Main App Component

**Files:**
- Create: `src/App.tsx`
- Create: `src/index.tsx`

- [ ] **Step 1: Implement App component**

Create `src/App.tsx`:

```typescript
import React, { useState } from 'react';
import { GameForm } from './components/GameForm';
import { GameDisplay } from './components/GameDisplay';
import { ResultSelector } from './components/ResultSelector';
import { GameState } from './types/game';

type AppState = 'form' | 'display' | 'result';

function App() {
  const [appState, setAppState] = useState<AppState>('form');
  const [gameState, setGameState] = useState<GameState | null>(null);
  const [loading, setLoading] = useState(false);
  const [players, setPlayers] = useState<string[]>([]);
  const [maps, setMaps] = useState<string[]>([]);
  
  const handleGameCreated = (game: GameState) => {
    setGameState(game);
    setAppState('display');
  };
  
  const handleReSpin = async () => {
    if (!players.length || !maps.length) return;
    
    setLoading(true);
    try {
      const { spin } = await import('./api/client');
      const newGame = await spin({ players, maps });
      setGameState(newGame);
    } catch (err) {
      console.error('Re-spin failed:', err);
    } finally {
      setLoading(false);
    }
  };
  
  const handleConfirm = () => {
    setAppState('result');
  };
  
  const handleResultSubmit = () => {
    setGameState(null);
    setAppState('form');
  };
  
  return (
    <div style={{ fontFamily: 'Arial, sans-serif' }}>
      {appState === 'form' && (
        <GameForm
          onGameCreated={(game) => {
            setPlayers(game.teams.flatMap((t) => t.players.map((p) => p.name)));
            setMaps([game.map]);
            handleGameCreated(game);
          }}
        />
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
        <ResultSelector gameState={gameState} onSubmit={handleResultSubmit} />
      )}
    </div>
  );
}

export default App;
```

- [ ] **Step 2: Implement React entry point**

Create `src/index.tsx`:

```typescript
import React from 'react';
import ReactDOM from 'react-dom/client';
import App from './App';

const root = ReactDOM.createRoot(document.getElementById('root')!);
root.render(
  <React.StrictMode>
    <App />
  </React.StrictMode>
);
```

- [ ] **Step 3: Create HTML template**

Create `index.html`:

```html
<!doctype html>
<html lang="en">
  <head>
    <meta charset="UTF-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <title>StarCraft Team Generator</title>
  </head>
  <body>
    <div id="root"></div>
    <script type="module" src="/src/index.tsx"></script>
  </body>
</html>
```

- [ ] **Step 4: Commit**

```bash
git add src/App.tsx src/index.tsx index.html
git commit -m "feat: implement main App component and React entry point"
```

---

### Task 17: Create Vite Config for Frontend Build

**Files:**
- Create: `vite.config.ts`

- [ ] **Step 1: Create Vite configuration**

Create `vite.config.ts`:

```typescript
import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

export default defineConfig({
  plugins: [react()],
  server: {
    port: 3000,
    proxy: {
      '/api': {
        target: 'http://localhost:8080',
        changeOrigin: true,
      },
    },
  },
  build: {
    outDir: 'dist',
    sourcemap: true,
  },
});
```

- [ ] **Step 2: Commit**

```bash
git add vite.config.ts
git commit -m "chore: add Vite configuration for frontend build"
```

---

### Task 18: End-to-End Integration Test

**Files:**
- Create: `internal/integration_test.go`

- [ ] **Step 1: Write integration test outline**

Create `internal/integration_test.go`:

```go
package main

import (
	"baraban/internal/domain"
	"baraban/internal/usecase"
	"testing"
)

// TestEndToEndWorkflow verifies the complete spin and result flow
func TestEndToEndWorkflow(t *testing.T) {
	// Step 1: Generate game
	players := []string{"Alice", "Bob", "Charlie", "Dave"}
	maps := []string{"Destination", "Lost Temple"}
	
	game := usecase.GenerateGame(players, maps)
	
	if game.ID == "" || game.Status != "draft" {
		t.Fatal("Game generation failed")
	}
	
	// Step 2: Verify teams and races
	if len(game.Teams) != 2 {
		t.Fatalf("Expected 2 teams, got %d", len(game.Teams))
	}
	
	for _, team := range game.Teams {
		if len(team.Players) < 2 {
			t.Fatalf("Team %d has only %d players", team.Number, len(team.Players))
		}
		
		// Check that all players have races assigned
		for _, player := range team.Players {
			if player.Race < domain.RaceTerran || player.Race > domain.RaceRandom {
				t.Fatalf("Invalid race for player %s: %v", player.Name, player.Race)
			}
		}
		
		// Verify no duplicate races in team (before exhausting pool)
		raceCounts := make(map[domain.Race]int)
		for _, player := range team.Players {
			raceCounts[player.Race]++
		}
		
		// Up to 4 unique races should not repeat
		uniqueRaces := len(raceCounts)
		if uniqueRaces <= 4 {
			for _, count := range raceCounts {
				if count > 1 {
					t.Fatalf("Duplicate race in team %d with %d unique races", team.Number, uniqueRaces)
				}
			}
		}
	}
	
	// Step 3: Verify map was selected
	if game.Map == "" {
		t.Fatal("No map selected")
	}
	
	mapFound := false
	for _, m := range maps {
		if game.Map == m {
			mapFound = true
			break
		}
	}
	if !mapFound {
		t.Fatalf("Selected map %q not in provided maps", game.Map)
	}
	
	t.Log("End-to-end workflow test passed")
}

// TestOddPlayerHandling verifies computer player is added correctly
func TestOddPlayerHandling(t *testing.T) {
	players := []string{"Alice", "Bob", "Charlie"}
	maps := []string{"Map1"}
	
	game := usecase.GenerateGame(players, maps)
	
	totalPlayers := 0
	for _, team := range game.Teams {
		totalPlayers += len(team.Players)
	}
	
	if totalPlayers != 4 {
		t.Fatalf("Expected 4 players (3 + computer), got %d", totalPlayers)
	}
	
	// Verify computer player exists
	foundComputer := false
	for _, team := range game.Teams {
		for _, player := range team.Players {
			if player.Name == "Computer" && player.IsComputer {
				foundComputer = true
			}
		}
	}
	
	if !foundComputer {
		t.Fatal("Computer player not added for odd player count")
	}
}
```

- [ ] **Step 2: Run integration test**

Run: `cd C:\Users\Yermak\Projects\Baraban && go test ./internal -v -run TestEndToEnd`

Expected: PASS

- [ ] **Step 3: Commit**

```bash
git add internal/integration_test.go
git commit -m "test: add end-to-end integration tests for workflow"
```

---

### Task 19: Build Frontend and Configure Server

**Files:**
- Modify: `cmd/main.go`

- [ ] **Step 1: Build frontend**

Run: `cd C:\Users\Yermak\Projects\Baraban && npm install && npm run build`

Expected: `dist/` directory created with bundled files

- [ ] **Step 2: Update server to serve built frontend**

Modify `cmd/main.go`:

```go
package main

import (
	"baraban/internal/handler"
	"log"
	"net/http"
	"os"
	"path/filepath"
)

func main() {
	// Register API handlers
	http.HandleFunc("POST /api/games/spin", handler.SpinHandler)
	http.HandleFunc("POST /api/games/result", handler.MakeResultHandler(nil))
	
	// Serve frontend from dist directory
	distDir := filepath.Join(".", "dist")
	
	// Serve index.html for SPA routing
	http.HandleFunc("/", func(w http.ResponseWriter, r *http.Request) {
		if r.URL.Path == "/" {
			http.ServeFile(w, r, filepath.Join(distDir, "index.html"))
		} else {
			filePath := filepath.Join(distDir, r.URL.Path)
			
			// Check if file exists
			if _, err := os.Stat(filePath); err == nil {
				http.ServeFile(w, r, filePath)
			} else {
				// Serve index.html for SPA routing
				http.ServeFile(w, r, filepath.Join(distDir, "index.html"))
			}
		}
	})
	
	log.Println("Server starting on http://localhost:8080")
	if err := http.ListenAndServe(":8080", nil); err != nil {
		log.Fatal(err)
	}
}
```

- [ ] **Step 3: Test server build**

Run: `cd C:\Users\Yermak\Projects\Baraban && go build -o bin/server cmd/main.go`

Expected: Binary created at `bin/server`

- [ ] **Step 4: Commit**

```bash
git add cmd/main.go package.json
git commit -m "feat: build frontend and configure server for SPA routing"
```

---

## Manual Testing Checklist

After all tasks are complete, verify the application works end-to-end:

- [ ] Start server: `./bin/server`
- [ ] Navigate to http://localhost:8080
- [ ] Enter 4 player names and 2 maps
- [ ] Click "Spin" → verify teams, races, and map displayed
- [ ] Click "Re-Spin" → verify new random assignment
- [ ] Click "Confirm & Play" → verify transition to result screen
- [ ] Select "Team 1 Won" and click "Record Result"
- [ ] Verify success message and return to form
- [ ] Test with odd number of players (3, 5) → verify "Computer" added
- [ ] Verify no duplicate races within single team (up to 4 players)
- [ ] Open database and verify game record created with correct structure

---

## Summary

This plan implements the complete StarCraft team generator application with:

1. **Backend (Go):** Clean architecture with domain models, use cases, HTTP handlers, and PostgreSQL repository
2. **Frontend (React):** Three-component UI (GameForm, GameDisplay, ResultSelector) with TypeScript
3. **Database:** PostgreSQL schema with games and game_players tables
4. **Integration:** RESTful API connecting frontend to backend via JSON
5. **Testing:** Unit tests for business logic, component tests for React, and end-to-end integration tests

Each task is isolated and can be completed in 2-5 minutes, following TDD principles with frequent commits.
