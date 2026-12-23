// Comprueba el paquete desde Node.js:
//   wasm-pack build --target nodejs && node check.cjs
const assert = require("node:assert/strict");
const { squares, all_even, mean, lengths } = require("./pkg/practice_02_js_types.js");

const result = squares([1, 2, 3]); // también acepta un array normal: lo convierte
assert.ok(result instanceof Float64Array);
assert.deepEqual([...result], [1, 4, 9]);

assert.equal(all_even(new Int32Array([2, 4])), true);

assert.equal(mean(new Float64Array([1, 2, 6])), 3);
assert.equal(mean(new Float64Array()), undefined);

const words = ["año", "🦀", ""];
assert.deepEqual([...lengths(words)], words.map((word) => word.length));

console.log("Correcto");
