import { useState } from 'react';
import { recordResult } from '../api/client';
import { GameState } from '../types/game';
import { TEAM_NAMES, raceKey, raceIconSrc } from '../utils/race';

interface ResultSelectorProps {
  gameState: GameState;
  onResult: (winningTeam: 1 | 2 | null) => void;
}

export function ResultSelector({ gameState, onResult }: ResultSelectorProps) {
  const [winningTeam, setWinningTeam] = useState<1 | 2 | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState('');

  const handleSubmit = async () => {
    if (winningTeam === null) return;
    setError('');
    setLoading(true);
    try {
      await recordResult({ gameId: gameState.gameId, winningTeam });
      onResult(winningTeam);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to record result');
    } finally {
      setLoading(false);
    }
  };

  const selectTeam = (number: 1 | 2) => {
    if (!loading) setWinningTeam(number);
  };

  return (
    <>
      <div className="sc-choose-winner-title">Choose Winner</div>
      <div className="sc-two-panel">
        {gameState.teams.map((team) => {
          const isSelected = winningTeam === team.number;
          const teamNumber = team.number as 1 | 2;
          return (
            <div
              key={team.number}
              role="button"
              tabIndex={0}
              className={`sc-panel${isSelected ? ' selected' : ''}`}
              style={{ cursor: loading ? 'not-allowed' : 'pointer' }}
              onClick={() => selectTeam(teamNumber)}
              onKeyDown={(e) => e.key === 'Enter' && selectTeam(teamNumber)}
            >
              <div className="sc-victory-banner">▶ Victory</div>
              <div className="sc-panel-hd">
                <span className="sc-panel-title">Team {TEAM_NAMES[team.number - 1]}</span>
                <span className="sc-panel-meta">{team.players.length} players</span>
              </div>
              <div className="sc-panel-body">
                <div className="sc-map-row">
                  <div className="sc-map-lbl">Theater of Operations</div>
                  <div className="sc-map-val">{gameState.map}</div>
                </div>
                {team.players.map((player) => {
                  const iconSrc = raceIconSrc(player.race);
                  return (
                    <div key={player.name} className="sc-player-row">
                      <div className={`sc-race-icon ${raceKey(player.race)}`}>
                        {iconSrc && <img src={iconSrc} alt={player.race} />}
                      </div>
                      <span className={`sc-player-name${player.name === 'Computer' ? ' is-computer' : ''}`}>
                        {player.name}
                      </span>
                      <span className="sc-race-label">{player.race}</span>
                    </div>
                  );
                })}
              </div>
            </div>
          );
        })}
      </div>

      <div className="sc-action-bar">
        {error
          ? <span className="sc-error">⚠ {error}</span>
          : <span className="sc-status">Select the victorious team and record result</span>
        }
        <div className="sc-action-space" />
        <button className="sc-btn" onClick={() => onResult(null)} disabled={loading}>
          Skip
        </button>
        <button className="sc-btn primary" onClick={handleSubmit} disabled={loading || winningTeam === null}>
          {loading ? 'Recording...' : 'Record Result'}
        </button>
      </div>
    </>
  );
}
