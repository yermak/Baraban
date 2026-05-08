import { SpinRequest, SpinResponse, ResultRequest, ResultResponse } from '../types/game';

const API_BASE = 'http://localhost:8080/api';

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
