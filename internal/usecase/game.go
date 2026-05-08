package usecase

import (
	"math/rand"
	"time"

	"baraban/internal/domain"
	"baraban/internal/repository"
	"github.com/google/uuid"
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

// AssignRaces assigns races to players with the constraint that the first 4 assignments
// use each unique race exactly once (in shuffled order), and after all 4 are used,
// repeats are allowed randomly.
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

// GenerateGame orchestrates all randomization into one function that generates
// a complete game with teams, assigned races, and a randomly selected map.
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
		Status:    domain.GameStatusPending,
		Teams:     teams,
		Map:       selectedMap,
		CreatedAt: time.Now(),
	}

	return game
}

// RecordGameResult validates and records the result of a game with the winning team.
// It validates that the winning team is either 1 or 2, then updates the game status.
func RecordGameResult(repo repository.GameRepository, gameID string, winningTeam int) error {
	if winningTeam != 1 && winningTeam != 2 {
		return domain.ErrInvalidWinningTeam
	}

	return repo.UpdateGameResult(gameID, winningTeam)
}
