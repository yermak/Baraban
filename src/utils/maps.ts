export function parseMaps(text: string): string[] {
  return text.split('\n').map(m => m.trim()).filter(m => m && !m.startsWith('#'));
}

// "(N)" caps the slots on the map, Computer included; "(t)" maps can't host
// the Computer that an odd player count adds.
export function mapFits(map: string, playerCount: number): boolean {
  const hasComputer = playerCount % 2 === 1;
  const slots = playerCount + (hasComputer ? 1 : 0);
  const max = map.match(/\((\d+)\)/);
  if (max && Number(max[1]) < slots) return false;
  return !(hasComputer && /\(t\)/i.test(map));
}

// Maps eligible for a spin. Skips lastMap unless it is the only one that fits.
export function playableMaps(maps: string[], playerCount: number, lastMap?: string): string[] {
  const fit = maps.filter(m => mapFits(m, playerCount));
  const fresh = fit.filter(m => m !== lastMap);
  return fresh.length ? fresh : fit;
}
