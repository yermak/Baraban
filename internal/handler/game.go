package handler

import (
	"baraban/internal/domain"
	"baraban/internal/usecase"
	"encoding/json"
	"fmt"
	"net/http"
)

// SpinHandler handles POST requests to /api/games/spin
// It parses the request, validates input, calls GenerateGame,
// and returns a JSON response with the generated game
func SpinHandler(w http.ResponseWriter, r *http.Request) {
	var req domain.SpinRequest

	err := json.NewDecoder(r.Body).Decode(&req)
	if err != nil {
		http.Error(w, "Invalid request body", http.StatusBadRequest)
		return
	}

	// Validate input
	if req.PlayerCount <= 0 {
		http.Error(w, "player_count must be greater than 0", http.StatusBadRequest)
		return
	}
	if req.MapCount <= 0 && req.Map == "" {
		http.Error(w, "Either map_count or map is required", http.StatusBadRequest)
		return
	}

	// Generate player names if not provided
	players := make([]string, req.PlayerCount)
	for i := 0; i < req.PlayerCount; i++ {
		players[i] = fmt.Sprintf("Player%d", i+1)
	}

	// Create maps slice
	var maps []string
	if req.Map != "" {
		maps = []string{req.Map}
	} else {
		// Generate default map names
		for i := 0; i < req.MapCount; i++ {
			maps = append(maps, fmt.Sprintf("Map%d", i+1))
		}
	}

	// Generate game
	game := usecase.GenerateGame(players, maps)

	// Build response
	response := domain.SpinResponse{
		GameID: game.ID,
		Map:    game.Map,
		Teams:  make([]domain.TeamResponse, 0, len(game.Teams)),
	}

	for _, team := range game.Teams {
		teamResp := domain.TeamResponse{
			Number:  team.Number,
			Players: make([]domain.PlayerResponse, 0, len(team.Players)),
		}
		for _, player := range team.Players {
			teamResp.Players = append(teamResp.Players, domain.PlayerResponse{
				Name:       player.Name,
				Race:       player.Race.String(),
				Team:       player.Team,
				IsComputer: player.IsComputer,
			})
		}
		response.Teams = append(response.Teams, teamResp)
	}

	w.Header().Set("Content-Type", "application/json")
	json.NewEncoder(w).Encode(response)
}

// ResultHandlerFunc is a function type for handling result requests
type ResultHandlerFunc func(w http.ResponseWriter, r *http.Request)

// MakeResultHandler creates a result handler function with repository dependency
func MakeResultHandler(repo interface{}) ResultHandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		var req domain.ResultRequest

		err := json.NewDecoder(r.Body).Decode(&req)
		if err != nil {
			http.Error(w, "Invalid request body", http.StatusBadRequest)
			return
		}

		// Validate input
		if req.GameID == "" {
			http.Error(w, "game_id is required", http.StatusBadRequest)
			return
		}
		if req.WinningTeam != 1 && req.WinningTeam != 2 {
			http.Error(w, "winning_team must be 1 or 2", http.StatusBadRequest)
			return
		}

		// For now, just return success (repository integration in next task)
		response := domain.ResultResponse{
			GameID: req.GameID,
			Status: "completed",
		}

		w.Header().Set("Content-Type", "application/json")
		json.NewEncoder(w).Encode(response)
	}
}
