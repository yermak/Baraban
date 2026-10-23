import { useEffect, useState } from 'react';
import { GameForm } from './components/GameForm';
import { GameDisplay } from './components/GameDisplay';
import { ResultSelector } from './components/ResultSelector';
import { GameHistory } from './components/GameHistory';
import { GameState, HistoryEntry } from './types/game';
import { spin, recordResult, fetchHistory } from './api/client';
import { playableMaps } from './utils/maps';

type AppState = 'form' | 'display' | 'result' | 'history';

function teamsToNames(game: GameState): string[][] {
  return game.teams.map(t => t.players.map(p => p.name));
}

const STATE_LABEL: Record<AppState, string> = {
  form:    'CONFIGURE MATCH',
  display: 'REVIEW TEAMS',
  result:  'RECORD RESULT',
  history: 'MATCH HISTORY',
};

function App() {
  const [appState, setAppState] = useState<AppState>('form');
  const [gameState, setGameState] = useState<GameState | null>(null);
  const [loading, setLoading] = useState(false);
  const [players, setPlayers] = useState<string[]>([]);
  const [maps, setMaps] = useState<string[]>([]);
  const [previousTeams, setPreviousTeams] = useState<string[][] | undefined>(undefined);
  const [history, setHistory] = useState<HistoryEntry[]>([]);

  const refreshHistory = async () => {
    try {
      setHistory(await fetchHistory());
    } catch (err) {
      console.error('fetchHistory failed:', err);
    }
  };

  useEffect(() => {
    refreshHistory();
  }, []);

  const handleGameCreated = (game: GameState, originalPlayers: string[], originalMaps: string[]) => {
    setGameState(game);
    setPlayers(originalPlayers);
    setMaps(originalMaps);
    setPreviousTeams(teamsToNames(game));
    setAppState('display');
  };

  // Current spin's map, or the last played one so a restart doesn't repeat it.
  const lastMap = gameState?.map ?? history[0]?.map;

  const handleReSpin = async () => {
    const pool = playableMaps(maps, players.length, lastMap);
    if (!players.length || !pool.length) return;
    setLoading(true);
    try {
      const newGame = await spin({ players, maps: pool, previousTeams });
      setGameState(newGame);
      setPreviousTeams(teamsToNames(newGame));
    } catch (err) {
      console.error('Re-spin failed:', err);
    } finally {
      setLoading(false);
    }
  };

  const handleConfirm = () => setAppState('result');

  const handleResult = async (winningTeam: 1 | 2 | null) => {
    if (gameState) {
      try {
        await recordResult({ gameId: gameState.gameId, winningTeam });
      } catch (err) {
        console.error('recordResult failed:', err);
      }
      await refreshHistory();
    }
    setGameState(null);
    setAppState('form');
  };

  const handleShowHistory = async () => {
    await refreshHistory();
    setAppState('history');
  };

  return (
    <div className="sc-app">
      <header className="sc-topbar">
        <div className="sc-logo">
          <div className="sc-logo-text">SC<br/>BW</div>
        </div>
        <div className="sc-title">Baraban</div>
        <div className="sc-subtitle">Team Generator</div>
        <div className="sc-topbar-space" />
        <div className="sc-status">{STATE_LABEL[appState]}</div>
        <button className="sc-btn sc-history-btn" onClick={handleShowHistory}>
          History
        </button>
      </header>

      <div className="sc-content">
        {appState === 'form' && (
          <GameForm onGameCreated={handleGameCreated} previousTeams={previousTeams} lastMap={lastMap} />
        )}
        {appState === 'display' && gameState && (
          <GameDisplay
            gameState={gameState}
            onReSpin={handleReSpin}
            onConfirm={handleConfirm}
            loading={loading}
          />
        )}
        {appState === 'result' && gameState && (
          <ResultSelector gameState={gameState} onResult={handleResult} />
        )}
        {appState === 'history' && (
          <GameHistory history={history} onBack={() => setAppState('form')} />
        )}
      </div>
    </div>
  );
}

export default App;
