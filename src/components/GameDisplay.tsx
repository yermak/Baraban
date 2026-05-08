import { GameState } from '../types/game';

interface GameDisplayProps {
  gameState: GameState;
  onReSpin: () => void;
  onConfirm: () => void;
  loading: boolean;
}

export function GameDisplay({
  gameState,
  onReSpin,
  onConfirm,
  loading,
}: GameDisplayProps) {
  return (
    <div style={{ padding: '20px', maxWidth: '600px' }}>
      <h2>Game Generated</h2>

      <div style={{ marginBottom: '20px' }}>
        <h3>Map: {gameState.map}</h3>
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

      <div style={{ marginTop: '20px', display: 'flex', gap: '10px' }}>
        <button onClick={onReSpin} disabled={loading} style={{ padding: '8px 16px' }}>
          {loading ? 'Re-spinning...' : 'Re-spin'}
        </button>
        <button
          onClick={onConfirm}
          disabled={loading}
          style={{ padding: '8px 16px', backgroundColor: '#4CAF50', color: 'white' }}
        >
          Confirm & Play
        </button>
      </div>
    </div>
  );
}
