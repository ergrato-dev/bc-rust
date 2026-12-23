# Práctica 04 — Semver y CHANGELOG

## 🎯 Objetivo
Hacer evolucionar una API ya publicada sin sorprender a quien la usa.

## 📋 Instrucciones

El código inicial es la versión 1.0.0 de `Calculator`. Funciona: no hay nada que arreglar.

**Paso 1: versión 1.1.0, compatible**

1. Añade `Calculator::with_precision(decimals: u32)`, que redondea los resultados. `new()` debe seguir sin redondear
2. Añade `history(&self) -> &[String]`
3. Marca `print_history` con `#[deprecated]` y una nota que recomiende `history`
4. Descomenta los tests `v1_1`. Los de `v1_0` deben pasar sin tocarlos
5. Cambia la versión en `Cargo.toml` y cierra la 1.1.0 en `CHANGELOG.md`

**Paso 2: versión 2.0.0, rompedora**

1. `divide` pasa a devolver `Result<f64, CalculatorError>`; define el error con `thiserror`
2. Elimina `print_history`
3. Descomenta los tests `v2_0` y borra el de `v1_0` que ya no describe la API
4. Cambia la versión y cierra la 2.0.0 en `CHANGELOG.md`

## ✅ Criterios de Aceptación

- [ ] `cargo test` pasa al cerrar cada paso
- [ ] Un commit por versión
- [ ] El CHANGELOG usa `Added`, `Changed`, `Deprecated` y `Removed` donde corresponde
- [ ] `cargo clippy -- -D warnings` pasa limpio
- [ ] Sabes explicar qué versión tocaría al añadir una variante a `CalculatorError`, y cómo lo evita `#[non_exhaustive]`

## 💡 Pistas

- Un campo privado nuevo no rompe nada: nadie de fuera puede nombrarlo
- `Option<u32>` distingue «sin redondeo» de «cero decimales»
- Al cambiar la versión, `cargo` actualiza también `Cargo.lock`
