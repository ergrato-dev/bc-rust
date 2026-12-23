// Comprueba el paquete desde Node.js:
//   wasm-pack build --target nodejs && node check.cjs
const assert = require("node:assert/strict");
const { Calculator } = require("./pkg/project_wasm_calculator.js");

const calc = new Calculator();
calc.add(10);
calc.multiply(3);
calc.subtract(2);
assert.equal(calc.divide(4), 7);
assert.equal(calc.value, 7);
assert.deepEqual(calc.history(), ["+ 10", "* 3", "- 2", "/ 4"]);

// El Err de Rust llega como excepción, con su mensaje
assert.throws(() => calc.divide(0), /cero/);
assert.equal(calc.value, 7);

assert.equal(calc.undo(), 28);
calc.free();

console.log("Correcto");
