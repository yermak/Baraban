# StarCraft Brood War Team Generator - Design Specification

**Date:** 2026-05-08  
**Project:** Baraban  
**Status:** Approved

---

## Overview

A web application for generating random teams, race assignments, and map selections for StarCraft: Brood War games. The app enables users to input a list of player names and maps, generate a randomized game state with balanced teams and unique race assignments, and record game results for future statistical analysis.

**Core Features (MVP):**
- Input player names and maps via text areas
- Generate random team distribution, race assignments, and map selection server-side
- Display generated game state and allow re-spinning before confirmation
- Record game results (winning team) linked to player race assignments
- Persist all data to PostgreSQL

---

## Architecture

### Technology Stack
- **Backend:** Go with clean architecture (handlers → use cases → domain/repositories)
- **Frontend:** React with TypeScript, component-driven design
- **Database:** PostgreSQL (file-based for simplicity)
- **API:** RESTful JSON endpoints

### High-Level System Flow

```
User Input (Players, Maps)
    ↓
POST /api/games/spin → Go Backend
    ↓
Backend: Randomize teams, races, map → Store draft game
    ↓
Frontend: Display game state
    ↓
User: Re-spin (loop) or Confirm & Play
    ↓
User: Select winning team
    ↓
POST /api/games/result → Backend marks game completed
    ↓
Database: Game finalized with result
```

### Clean Architecture Layers

**Handlers (HTTP Layer):**
- Parse incoming requests
- Call appropriate use cases
- Return JSON responses
- Examples: `GameSpinHandler`, `GameResultHandler`

**Use Cases (Business Logic):**
- `GenerateGame(players, maps)` → orchestrates team distribution, race assignment, map selection
- `RecordGameResult(gameId, winningTeam)` → marks game completed
- `DistributeTeams(players)` → balances teams, handles odd numbers with computer player
- `AssignRaces(teamSize)` → assigns races without repeats within team, repeats allowed after exhausting 4

**Domain (Entities):**
- `Player` (name, race, team number)
- `Game` (id, status, teams, map, timestamps)
- `Team` (number, players)
- `Race` (enum: Terran, Protoss, Zerg, Random)

**Repositories (Data Access):**
- `GameRepository` (Create, Read, Update operations)

---

## Backend API

### Endpoints

#### POST `/api/games/spin`
Generate a new game state with randomized teams, races, and map.

**Request:**
```json
{
  "players": ["Alice", "Bob", "Charlie", "Dave"],
  "maps": ["Destination", "Lost Temple", "Ashworld"]
}
```

**Response:**
```json
{
  "gameId": "uuid-here",
  "teams": [
    {
      "number": 1,
      "players": [
        { "name": "Alice", "race": "Terran" },
        { "name": "Bob", "race": "Protoss" }
      ]
    },
    {
      "number": 2,
      "players": [
        { "name": "Charlie", "race": "Zerg" },
        { "name": "Dave", "race": "Random" }
      ]
    }
  ],
  "map": "Lost Temple",
  "timestamp": "2026-05-08T10:30:00Z"
}
```

**Logic:**
1. If player count is odd, add "Computer" to the list
2. Distribute players into 2 teams as evenly as possible
3. Assign races to each player: no repeats within a team; after exhausting Terran, Protoss, Zerg, and Random, repeats are allowed
4. Select a random map from the provided list
5. Create a draft game record in the database
6. Return the game state

---

#### POST `/api/games/result`
Record the winner of a game and finalize it.

**Request:**
```json
{
  "gameId": "uuid-here",
  "winningTeam": 1
}
```

**Response:**
```json
{
  "success": true,
  "message": "Game recorded"
}
```

**Logic:**
1. Fetch the draft game by ID
2. Update status to 'completed', set `winning_team`, set `completed_at`
3. Return success or error

---

#### GET `/api/games` (Future)
Retrieve all completed games. Not required for MVP but defined for extensibility.

**Response:** Array of game objects with full details.

---

## Frontend Components

### Component Hierarchy
```
App
├── GameForm
├── GameDisplay
└── ResultSelector
```

### GameForm
**Purpose:** Capture player names and maps from user input.

**Props:** None (uses local state)

**State:**
- `players` (string[]) — array of player names
- `maps` (string[]) — array of map names
- `loading` (boolean) — while spin request is in flight

**Rendering:**
- Text area labeled "Player Names (one per line)"
- Text area labeled "Maps (one per line)"
- "Spin" button

**Behavior:**
- On "Spin" click: POST to `/api/games/spin` with `{ players, maps }`
- On success: Pass game state to GameDisplay and show it
- On error: Show error message

---

### GameDisplay
**Purpose:** Show the generated game state and allow re-spinning or confirmation.

**Props:**
- `gameState` (object) — returned from spin endpoint
- `onReSpin` (function) — re-call spin with same inputs
- `onConfirm` (function) — move to ResultSelector

**Rendering:**
- "Team 1" with players and their assigned races
- "Team 2" with players and their assigned races
- "Map: [map name]"
- "Re-Spin" button
- "Confirm & Play" button

**Behavior:**
- Displays current game state
- "Re-Spin" calls `onReSpin()` to fetch a new game state from backend
- "Confirm & Play" calls `onConfirm()` to transition to ResultSelector

---

### ResultSelector
**Purpose:** Allow user to select the winning team and record the result.

**Props:**
- `gameState` (object) — the confirmed game from GameDisplay
- `onSubmit` (function) — called after result is recorded

**Rendering:**
- Display both teams with races (read-only, matching the confirmed game)
- Radio buttons: "Team 1 Won" and "Team 2 Won"
- "Record Result" button

