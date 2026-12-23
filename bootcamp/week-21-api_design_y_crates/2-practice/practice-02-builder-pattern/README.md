# Práctica 02 — Patrón Builder con Typestate

## 🎯 Objetivo
Conseguir que olvidar un campo obligatorio sea un error de compilación.

## 📋 Instrucciones

`HttpRequestBuilder<U>` guarda su estado en `U`: `NoUrl` o `WithUrl`. `new` y `method` están resueltos. Completa:

1. `url`: convierte `HttpRequestBuilder<NoUrl>` en `HttpRequestBuilder<WithUrl>` sin perder los demás datos
2. `header` y `body`: disponibles en cualquier estado
3. `build`: muévelo para que solo exista cuando hay URL
4. Un doctest con una petición válida

## ✅ Criterios de Aceptación

- [ ] `cargo test` pasa (3 tests, el doctest `compile_fail` y el tuyo)
- [ ] `build` devuelve `HttpRequest`, no un `Result`
- [ ] `cargo clippy -- -D warnings` pasa limpio

## 💡 Pistas

- El doctest `compile_fail` falla mientras `build` exista sin URL: es la señal de que falta el paso 3
- `HttpRequestBuilder<NoUrl>` y `HttpRequestBuilder<WithUrl>` son tipos distintos: no sirve `..self`, hay que mover campo a campo
- `WithUrl` guarda la URL dentro: se lee con `self.url.0`
