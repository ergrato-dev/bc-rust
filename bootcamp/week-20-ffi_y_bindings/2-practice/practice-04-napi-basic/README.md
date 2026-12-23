# Práctica 04 — Node.js Bindings con napi-rs

## 🎯 Objetivo
Crear un addon nativo Node.js en Rust usando `napi-rs`.

## 📋 Instrucciones

`sum` está resuelta y sirve de modelo. Completa, y expón a Node.js con `#[napi]`:

1. `initials`: iniciales de un nombre, en mayúsculas
2. `factorial`: con un `Error` de JavaScript si `n > 18`
3. `Temperature`: una clase con constructor y la propiedad `fahrenheit`
4. Compila con `napi build --platform` y pruébalo desde Node.js

## 🛠️ Cómo compilar y probar

```bash
# Compilar el addon nativo
pnpm --package=@napi-rs/cli@3.11.1 dlx napi build --platform

# Probar desde Node.js
node -e "
const addon = require('./index.js');
console.log(addon.sum(2, 3));                         // 5
console.log(addon.initials('ada lovelace'));          // AL
console.log(addon.factorial(10));                     // 3628800
console.log(new addon.Temperature(100).fahrenheit);   // 212
addon.factorial(19);                                  // Error: n debe ser <= 18
"
```

## ✅ Criterios de Aceptación

- [ ] `cargo test` pasa (4 tests)
- [ ] `napi build --platform` genera el `.node` correctamente
- [ ] El script de Node.js muestra los valores esperados
- [ ] `cargo clippy -- -D warnings` pasa limpio

## 💡 Pistas

- `napi-build` en `build.rs` configura el linker automáticamente
- El macro `#[napi]` genera automáticamente los bindings de tipos
- `#[napi]` va también sobre el `struct` y sobre su `impl`; dentro, `#[napi(constructor)]` y `#[napi(getter)]`
- Los nombres pasan de `snake_case` a `camelCase` en JavaScript
- Los tipos se convierten automáticamente: `i32` → `number`, `String` → `string`, etc.
