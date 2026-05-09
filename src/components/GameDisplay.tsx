import { GameState } from '../types/game';

interface GameDisplayProps {
  gameState: GameState;
  onReSpin: () => void;
  onConfirm: () => void;
  loading: boolean;
}

const TEAM_NAMES = ['Alpha', 'Bravo'];

function raceKey(race: string): string {
  const r = race.toLowerCase();
  if (r === 'terran' || r === 'protoss' || r === 'zerg' || r === 'random') return r;
  return 'computer';
}


export function GameDisplay({ gameState, onReSpin, onConfirm, loading }: GameDisplayProps) {
  return (
    <>
      <div className="sc-map-banner">
        <div className="sc-map-lbl">Theater of Operations</div>
        <div className="sc-map-val">{gameState.map}</div>
      </div>
      <div className="sc-two-panel">
        {gameState.teams.map((team) => (
          <div key={team.number} className="sc-panel">
            <div className="sc-panel-hd">
              <span className="sc-panel-title">Team {TEAM_NAMES[team.number - 1]}</span>
              <span className="sc-panel-meta">{team.players.length} players</span>
            </div>
            <div className="sc-panel-body">
              {team.players.map((player) => (
                <div key={player.name} className="sc-player-row">
                  <div className={`sc-race-icon ${raceKey(player.race)}`}>
                    <img src={`/icons/${raceKey(player.race)}.png`} alt={player.race} />
                  </div>
                  <span className={`sc-player-name${player.name === 'Computer' ? ' is-computer' : ''}`}>
                    {player.name}
                  </span>
                  <span className="sc-race-label">{player.race}</span>
                </div>
              ))}
            </div>
          </div>
        ))}
      </div>

      <div className="sc-action-bar">
        <span className="sc-status">Teams generated — re-spin or confirm to proceed</span>
        <div className="sc-action-space" />
        <button className="sc-btn" onClick={onReSpin} disabled={loading}>
          {loading ? 'Spinning...' : 'Re-Spin'}
        </button>
        <button className="sc-btn primary" onClick={onConfirm} disabled={loading}>
          Confirm &amp; Play
        </button>
      </div>
    </>
  );
}
