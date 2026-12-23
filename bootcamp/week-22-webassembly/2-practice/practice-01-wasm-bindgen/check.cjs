// Comprueba el paquete desde Node.js:
//   wasm-pack build --target nodejs && node check.cjs
const assert = require("node:assert/strict");
const { greet, sum, reverse } = require("./pkg/practice_01_wasm_bindgen.js");

assert.equal(greet("Mundo"), "¡Hola, Mundo!");
assert.equal(sum(2, 3), 5);
assert.equal(reverse("año"), "oña");

// i32 da la vuelta, un number de JavaScript no
assert.equal(sum(2 ** 31 - 1, 1), -(2 ** 31));

console.log("Correcto");
