package handler

import (
	"baraban/internal/domain"
	"baraban/internal/repository"
	"bytes"
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"testing"
)

// memRepo is an in-memory repository for handler tests.
type memRepo struct {
	created map[string]*domain.Game
	updated map[string]*int
}

func newMemRepo() *memRepo {
	return &memRepo{
		created: make(map[string]*domain.Game),
		updated: make(map[string]*int),
	}
}

func (m *memRepo) CreateGame(game *domain.Game) error {
	m.created[game.ID] = game
	return nil
}

func (m *memRepo) GetGame(id string) (*domain.Game, error) {
	g, ok := m.created[id]
	if !ok {
		return nil, domain.ErrGameNotFound
	}
	return g, nil
}

func (m *memRepo) UpdateGameResult(id string, winningTeam *int) error {
	if _, ok := m.created[id]; !ok {
		return domain.ErrGameNotFound
	}
	m.updated[id] = winningTeam
	return nil
}

func (m *memRepo) ListGames() ([]*domain.Game, error) {
	out := make([]*domain.Game, 0, len(m.created))
	for _, g := range m.created {
		out = append(out, g)
	}
	return out, nil
}

var _ repository.GameRepository = (*memRepo)(nil)

func TestMakeSpinHandlerPersists(t *testing.T) {
	repo := newMemRepo()
	h := MakeSpinHandler(repo)

	req := httptest.NewRequest("POST", "/api/games/spin", bytes.NewBufferString(`{
		"players": ["Alice","Bob","Charlie","Dave"],
		"maps": ["Lost Temple","Destination"]
	}`))
	req.Header.Set("Content-Type", "application/json")
	w := httptest.NewRecorder()

	h.ServeHTTP(w, req)

	if w.Code != http.StatusOK {
		t.Fatalf("status = %d, want 200", w.Code)
	}
	var resp domain.SpinResponse
	if err := json.NewDecoder(w.Body).Decode(&resp); err != nil {
		t.Fatalf("decode: %v", err)
	}
	if resp.GameID == "" {
		t.Error("response missing gameId")
	}
	if _, ok := repo.created[resp.GameID]; !ok {
		t.Errorf("repo missing created game %q", resp.GameID)
	}
}

func TestMakeSpinHandlerNoRepoStillWorks(t *testing.T) {
	h := MakeSpinHandler(nil)
	req := httptest.NewRequest("POST", "/api/games/spin", bytes.NewBufferString(`{
		"players": ["Alice","Bob"],
		"maps": ["Map1"]
	}`))
	req.Header.Set("Content-Type", "application/json")
	w := httptest.NewRecorder()

	h.ServeHTTP(w, req)

	if w.Code != http.StatusOK {
		t.Fatalf("status = %d, want 200", w.Code)
	}
}

func TestMakeSpinHandlerBadJSON(t *testing.T) {
	h := MakeSpinHandler(nil)
	req := httptest.NewRequest("POST", "/api/games/spin", bytes.NewBufferString(`bad`))
	w := httptest.NewRecorder()

	h.ServeHTTP(w, req)

	if w.Code != http.StatusBadRequest {
		t.Errorf("status = %d, want 400", w.Code)
	}
}

func TestMakeSpinHandlerNoPlayers(t *testing.T) {
	h := MakeSpinHandler(nil)
	req := httptest.NewRequest("POST", "/api/games/spin", bytes.NewBufferString(`{
		"players": [],
		"maps": ["Lost Temple"]
	}`))
	req.Header.Set("Content-Type", "application/json")
	w := httptest.NewRecorder()

	h.ServeHTTP(w, req)

	if w.Code != http.StatusBadRequest {
		t.Errorf("status = %d, want 400", w.Code)
	}
}

func TestMakeSpinHandlerNoMaps(t *testing.T) {
	h := MakeSpinHandler(nil)
	req := httptest.NewRequest("POST", "/api/games/spin", bytes.NewBufferString(`{
		"players": ["Alice","Bob"],
		"maps": []
	}`))
	req.Header.Set("Content-Type", "application/json")
	w := httptest.NewRecorder()

	h.ServeHTTP(w, req)

	if w.Code != http.StatusBadRequest {
		t.Errorf("status = %d, want 400", w.Code)
	}
}

