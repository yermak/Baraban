import { useRef, useState } from 'react';
import { spin } from '../api/client';
import { GameState } from '../types/game';
import { mapFits, parseMaps, playableMaps } from '../utils/maps';

interface GameFormProps {
  onGameCreated: (gameState: GameState, players: string[], maps: string[]) => void;
  previousTeams?: string[][];
  lastMap?: string;
}

export function GameForm({ onGameCreated, previousTeams, lastMap }: GameFormProps) {
  const [playersText, setPlayersText] = useState(() => localStorage.getItem('baraban_players') ?? '');
  const [mapsText, setMapsText] = useState(() => localStorage.getItem('baraban_maps') ?? '');
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState('');
  const mirrorRef = useRef<HTMLDivElement>(null);

  const players = playersText.trim().split('\n').filter(p => p.trim());
  const mapList = parseMaps(mapsText);
  const fitCount = mapList.filter(m => mapFits(m, players)).length;
  const isOff = (line: string) => {
    const m = line.trim();
    return m !== '' && !m.startsWith('#') && !mapFits(m, players);
  };

  const handleSpin = async () => {
    setError('');
    setLoading(true);
    try {
      const maps = mapList;
      if (players.length === 0 || maps.length === 0) {
        setError('Enter at least one operative and one battleground');
        setLoading(false);
        return;
      }
      const pool = playableMaps(maps, players, lastMap);
      if (pool.length === 0) {
        setError(`No battleground fits ${players.length} operatives`);
        setLoading(false);
        return;
      }
      const response = await spin({ players, maps: pool, previousTeams });
      onGameCreated(response, players, maps);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Spin failed');
    } finally {
      setLoading(false);
    }
  };

  return (
    <>
      <div className="sc-two-panel">
        <div className="sc-panel">
          <div className="sc-panel-hd">
            <span className="sc-panel-title">Operatives</span>
            <span className="sc-panel-meta">{players.length} listed</span>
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
            <span className="sc-panel-meta">{fitCount} of {mapList.length} playable</span>
          </div>
          {/* A textarea can't style single lines, so its text is transparent and
              this mirror behind it renders the lines, greying the ones that don't fit. */}
          <div className="sc-textarea-wrap sc-mirror-wrap">
            <div className="sc-textarea sc-mirror" ref={mirrorRef} aria-hidden="true">
              {mapsText.split('\n').map((line, i) => (
                <div key={i} className={isOff(line) ? 'off' : undefined}>{line || ' '}</div>
              ))}
            </div>
            <textarea
              className="sc-textarea sc-mirror-input"
              value={mapsText}
              onChange={(e) => {
                setMapsText(e.target.value);
                localStorage.setItem('baraban_maps', e.target.value);
              }}
              onScroll={(e) => {
                if (mirrorRef.current) mirrorRef.current.scrollTop = e.currentTarget.scrollTop;
              }}
              placeholder={"Lost Temple\nBloodBath (4)\nDestination (t)"}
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
