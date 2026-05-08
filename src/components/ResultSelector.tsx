import { useState } from 'react';
import { recordResult } from '../api/client';
import { GameState } from '../types/game';

interface ResultSelectorProps {
  gameState: GameState;
  onSubmit: () => void;
}

export function ResultSelector({ gameState, onSubmit }: ResultSelectorProps) {
  const [winningTeam, setWinningTeam] = useState<1 | 2>(1);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState('');

  const handleSubmit = async () => {
    setError('');
    setLoading(true);

    try {
      await recordResult({
        gameId: gameState.gameId,
        winningTeam,
      });
      onSubmit();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to record result');
    } finally {
      setLoading(false);
    }
  };

  return (
    <div style={{ padding: '20px', maxWidth: '400px' }}>
      <h2>Record Result</h2>

      <div style={{ marginBottom: '20px' }}>
        <h3>Game Map: {gameState.map}</h3>
      </div>

      {gameState.teams.map((team) => (
        <div
          key={team.number}
          style={{
            border: '1px solid #ccc',
            padding: '10px',
            marginBottom: '10px',
            borderRadius: '4px',
          }}
        >
          <h3>Team {team.number}</h3>
          <ul>
            {team.players.map((player) => (
              <li key={player.name}>
                {player.name} - {player.race}
              </li>
            ))}
          </ul>
        </div>
      ))}

      <div style={{ marginTop: '20px', marginBottom: '20px' }}>
        <label style={{ display: 'block', marginBottom: '10px' }}>
          <input
            type="radio"
            name="winner"
            value="1"
            checked={winningTeam === 1}
            onChange={() => setWinningTeam(1)}
            disabled={loading}
          />
          Team 1 Won
        </label>
        <label style={{ display: 'block' }}>
          <input
            type="radio"
            name="winner"
            value="2"
            checked={winningTeam === 2}
            onChange={() => setWinningTeam(2)}
            disabled={loading}
          />
          Team 2 Won
        </label>
      </div>

      {error && <div style={{ color: 'red', marginBottom: '10px' }}>{error}</div>}

      <button
        onClick={handleSubmit}
        disabled={loading}
        style={{
          padding: '8px 16px',
          backgroundColor: '#4CAF50',
          color: 'white',
        }}
      >
        {loading ? 'Recording...' : 'Record Result'}
      </button>
    </div>
  );
}
