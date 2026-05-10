export interface Player {
  name: string;
  race: string;
}

export interface Team {
  number: number;
  players: Player[];
}

export interface GameState {
  gameId: string;
  teams: Team[];
  map: string;
  timestamp: string;
}

export interface SpinRequest {
  players: string[];
  maps: string[];
  previousTeams?: string[][];
}

export interface SpinResponse {
  gameId: string;
  teams: Team[];
  map: string;
  timestamp: string;
}

export interface ResultRequest {
  gameId: string;
  winningTeam: 1 | 2 | null;
}

export interface ResultResponse {
  success: boolean;
  message: string;
}

export interface HistoryEntry {
  gameId: string;
  map: string;
  date: string;
  teams: Team[];
  winningTeam: 1 | 2 | null;
}
