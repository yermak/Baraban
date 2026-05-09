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

	game := usecase.GenerateGame(players, maps, nil)

	if game.ID == "" || game.Status != domain.GameStatusDraft {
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

	game := usecase.GenerateGame(players, maps, nil)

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