**Behavior:**
- On "Record Result" click: POST to `/api/games/result` with `{ gameId, winningTeam }`
- On success: Show confirmation message, call `onSubmit()` to reset and return to GameForm
- On error: Show error message

---

### State Management
- Use React hooks (`useState`, `useCallback`)
- Pass game state as props between components
- No Redux/Zustand needed for MVP simplicity

---

## Database Schema

### games Table
```sql
CREATE TABLE games (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  status VARCHAR(20) NOT NULL DEFAULT 'draft', -- 'draft' | 'completed'
  winning_team INT CHECK (winning_team IN (1, 2) OR winning_team IS NULL),
  map_name VARCHAR(255) NOT NULL,
  created_at TIMESTAMP NOT NULL DEFAULT NOW(),
  completed_at TIMESTAMP
);
```

### game_players Table
```sql
CREATE TABLE game_players (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  game_id UUID NOT NULL REFERENCES games(id) ON DELETE CASCADE,
  team_number INT NOT NULL CHECK (team_number IN (1, 2)),
  player_name VARCHAR(255) NOT NULL,
  race VARCHAR(20) NOT NULL, -- 'Terran' | 'Protoss' | 'Zerg' | 'Random'
  is_computer BOOLEAN NOT NULL DEFAULT FALSE,
  UNIQUE (game_id, team_number, player_name)
);
```

### Rationale
- **games** tracks overall game metadata and final result
- **game_players** normalizes player-per-game data; allows querying player history and race statistics
- `status` enum handles draft vs. completed states
- `is_computer` flag identifies auto-generated players for odd team counts
- `created_at` and `completed_at` provide audit trail

---

## Data Flow & Workflows

### Workflow 1: Spin & Re-spin
1. User enters player names (one per line) and maps (one per line) in GameForm
2. Clicks "Spin"
3. Frontend POSTs to `/api/games/spin`
4. Backend:
   - If player count is odd, appends "Computer" to players
   - Distributes players into 2 balanced teams
   - Assigns races per team (no repeats within team; repeats allowed after all 4 are used)
   - Randomly selects one map
   - Creates draft game record in database
   - Returns game state JSON
5. Frontend displays GameDisplay with teams, races, and map
6. User can:
   - Click "Re-Spin" → fetches a new game state (loop back to step 3)
   - Click "Confirm & Play" → transitions to ResultSelector

### Workflow 2: Recording Result
1. User in ResultSelector sees the confirmed game state (teams, races, map)
2. Selects "Team 1 Won" or "Team 2 Won" via radio buttons
3. Clicks "Record Result"
4. Frontend POSTs to `/api/games/result`
5. Backend:
   - Fetches draft game by ID
   - Updates `status='completed'`, `winning_team=1/2`, `completed_at=NOW()`
   - Returns success
6. Frontend shows success message and resets to empty GameForm

### Edge Cases & Handling

**Odd Number of Players:**
- Backend automatically appends "Computer" to the player list before distribution
- "Computer" is marked with `is_computer=true` in database
- Appears as a normal player in team assignment

**Race Assignment with Limited Unique Races:**
- Races are [Terran, Protoss, Zerg, Random] (4 total)
- Within a team, no race is assigned twice until all 4 have been used
- After exhausting all 4, the pool resets and repeats are allowed
- Example: 6-player team gets [Terran, Protoss, Zerg, Random, Terran, Protoss]

**Re-spinning:**
- Each spin creates a new draft game record (or updates the previous draft if desired)
- Old draft records can be cleaned up periodically (or marked as superseded)
- Confirmed games are never modified

**Concurrent Plays:**
- Each game is independent; multiple users or sessions can run simultaneously
- No shared state or locking required at MVP stage

---

## Testing Strategy (Outline)

**Backend Unit Tests:**
- `DistributeTeams()` with even and odd player counts
- `AssignRaces()` with various team sizes
- Database CRUD operations via repositories

**Integration Tests:**
- Full `/api/games/spin` endpoint with database
- Full `/api/games/result` endpoint with database

**Frontend Component Tests:**
- GameForm input and submit behavior
- GameDisplay rendering and re-spin logic
- ResultSelector radio selection and submit

**Manual Testing:**
- End-to-end workflow: input players → spin → re-spin → confirm → record result
- Odd player count handling
- Race uniqueness within teams
- Database verification of saved games

---

## Future Enhancements (Out of Scope for MVP)

1. **Stats Display:** Query completed games, show per-player win rates and race statistics
2. **Player History:** Track individual players across games
3. **Elo/Ranking:** Calculate player skill ratings based on game outcomes
4. **Tournament Mode:** Support multiple games in a session with cumulative stats
5. **UI Polish:** Themes, animations, visual improvements
6. **Admin Panel:** View all games, delete/modify results

---

## Assumptions & Constraints

- **Single Session:** MVP does not support user accounts; all games are anonymous and stored globally
- **PostgreSQL:** File-based PostgreSQL for simplicity; can migrate to networked DB later
- **Race Uniqueness:** Enforced in application logic, not database constraints (more flexible)
- **Computer Player:** Always named "Computer"; not customizable in MVP
- **Map Selection:** Always random; user cannot choose a specific map in MVP
- **No History UI:** Games are stored but not displayed in MVP; stats feature deferred

---

## Deliverables

1. Go backend with handlers, use cases, domain models, and repositories
2. React frontend with GameForm, GameDisplay, and ResultSelector components
3. PostgreSQL schema with games and game_players tables
4. Integration between frontend and backend via RESTful API
5. End-to-end workflow: spin → re-spin → confirm → record result
