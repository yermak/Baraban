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
	playerList := make([]string, len(playerNames))
	copy(playerList, playerNames)

	if len(playerList)%2 == 1 {
		playerList = append(playerList, "Computer")
	}

	rand.Shuffle(len(playerList), func(i, j int) {
		playerList[i], playerList[j] = playerList[j], playerList[i]
	})

	mid := len(playerList) / 2
	teams := make([]domain.Team, 2)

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

	rand.Shuffle(len(racePool), func(i, j int) {
		racePool[i], racePool[j] = racePool[j], racePool[i]
	})

	poolIndex := 0
	for i := 0; i < teamSize; i++ {
		if poolIndex < len(racePool) {
			races[i] = racePool[poolIndex]
			poolIndex++
		} else {
			races[i] = domain.AllRaces[rand.Intn(len(domain.AllRaces))]
		}
	}

	return races
}

// generateOnce produces one random game without any repeat-avoidance check.
func generateOnce(players []string, maps []string) *domain.Game {
	gameID := uuid.New().String()
	teams := DistributeTeams(players)

	for i := range teams {
		races := AssignRaces(len(teams[i].Players))
		for j := range teams[i].Players {
			teams[i].Players[j].Race = races[j]
		}
	}

	selectedMap := maps[rand.Intn(len(maps))]

	return &domain.Game{
		ID:        gameID,
		Status:    domain.GameStatusDraft,
		Teams:     teams,
		Map:       selectedMap,
		CreatedAt: time.Now(),
	}
}

// GenerateGame orchestrates all randomization and guarantees the resulting team
// composition differs from previousTeams (if provided). With ≤ 2 players only one
// partition exists so dedup is skipped. Otherwise retries up to 50 times and falls
// back to the last attempt rather than generating an extra game on exhaustion.
func GenerateGame(players []string, maps []string, previousTeams [][]string) *domain.Game {
	if len(players) <= 2 {
		return generateOnce(players, maps)
	}
	const maxAttempts = 50
	var last *domain.Game
	for i := 0; i < maxAttempts; i++ {
		last = generateOnce(players, maps)
		if !sameTeamComposition(last.Teams, previousTeams) {
			return last
		}
	}
	return last
}

// sameTeamComposition returns true when the teams produce the same player partition
// as previousTeams, considering both straight and swapped ordering.
func sameTeamComposition(teams []domain.Team, previousTeams [][]string) bool {
	if len(previousTeams) < 2 || len(teams) < 2 {
		return false
	}

	curr0 := playerNameSet(teams[0].Players)
	curr1 := playerNameSet(teams[1].Players)
	prev0 := stringSet(previousTeams[0])
	prev1 := stringSet(previousTeams[1])

	return (setsEqual(curr0, prev0) && setsEqual(curr1, prev1)) ||
		(setsEqual(curr0, prev1) && setsEqual(curr1, prev0))
}

func playerNameSet(players []domain.Player) map[string]struct{} {
	s := make(map[string]struct{}, len(players))
	for _, p := range players {
		s[p.Name] = struct{}{}
	}
	return s
}

func stringSet(names []string) map[string]struct{} {
	s := make(map[string]struct{}, len(names))
	for _, n := range names {
		s[n] = struct{}{}
	}
	return s
}

func setsEqual(a, b map[string]struct{}) bool {
	if len(a) != len(b) {
		return false
	}
	for k := range a {
		if _, ok := b[k]; !ok {
			return false
		}
	}
	return true
}

// RecordGameResult records the outcome of a game. winningTeam may be 1, 2,
// or nil (skipped). The game is marked completed in all valid cases.
func RecordGameResult(repo repository.GameRepository, gameID string, winningTeam *int) error {
	if winningTeam != nil && *winningTeam != 1 && *winningTeam != 2 {
		return domain.ErrInvalidWinningTeam
	}
	return repo.UpdateGameResult(gameID, winningTeam)
}
