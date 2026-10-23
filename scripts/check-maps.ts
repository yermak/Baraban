import assert from 'node:assert/strict';
import { mapFits, playableMaps } from '../src/utils/maps.ts';
// (N): slots = players rounded up to even (Computer counts)
assert.equal(mapFits('Fighting Spirit (4)', 4), true);
assert.equal(mapFits('Fighting Spirit (4)', 5), false); // 5 + Computer = 6
assert.equal(mapFits('Big Game (6)', 5), true);
assert.equal(mapFits('Lost Temple', 12), true);
// (t): no Computer -> only even counts
assert.equal(mapFits('Hunters (t)', 4), true);
assert.equal(mapFits('Hunters (T)', 3), false);
assert.equal(mapFits('Arena (8)(t)', 7), false);
// no repeats unless it's the only fit
assert.deepEqual(playableMaps(['A', 'B (2)', 'C'], 4, 'A'), ['C']);
assert.deepEqual(playableMaps(['A', 'B (2)'], 4, 'A'), ['A']);
assert.deepEqual(playableMaps(['A (2)'], 4), []);
console.log('maps ok');


