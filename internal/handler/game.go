package handler

import (
	"baraban/internal/domain"
	"baraban/internal/repository"
	"baraban/internal/usecase"
	"encoding/json"
	"net/http"
)

// MakeSpinHandler creates a spin handler that persists generated games.
// If repo is nil the handler still responds successfully but does not persist.
func MakeSpinHandler(repo repository.GameRepository) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		var req domain.SpinRequest

		if err := json.NewDecoder(r.Body).Decode(&req); err != nil {
			http.Error(w, "Invalid request body", http.StatusBadRequest)
			return
		}

		if len(req.Players) == 0 {
			http.Error(w, "At least one player is required", http.StatusBadRequest)
			return
		}
		if len(req.Maps) == 0 {
			http.Error(w, "At least one map is required", http.StatusBadRequest)
			return
		}

		game := usecase.GenerateGame(req.Players, req.Maps, req.PreviousTeams)

		if repo != nil {
			if err := repo.CreateGame(game); err != nil {
				http.Error(w, err.Error(), http.StatusInternalServerError)
				return
			}
		}

		response := domain.SpinResponse{
			GameID:    game.ID,
			Timestamp: game.CreatedAt.Format("2006-01-02T15:04:05Z"),
			Map:       game.Map,
		}

		for _, team := range game.Teams {
			teamResp := domain.TeamResponse{Number: team.Number}
			for _, player := range team.Players {
				teamResp.Players = append(teamResp.Players, domain.PlayerResponse{
					Name: player.Name,
					Race: player.Race.String(),
				})
			}
			response.Teams = append(response.Teams, teamResp)
		}

		w.Header().Set("Content-Type", "application/json")
		json.NewEncoder(w).Encode(response)
	}
}

// MakeHistoryHandler serves GET /api/games — full game history, newest first.
func MakeHistoryHandler(repo repository.GameRepository) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		games, err := repo.ListGames()
		if err != nil {
			http.Error(w, err.Error(), http.StatusInternalServerError)
			return
		}

		entries := make([]domain.HistoryEntryResponse, 0, len(games))
		for _, g := range games {
			teams := make([]domain.TeamResponse, 0, len(g.Teams))
			for _, team := range g.Teams {
				tr := domain.TeamResponse{Number: team.Number}
				for _, p := range team.Players {
					tr.Players = append(tr.Players, domain.PlayerResponse{
						Name: p.Name,
						Race: p.Race.String(),
					})
				}
				teams = append(teams, tr)
			}

			var winner *int
			if g.WinningTeam != nil {
				n := g.WinningTeam.Number
				winner = &n
			}

			entries = append(entries, domain.HistoryEntryResponse{
				GameID:      g.ID,
				Map:         g.Map,
				Date:        g.CreatedAt.UTC().Format("2006-01-02T15:04:05Z"),
				Teams:       teams,
				WinningTeam: winner,
			})
		}

		w.Header().Set("Content-Type", "application/json")
		json.NewEncoder(w).Encode(entries)
	}
}

// MakeResultHandler creates a result handler with repository dependency.
// req.WinningTeam may be 1, 2, or null (skipped).
func MakeResultHandler(repo repository.GameRepository) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		var req domain.ResultRequest

		if err := json.NewDecoder(r.Body).Decode(&req); err != nil {
			http.Error(w, "Invalid request body", http.StatusBadRequest)
			return
		}

		if req.GameID == "" {
			http.Error(w, "gameId is required", http.StatusBadRequest)
			return
		}
		if req.WinningTeam != nil && *req.WinningTeam != 1 && *req.WinningTeam != 2 {
			http.Error(w, "winningTeam must be 1, 2, or null", http.StatusBadRequest)
			return
		}

		if repo != nil {
			if err := usecase.RecordGameResult(repo, req.GameID, req.WinningTeam); err != nil {
				http.Error(w, err.Error(), http.StatusInternalServerError)
				return
			}
		}

		response := domain.ResultResponse{Success: true, Message: "Game recorded"}
		w.Header().Set("Content-Type", "application/json")
		json.NewEncoder(w).Encode(response)
	}
}
