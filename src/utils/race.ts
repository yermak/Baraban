export const TEAM_NAMES = ['Alpha', 'Bravo'] as const;

const ICON_RACES = new Set(['terran', 'protoss', 'zerg', 'random']);

export function raceKey(race: string): string {
  const r = race.toLowerCase();
  return ICON_RACES.has(r) ? r : 'computer';
}

export function raceIconSrc(race: string): string | null {
  const key = raceKey(race);
  return ICON_RACES.has(key) ? `/icons/${key}.png` : null;
}
