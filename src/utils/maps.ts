export function parseMaps(text: string): string[] {
  return text.split('\n').map(m => m.trim()).filter(m => m && !m.startsWith('#'));
}

// "(N)" caps the slots on the map, Computer included; "(t)" maps can't host a
// Computer, whether added for an odd player count or listed by name.
export function mapFits(map: string, players: string[]): boolean {
  const addsComputer = players.length % 2 === 1;
  const slots = players.length + (addsComputer ? 1 : 0);
  const max = map.match(/\((\d+)\)/);
  if (max && Number(max[1]) < slots) return false;
  const hasComputer = addsComputer || players.some(p => p.trim().toLowerCase() === 'computer');
  return !(hasComputer && /\(t\)/i.test(map));
}

// Maps eligible for a spin. Skips lastMap unless it is the only one that fits.
export function playableMaps(maps: string[], players: string[], lastMap?: string): string[] {
  const fit = maps.filter(m => mapFits(m, players));
  const fresh = fit.filter(m => m !== lastMap);
  return fresh.length ? fresh : fit;
}
