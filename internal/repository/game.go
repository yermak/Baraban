package repository

import "baraban/internal/domain"

type GameRepository interface {
	CreateGame(game *domain.Game) error
	GetGame(gameID string) (*domain.Game, error)
	UpdateGameResult(gameID string, winningTeam *int) error
	ListGames() ([]*domain.Game, error)
}
