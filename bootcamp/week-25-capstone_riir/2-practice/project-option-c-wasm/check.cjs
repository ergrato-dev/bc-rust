// Comprueba el paquete desde Node.js:
//   wasm-pack build --target nodejs && node check.cjs
const assert = require("node:assert/strict");
const { Statistics, correlation } = require("./pkg/project_option_c_wasm.js");

const stats = new Statistics([4, 1, 3, 2]);
assert.equal(stats.mean(), 2.5);
assert.equal(stats.median(), 2.5);
assert.equal(stats.stdDeviation(), Math.sqrt(1.25));
stats.free();

assert.ok(Math.abs(correlation([1, 2, 3], [2, 4, 6]) - 1) < 1e-12);

// El Err de Rust llega como excepción, con su mensaje
const message = (action) => {
  try {
    action();
  } catch (error) {
    return error.message;
  }
};
assert.ok(message(() => new Statistics([])), "sin datos debe fallar");
assert.ok(message(() => new Statistics([NaN])), "NaN debe fallar");
assert.ok(message(() => correlation([1, 2], [1])));

console.log("Correcto");
