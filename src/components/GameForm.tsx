import { useState } from 'react';
import { spin } from '../api/client';
import { GameState } from '../types/game';

interface GameFormProps {
  onGameCreated: (gameState: GameState, players: string[], maps: string[]) => void;
}

export function GameForm({ onGameCreated }: GameFormProps) {
  const [playersText, setPlayersText] = useState(() => localStorage.getItem('baraban_players') ?? '');
  const [mapsText, setMapsText] = useState(() => localStorage.getItem('baraban_maps') ?? '');
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState('');

  const handleSpin = async () => {
    setError('');
    setLoading(true);

    try {
      const players = playersText.trim().split('\n').filter(p => p.trim());
      const maps = mapsText.trim().split('\n').filter(m => m.trim());

      if (players.length === 0 || maps.length === 0) {
        setError('Please enter at least one player and one map');
        setLoading(false);
        return;
      }

      const response = await spin({ players, maps });
      onGameCreated(response, players, maps);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to generate game');
    } finally {
      setLoading(false);
    }
  };

  return (
    <div style={{ padding: '20px', maxWidth: '400px' }}>
      <h1>StarCraft Team Generator</h1>

      <label>
        <div>Player Names (one per line):</div>
        <textarea
          value={playersText}
          onChange={(e) => { setPlayersText(e.target.value); localStorage.setItem('baraban_players', e.target.value); }}
          rows={5}
          style={{ width: '100%', padding: '8px' }}
          disabled={loading}
        />
      </label>

      <label>
        <div style={{ marginTop: '10px' }}>Maps (one per line):</div>
        <textarea
          value={mapsText}
          onChange={(e) => { setMapsText(e.target.value); localStorage.setItem('baraban_maps', e.target.value); }}
          rows={3}
          style={{ width: '100%', padding: '8px' }}
          disabled={loading}
        />
      </label>

      {error && <div style={{ color: 'red', marginTop: '10px' }}>{error}</div>}

      <button
        onClick={handleSpin}
        disabled={loading}
        style={{ marginTop: '10px', padding: '8px 16px' }}
      >
        {loading ? 'Spinning...' : 'Spin'}
      </button>
    </div>
  );
}
