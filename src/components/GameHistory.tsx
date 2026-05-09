import { HistoryEntry } from '../types/game';

interface GameHistoryProps {
  history: HistoryEntry[];
  onBack: () => void;
}

const TEAM_NAMES = ['Alpha', 'Bravo'];

function raceKey(race: string): string {
  const r = race.toLowerCase();
  if (r === 'terran' || r === 'protoss' || r === 'zerg' || r === 'random') return r;
  return 'computer';
}

function formatDate(iso: string): string {
  const d = new Date(iso);
  return d.toLocaleDateString(undefined, { year: 'numeric', month: 'short', day: 'numeric' })
    + '  '
    + d.toLocaleTimeString(undefined, { hour: '2-digit', minute: '2-digit' });
}

export function GameHistory({ history, onBack }: GameHistoryProps) {
  return (
    <>
      <div className="sc-history">
        {history.length === 0 && (
          <div className="sc-history-empty">No games recorded yet</div>
        )}
        {history.map((entry) => (
          <div key={entry.gameId} className="sc-history-entry">
            <div className="sc-history-meta">
              <span className="sc-history-date">{formatDate(entry.date)}</span>
              {entry.winningTeam === null
                ? <span className="sc-history-skipped">SKIPPED</span>
                : null
              }
              <span className="sc-history-map">{entry.map}</span>
            </div>
            <div className="sc-history-teams">
              {entry.teams.map((team) => {
                const isWinner = entry.winningTeam === team.number;
                const isLoser = entry.winningTeam !== null && !isWinner;
                return (
                  <div
                    key={team.number}
                    className={`sc-history-team${isWinner ? ' winner' : ''}${isLoser ? ' loser' : ''}`}
                  >
                    <div className="sc-history-team-hd">
                      {isWinner && <span className="sc-history-crown">★</span>}
                      <span className="sc-history-team-name">Team {TEAM_NAMES[team.number - 1]}</span>
                    </div>
                    {team.players.map((player) => (
                      <div key={player.name} className="sc-history-player">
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
                );
              })}
            </div>
          </div>
        ))}
      </div>

      <div className="sc-action-bar">
        <span className="sc-status">{history.length} game{history.length !== 1 ? 's' : ''} recorded</span>
        <div className="sc-action-space" />
        <button className="sc-btn primary" onClick={onBack}>Back</button>
      </div>
    </>
  );
}
