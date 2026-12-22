# Proyecto — Calculadora WASM

## 🎯 Objetivo
Construir una calculadora completa compilada a WASM, con estado persistente y accesible desde JavaScript/Node.js.

## 📋 Descripción

La `Calculator` mantiene un acumulador y un historial de operaciones. Funciones adicionales de utilidad matemática (`square_root`, `power`) se exponen como funciones libres.

## 🛠️ Cómo compilar y probar

```bash
# Compilar para Node.js
wasm-pack build --target nodejs

# Probar desde Node.js
node -e "
const { Calculadora, square_root, potencia } = require('./pkg/project_wasm_calculator.js');
const calc = new Calculadora();
calc.sumar(10);
calc.multiplicar(2);
calc.restar(5);
console.log(calc.valor());          // 15
console.log(calc.operation_count()); // 3
console.log(square_root(16));     // 4
console.log(potencia(2, 8));        // 256
"

# Tests nativos
cargo test

# Tests WASM
wasm-pack test --node
```

## ✅ Criterios de Aceptación

- [ ] `Calculator` con `add`, `subtract`, `multiply`, `divide`, `reset`
- [ ] División por cero retorna `NaN`
- [ ] Historial de operaciones con `operation_count()`
- [ ] Funciones libres `square_root` y `power`
- [ ] `cargo test` pasa
- [ ] `wasm-pack build --target nodejs` sin errores
