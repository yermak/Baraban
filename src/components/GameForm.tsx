import { useState } from 'react';
import { spin } from '../api/client';
import { GameState } from '../types/game';

interface GameFormProps {
  onGameCreated: (gameState: GameState, players: string[], maps: string[]) => void;
  previousTeams?: string[][];
}

function parseMaps(text: string): string[] {
  return text.split('\n').map(m => m.trim()).filter(m => m && !m.startsWith('#'));
}

export function GameForm({ onGameCreated, previousTeams }: GameFormProps) {
  const [playersText, setPlayersText] = useState(() => localStorage.getItem('baraban_players') ?? '');
  const [mapsText, setMapsText] = useState(() => localStorage.getItem('baraban_maps') ?? '');
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState('');

  const handleSpin = async () => {
    setError('');
    setLoading(true);
    try {
      const players = playersText.trim().split('\n').filter(p => p.trim());
      const maps = parseMaps(mapsText);
      if (players.length === 0 || maps.length === 0) {
        setError('Enter at least one operative and one battleground');
        setLoading(false);
        return;
      }
      const response = await spin({ players, maps, previousTeams });
      onGameCreated(response, players, maps);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Spin failed');
    } finally {
      setLoading(false);
    }
  };

  const playerCount = playersText.trim().split('\n').filter(p => p.trim()).length;
  const mapCount = parseMaps(mapsText).length;

  return (
    <>
      <div className="sc-two-panel">
        <div className="sc-panel">
          <div className="sc-panel-hd">
            <span className="sc-panel-title">Operatives</span>
            <span className="sc-panel-meta">{playerCount} listed</span>
          </div>
          <div className="sc-textarea-wrap">
            <textarea
              className="sc-textarea"
              value={playersText}
              onChange={(e) => {
                setPlayersText(e.target.value);
                localStorage.setItem('baraban_players', e.target.value);
              }}
              placeholder={"Alpha\nBravo\nCharlie\nDelta"}
              disabled={loading}
            />
          </div>
        </div>

        <div className="sc-panel">
          <div className="sc-panel-hd">
            <span className="sc-panel-title">Battlegrounds</span>
            <span className="sc-panel-meta">{mapCount} listed</span>
          </div>
          <div className="sc-textarea-wrap">
            <textarea
              className="sc-textarea"
              value={mapsText}
              onChange={(e) => {
                setMapsText(e.target.value);
                localStorage.setItem('baraban_maps', e.target.value);
              }}
              placeholder={"Lost Temple\nBloodBath\nDestination"}
              disabled={loading}
            />
          </div>
        </div>
      </div>

      <div className="sc-action-bar">
        {error
          ? <span className="sc-error">⚠ {error}</span>
          : <span className="sc-status">Ready — configure operatives and battlegrounds</span>
        }
        <div className="sc-action-space" />
        <button className="sc-btn primary" onClick={handleSpin} disabled={loading}>
          {loading ? 'Spinning...' : 'Spin'}
        </button>
      </div>
    </>
  );
}
