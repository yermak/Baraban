package usecase

import (
	"math/rand"

	"baraban/internal/domain"
)

// DistributeTeams distributes players into 2 balanced teams.
// If the player count is odd, a "Computer" player is added to balance the teams.
// Players are randomly shuffled before being split into teams.
func DistributeTeams(playerNames []string) []domain.Team {
	// Copy input slice to avoid modifying the original
	playerList := make([]string, len(playerNames))
	copy(playerList, playerNames)

	// Check if player count is odd and add "Computer" if needed
	if len(playerList)%2 == 1 {
		playerList = append(playerList, "Computer")
	}

	// Randomly shuffle players
	rand.Shuffle(len(playerList), func(i, j int) {
		playerList[i], playerList[j] = playerList[j], playerList[i]
	})

	// Split at midpoint
	mid := len(playerList) / 2

	// Create teams
	teams := make([]domain.Team, 2)

	// Team 1
	teams[0].Number = 1
	teams[0].Players = make([]domain.Player, mid)
	for i := 0; i < mid; i++ {
		isComputer := playerList[i] == "Computer"
		teams[0].Players[i] = domain.Player{
			Name:       playerList[i],
			Team:       1,
			IsComputer: isComputer,
			Race:       domain.RaceRandom,
		}
	}

	// Team 2
	teams[1].Number = 2
	teams[1].Players = make([]domain.Player, mid)
	for i := 0; i < mid; i++ {
		isComputer := playerList[mid+i] == "Computer"
		teams[1].Players[i] = domain.Player{
			Name:       playerList[mid+i],
			Team:       2,
			IsComputer: isComputer,
			Race:       domain.RaceRandom,
		}
	}

	return teams
}
