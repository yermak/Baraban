import { useState } from 'react';
import { GameForm } from './components/GameForm';
import { GameDisplay } from './components/GameDisplay';
import { ResultSelector } from './components/ResultSelector';
import { GameState } from './types/game';
import { spin } from './api/client';

type AppState = 'form' | 'display' | 'result';

function App() {
  const [appState, setAppState] = useState<AppState>('form');
  const [gameState, setGameState] = useState<GameState | null>(null);
  const [loading, setLoading] = useState(false);
  const [players, setPlayers] = useState<string[]>([]);
  const [maps, setMaps] = useState<string[]>([]);

  const handleGameCreated = (game: GameState) => {
    setGameState(game);
    setPlayers(game.teams.flatMap((t) => t.players.map((p) => p.name)));
    setMaps([game.map]);
    setAppState('display');
  };

  const handleReSpin = async () => {
    if (!players.length || !maps.length) return;

    setLoading(true);
    try {
      const newGame = await spin({ players, maps });
      setGameState(newGame);
    } catch (err) {
      console.error('Re-spin failed:', err);
    } finally {
      setLoading(false);
    }
  };

  const handleConfirm = () => {
    setAppState('result');
  };

  const handleResultSubmit = () => {
    setGameState(null);
    setPlayers([]);
    setMaps([]);
    setAppState('form');
  };

  return (
    <div style={{ fontFamily: 'Arial, sans-serif' }}>
      {appState === 'form' && (
        <GameForm onGameCreated={handleGameCreated} />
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
        <ResultSelector gameState={gameState} onSubmit={handleResultSubmit} />
      )}
    </div>
  );
}

export default App;
