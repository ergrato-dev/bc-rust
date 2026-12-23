# Práctica 02 — Funciones `unsafe`

## 🎯 Objetivo
Declarar y llamar funciones marcadas `unsafe fn`, documentar sus precondiciones e invariantes.

## 📋 Instrucciones

`sum_slices` está resuelta y sirve de modelo. Completa:

1. `copy_manual`: copiar `count` elementos sin usar `ptr::copy*`. Escribe también su sección `# Safety`
2. `copy_into`: envoltura segura de `copy_manual`
3. `split_at_mut_manual`: devolver dos mitades mutables de un mismo slice

Las dos últimas son funciones **seguras**: comprueban ellas mismas todo lo que el código `unsafe` necesita. Ninguna llamada posible debe provocar UB.

## ✅ Criterios de Aceptación

- [ ] Compila sin warnings
- [ ] `cargo test` pasa (7 tests)
- [ ] Toda función `unsafe` tiene `# Safety` en su documentación
- [ ] Toda llamada `unsafe { ... }` tiene `// SAFETY:` previo
- [ ] `cargo clippy -- -D warnings` pasa limpio

## 💡 Pistas

- `ptr.read()` y `ptr.write()` también son `unsafe`; mueven el valor sin ejecutar `Drop`
- La sección `# Safety` en rustdoc documenta las precondiciones para el caller
