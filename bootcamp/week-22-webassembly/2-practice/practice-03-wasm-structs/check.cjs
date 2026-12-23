// Comprueba el paquete desde Node.js:
//   wasm-pack build --target nodejs && node check.cjs
const assert = require("node:assert/strict");
const { Counter } = require("./pkg/practice_03_wasm_structs.js");

const counter = new Counter(5);
counter.increment();
counter.add(10);
assert.equal(counter.value, 16);
counter.reset();
assert.equal(counter.value, 5);

// Cada objeto tiene su propio estado
const other = new Counter(0);
other.increment();
assert.equal(counter.value, 5);

// Tras free() el puntero ya no es válido, y wasm-bindgen lo detecta
other.free();
assert.throws(() => other.increment());

console.log("Correcto");
