import assert from 'node:assert/strict';
import { mapFits, playableMaps } from '../src/utils/maps.ts';
const n = (k: number) => Array.from({ length: k }, (_, i) => `P${i}`);
// (N): slots = players rounded up to even (Computer counts)
assert.equal(mapFits('Fighting Spirit (4)', n(4)), true);
assert.equal(mapFits('Fighting Spirit (4)', n(5)), false); // 5 + Computer = 6
assert.equal(mapFits('Big Game (6)', n(5)), true);
assert.equal(mapFits('Lost Temple', n(12)), true);
// (t): no Computer, added for odd counts or listed by name
assert.equal(mapFits('Hunters (t)', n(4)), true);
assert.equal(mapFits('Hunters (T)', n(3)), false);
assert.equal(mapFits('Arena (8)(t)', n(7)), false);
assert.equal(mapFits('Hunters (t)', ['A', 'B', 'C', 'Computer']), false);
assert.equal(mapFits('Hunters', ['A', 'B', 'C', 'Computer']), true);
// no repeats unless it's the only fit
assert.deepEqual(playableMaps(['A', 'B (2)', 'C'], n(4), 'A'), ['C']);
assert.deepEqual(playableMaps(['A', 'B (2)'], n(4), 'A'), ['A']);
assert.deepEqual(playableMaps(['A (2)'], n(4)), []);
console.log('maps ok');
