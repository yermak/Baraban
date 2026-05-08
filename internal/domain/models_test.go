package domain

import (
	"testing"
	"time"
)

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

func TestPlayerCreation(t *testing.T) {
	player := Player{
		Name:       "Artanis",
		Race:       RaceProtoss,
		Team:       1,
		IsComputer: false,
	}
	if player.Name != "Artanis" {
		t.Errorf("Player.Name = %v, want %v", player.Name, "Artanis")
	}
	if player.Race != RaceProtoss {
		t.Errorf("Player.Race = %v, want %v", player.Race, RaceProtoss)
	}
	if player.Team != 1 {
		t.Errorf("Player.Team = %v, want %v", player.Team, 1)
	}
	if player.IsComputer != false {
		t.Errorf("Player.IsComputer = %v, want %v", player.IsComputer, false)
	}
}

func TestTeamCreation(t *testing.T) {
	players := []Player{
		{Name: "Player1", Race: RaceTerran, Team: 1, IsComputer: false},
		{Name: "Player2", Race: RaceProtoss, Team: 1, IsComputer: false},
	}
	team := Team{
		Number:  1,
		Players: players,
	}
	if team.Number != 1 {
		t.Errorf("Team.Number = %v, want %v", team.Number, 1)
	}
	if len(team.Players) != 2 {
		t.Errorf("Team.Players length = %d, want 2", len(team.Players))
	}
}

func TestGameCreation(t *testing.T) {
	now := time.Now()
	teams := []Team{
		{
			Number: 1,
			Players: []Player{
				{Name: "Player1", Race: RaceTerran, Team: 1, IsComputer: false},
			},
		},
		{
			Number: 2,
			Players: []Player{
				{Name: "Player2", Race: RaceProtoss, Team: 2, IsComputer: false},
			},
		},
	}

	game := Game{
		ID:           "game-1",
		Status:       GameStatusPending,
		Teams:        teams,
		Map:          "Lost Temple",
		WinningTeam:  nil,
		CreatedAt:    now,
		CompletedAt:  nil,
	}

	if game.ID != "game-1" {
		t.Errorf("Game.ID = %v, want %v", game.ID, "game-1")
	}
	if game.Status != GameStatusPending {
		t.Errorf("Game.Status = %v, want %v", game.Status, GameStatusPending)
	}
	if len(game.Teams) != 2 {
		t.Errorf("Game.Teams length = %d, want 2", len(game.Teams))
	}
	if game.Map != "Lost Temple" {
		t.Errorf("Game.Map = %v, want %v", game.Map, "Lost Temple")
	}
	if game.WinningTeam != nil {
		t.Errorf("Game.WinningTeam = %v, want nil", game.WinningTeam)
	}
	if game.CreatedAt != now {
		t.Errorf("Game.CreatedAt = %v, want %v", game.CreatedAt, now)
	}
	if game.CompletedAt != nil {
		t.Errorf("Game.CompletedAt = %v, want nil", game.CompletedAt)
	}
}

func TestGameStatusString(t *testing.T) {
	tests := []struct {
		status GameStatus
		want   string
	}{
		{GameStatusPending, "pending"},
		{GameStatusInProgress, "in_progress"},
		{GameStatusCompleted, "completed"},
	}
	for _, tt := range tests {
		if got := tt.status.String(); got != tt.want {
			t.Errorf("GameStatus.String() = %v, want %v", got, tt.want)
		}
	}
}
