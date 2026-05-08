package domain

import "time"

// Race represents a playable race in StarCraft
type Race int

const (
	RaceTerran Race = iota
	RaceProtoss
	RaceZerg
	RaceRandom
)

// String returns the string representation of a Race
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

// AllRaces contains all valid races
var AllRaces = []Race{RaceTerran, RaceProtoss, RaceZerg, RaceRandom}

// Player represents a player in a StarCraft game
type Player struct {
	Name       string `json:"name"`
	Race       Race   `json:"race"`
	Team       int    `json:"team"`
	IsComputer bool   `json:"is_computer"`
}

// Team represents a team of players in a StarCraft game
type Team struct {
	Number  int      `json:"number"`
	Players []Player `json:"players"`
}

// GameStatus represents the status of a game
type GameStatus int

const (
	GameStatusPending GameStatus = iota
	GameStatusInProgress
	GameStatusCompleted
)

// String returns the string representation of a GameStatus
func (s GameStatus) String() string {
	switch s {
	case GameStatusPending:
		return "pending"
	case GameStatusInProgress:
		return "in_progress"
	case GameStatusCompleted:
		return "completed"
	default:
		return "unknown"
	}
}

// Game represents a StarCraft game
type Game struct {
	ID          string     `json:"id"`
	Status      GameStatus `json:"status"`
	Teams       []Team     `json:"teams"`
	Map         string     `json:"map"`
	WinningTeam *Team      `json:"winning_team,omitempty"`
	CreatedAt   time.Time  `json:"created_at"`
	CompletedAt *time.Time `json:"completed_at,omitempty"`
}

// SpinRequest represents a request to spin teams
type SpinRequest struct {
	PlayerCount int    `json:"player_count"`
	MapCount    int    `json:"map_count"`
	Map         string `json:"map,omitempty"`
}

// PlayerResponse represents a player in API responses
type PlayerResponse struct {
	Name       string `json:"name"`
	Race       string `json:"race"`
	Team       int    `json:"team"`
	IsComputer bool   `json:"is_computer"`
}

// TeamResponse represents a team in API responses
type TeamResponse struct {
	Number  int               `json:"number"`
	Players []PlayerResponse `json:"players"`
}

// SpinResponse represents the response from a spin request
type SpinResponse struct {
	GameID string          `json:"game_id"`
	Teams  []TeamResponse  `json:"teams"`
	Map    string          `json:"map"`
}

// ResultRequest represents a request to record game result
type ResultRequest struct {
	GameID       string `json:"game_id"`
	WinningTeam  int    `json:"winning_team"`
}

// ResultResponse represents the response from a result request
type ResultResponse struct {
	GameID string `json:"game_id"`
	Status string `json:"status"`
}
