package usecase

import (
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
	totalPlayers := len(teams[0].Players) + len(teams[1].Players)
	if totalPlayers != 4 {
		t.Errorf("Total players = %d, want 4 (3 + computer)", totalPlayers)
	}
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
