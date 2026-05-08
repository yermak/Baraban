package handler

import (
	"baraban/internal/domain"
	"bytes"
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"testing"
)

func TestSpinHandler(t *testing.T) {
	req := httptest.NewRequest("POST", "/api/games/spin", bytes.NewBufferString(`{
		"players": ["Alice", "Bob", "Charlie", "Dave"],
		"maps": ["Lost Temple", "Destination"]
	}`))
	req.Header.Set("Content-Type", "application/json")
	w := httptest.NewRecorder()

	SpinHandler(w, req)

	if w.Code != http.StatusOK {
		t.Errorf("SpinHandler returned status %d, want 200", w.Code)
	}

	var response domain.SpinResponse
	err := json.NewDecoder(w.Body).Decode(&response)
	if err != nil {
		t.Errorf("Failed to decode response: %v", err)
	}

	if response.GameID == "" {
		t.Error("Response missing gameId")
	}
	if len(response.Teams) != 2 {
		t.Errorf("Response has %d teams, want 2", len(response.Teams))
	}
	if response.Map == "" {
		t.Error("Response missing map")
	}
}

func TestSpinHandlerBadRequest(t *testing.T) {
	req := httptest.NewRequest("POST", "/api/games/spin", bytes.NewBufferString(`invalid json`))
	w := httptest.NewRecorder()

	SpinHandler(w, req)

	if w.Code != http.StatusBadRequest {
		t.Errorf("SpinHandler with bad JSON returned status %d, want 400", w.Code)
	}
}

func TestSpinHandlerNoPlayers(t *testing.T) {
	req := httptest.NewRequest("POST", "/api/games/spin", bytes.NewBufferString(`{
		"players": [],
		"maps": ["Lost Temple"]
	}`))
	req.Header.Set("Content-Type", "application/json")
	w := httptest.NewRecorder()

	SpinHandler(w, req)

	if w.Code != http.StatusBadRequest {
		t.Errorf("SpinHandler with no players returned status %d, want 400", w.Code)
	}
}

func TestSpinHandlerNoMaps(t *testing.T) {
	req := httptest.NewRequest("POST", "/api/games/spin", bytes.NewBufferString(`{
		"players": ["Alice", "Bob"],
		"maps": []
	}`))
	req.Header.Set("Content-Type", "application/json")
	w := httptest.NewRecorder()

	SpinHandler(w, req)

	if w.Code != http.StatusBadRequest {
		t.Errorf("SpinHandler with no maps returned status %d, want 400", w.Code)
	}
}
