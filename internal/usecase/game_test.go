package usecase

import (
	"testing"

	"baraban/internal/domain"
)

// mockGameRepository implements repository.GameRepository for testing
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

func (m *mockGameRepository) ListGames() ([]*domain.Game, error) {
	games := make([]*domain.Game, 0, len(m.games))
	for _, g := range m.games {
		games = append(games, g)
	}
	return games, nil
}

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

func TestAssignRacesNoRepeats(t *testing.T) {
	teamSize := 4
	races := AssignRaces(teamSize)

	if len(races) != 4 {
		t.Errorf("AssignRaces(%d) returned %d races, want 4", teamSize, len(races))
	}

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

func TestGenerateGame(t *testing.T) {
	players := []string{"Alice", "Bob", "Charlie", "Dave"}
	maps := []string{"Destination", "Lost Temple"}

	game := GenerateGame(players, maps, nil)

	if game.ID == "" {
		t.Error("GenerateGame() returned game with empty ID")
	}
	if game.Status != domain.GameStatusDraft {
		t.Errorf("Game status = %v, want %v", game.Status, domain.GameStatusDraft)
	}
	if game.Map == "" {
		t.Error("GenerateGame() returned game with empty map")
	}
	if len(game.Teams) != 2 {
		t.Errorf("Game has %d teams, want 2", len(game.Teams))
	}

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

	game := GenerateGame(players, maps, nil)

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
