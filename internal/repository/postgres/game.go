package postgres

import (
	"baraban/internal/domain"
	"database/sql"
	"time"
)

type GameRepository struct {
	db *sql.DB
}

func NewGameRepository(db *sql.DB) *GameRepository {
	return &GameRepository{db: db}
}

func (r *GameRepository) CreateGame(game *domain.Game) error {
	tx, err := r.db.Begin()
	if err != nil {
		return err
	}
	defer tx.Rollback()

	// Insert game
	_, err = tx.Exec(
		`INSERT INTO games (id, status, map_name, created_at) VALUES ($1, $2, $3, $4)`,
		game.ID, game.Status.String(), game.Map, game.CreatedAt,
	)
	if err != nil {
		return err
	}

	// Insert game_players
	for _, team := range game.Teams {
		for _, player := range team.Players {
			_, err = tx.Exec(
				`INSERT INTO game_players (game_id, team_number, player_name, race, is_computer) VALUES ($1, $2, $3, $4, $5)`,
				game.ID, team.Number, player.Name, player.Race.String(), player.IsComputer,
			)
			if err != nil {
				return err
			}
		}
	}

	return tx.Commit()
}

func (r *GameRepository) GetGame(gameID string) (*domain.Game, error) {
	game := &domain.Game{
		Teams: make([]domain.Team, 0),
	}

	var status string
	var winningTeam sql.NullInt32

	err := r.db.QueryRow(
		`SELECT id, status, map_name, created_at, completed_at, winning_team FROM games WHERE id = $1`,
		gameID,
	).Scan(&game.ID, &status, &game.Map, &game.CreatedAt, &game.CompletedAt, &winningTeam)

	if err != nil {
		return nil, err
	}

	game.Status = parseGameStatus(status)

	// Fetch players
	rows, err := r.db.Query(
		`SELECT team_number, player_name, race, is_computer FROM game_players WHERE game_id = $1 ORDER BY team_number`,
		gameID,
	)
	if err != nil {
		return nil, err
	}
	defer rows.Close()

	teams := make(map[int]*domain.Team)

	for rows.Next() {
		var teamNum int
		var playerName, raceStr string
		var isComputer bool

		err := rows.Scan(&teamNum, &playerName, &raceStr, &isComputer)
		if err != nil {
			return nil, err
		}

		if teams[teamNum] == nil {
			teams[teamNum] = &domain.Team{Number: teamNum, Players: make([]domain.Player, 0)}
		}

		race := parseRace(raceStr)
		teams[teamNum].Players = append(teams[teamNum].Players, domain.Player{
			Name:       playerName,
			Race:       race,
			Team:       teamNum,
			IsComputer: isComputer,
		})
	}

	for i := 1; i <= 2; i++ {
		if team, ok := teams[i]; ok {
			game.Teams = append(game.Teams, *team)
		}
	}

	return game, nil
}

func (r *GameRepository) UpdateGameResult(gameID string, winningTeam *int) error {
	var team sql.NullInt32
	if winningTeam != nil {
		team = sql.NullInt32{Int32: int32(*winningTeam), Valid: true}
	}
	_, err := r.db.Exec(
		`UPDATE games SET status = $1, winning_team = $2, completed_at = $3 WHERE id = $4`,
		domain.GameStatusCompleted.String(), team, time.Now(), gameID,
	)
	return err
}

func parseRace(s string) domain.Race {
	switch s {
	case "Terran":
		return domain.RaceTerran
	case "Protoss":
		return domain.RaceProtoss
	case "Zerg":
		return domain.RaceZerg
	case "Random":
		return domain.RaceRandom
	default:
		return domain.RaceTerran
	}
}

func parseGameStatus(s string) domain.GameStatus {
	switch s {
	case "draft":
		return domain.GameStatusDraft
	case "completed":
		return domain.GameStatusCompleted
	default:
		return domain.GameStatusDraft
	}
}
