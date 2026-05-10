package domain

import "errors"

// Domain-specific errors
var (
	ErrInvalidPlayerCount = errors.New("invalid player count: must be between 1 and 8")
	ErrInvalidMapCount    = errors.New("invalid map count: must be at least 1")
	ErrGameNotFound       = errors.New("game not found")
	ErrInvalidWinningTeam = errors.New("invalid winning team: must be 1 or 2 or null")
)