func TestMakeResultHandlerSkipped(t *testing.T) {
	repo := newMemRepo()
	repo.created["game-1"] = &domain.Game{ID: "game-1"}
	h := MakeResultHandler(repo)

	req := httptest.NewRequest("POST", "/api/games/result", bytes.NewBufferString(`{
		"gameId": "game-1",
		"winningTeam": null
	}`))
	req.Header.Set("Content-Type", "application/json")
	w := httptest.NewRecorder()

	h.ServeHTTP(w, req)

	if w.Code != http.StatusOK {
		t.Fatalf("status = %d, want 200", w.Code)
	}
	got, ok := repo.updated["game-1"]
	if !ok {
		t.Fatal("repo did not record an update")
	}
	if got != nil {
		t.Errorf("winning team = %v, want nil for skipped game", *got)
	}
}

func TestMakeResultHandlerInvalidTeam(t *testing.T) {
	h := MakeResultHandler(newMemRepo())
	req := httptest.NewRequest("POST", "/api/games/result", bytes.NewBufferString(`{
		"gameId": "game-1",
		"winningTeam": 7
	}`))
	req.Header.Set("Content-Type", "application/json")
	w := httptest.NewRecorder()

	h.ServeHTTP(w, req)

	if w.Code != http.StatusBadRequest {
		t.Errorf("status = %d, want 400", w.Code)
	}
}

func TestMakeHistoryHandlerEmpty(t *testing.T) {
	h := MakeHistoryHandler(newMemRepo())
	req := httptest.NewRequest("GET", "/api/games", nil)
	w := httptest.NewRecorder()

	h.ServeHTTP(w, req)

	if w.Code != http.StatusOK {
		t.Fatalf("status = %d, want 200", w.Code)
	}
	var entries []domain.HistoryEntryResponse
	if err := json.NewDecoder(w.Body).Decode(&entries); err != nil {
		t.Fatalf("decode: %v", err)
	}
	if len(entries) != 0 {
		t.Errorf("entries len = %d, want 0", len(entries))
	}
}

func TestMakeHistoryHandlerWithGames(t *testing.T) {
	repo := newMemRepo()
	winner := 1
	repo.created["g1"] = &domain.Game{
		ID:     "g1",
		Status: domain.GameStatusCompleted,
		Map:    "Destination",
		Teams: []domain.Team{
			{Number: 1, Players: []domain.Player{{Name: "Alice", Race: domain.RaceTerran, Team: 1}}},
			{Number: 2, Players: []domain.Player{{Name: "Bob", Race: domain.RaceZerg, Team: 2}}},
		},
		WinningTeam: &domain.Team{Number: 1},
	}
	_ = winner

	h := MakeHistoryHandler(repo)
	req := httptest.NewRequest("GET", "/api/games", nil)
	w := httptest.NewRecorder()

	h.ServeHTTP(w, req)

	if w.Code != http.StatusOK {
		t.Fatalf("status = %d, want 200", w.Code)
	}
	var entries []domain.HistoryEntryResponse
	if err := json.NewDecoder(w.Body).Decode(&entries); err != nil {
		t.Fatalf("decode: %v", err)
	}
	if len(entries) != 1 {
		t.Fatalf("entries len = %d, want 1", len(entries))
	}
	e := entries[0]
	if e.GameID != "g1" {
		t.Errorf("gameId = %q, want g1", e.GameID)
	}
	if e.WinningTeam == nil || *e.WinningTeam != 1 {
		t.Errorf("winningTeam = %v, want 1", e.WinningTeam)
	}
	if e.Map != "Destination" {
		t.Errorf("map = %q, want Destination", e.Map)
	}
	if len(e.Teams) != 2 {
		t.Fatalf("teams len = %d, want 2", len(e.Teams))
	}
	if e.Teams[0].Players[0].Race != "Terran" {
		t.Errorf("team1 player race = %q, want Terran", e.Teams[0].Players[0].Race)
	}
}
