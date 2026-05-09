import { SpinRequest, SpinResponse, ResultRequest, ResultResponse, HistoryEntry } from '../types/game';

const HISTORY_KEY = 'baraban_history';

export function getHistory(): HistoryEntry[] {
  try {
    return JSON.parse(localStorage.getItem(HISTORY_KEY) ?? '[]');
  } catch {
    return [];
  }
}

export function saveHistoryEntry(entry: HistoryEntry): void {
  const history = getHistory();
  history.unshift(entry);
  localStorage.setItem(HISTORY_KEY, JSON.stringify(history));
}

const API_BASE = '/api';

export async function spin(request: SpinRequest): Promise<SpinResponse> {
  const response = await fetch(`${API_BASE}/games/spin`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(request),
  });

  if (!response.ok) {
    throw new Error(`Spin failed: ${response.statusText}`);
  }

  return response.json();
}

export async function recordResult(request: ResultRequest): Promise<ResultResponse> {
  const response = await fetch(`${API_BASE}/games/result`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(request),
  });

  if (!response.ok) {
    throw new Error(`Record result failed: ${response.statusText}`);
  }

  return response.json();
}
