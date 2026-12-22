# 📦 Práctica 04: Structs Avanzados

## 🎯 Objetivo

Practicar tuple structs, unit structs y structs anidados.

## 📋 Instrucciones

El código inicial compila, pero las funciones pendientes contienen `todo!("pista")`: sustitúyelo por tu
código, función por función. `cargo test` te dice cuáles faltan.

### Parte 1: Tuple Structs

1. En `Color(u8, u8, u8)`, implementa `green()`, `blue()`, `white()`, `black()` e `is_gray()` (`red()` es el ejemplo)
2. En `Point(f64, f64)`, implementa `origin()`, `distance_to_origin()` y `distance_to()`

### Parte 2: Newtype Pattern

1. Completa `ProductId(u64)` siguiendo el ejemplo de `UserId(u64)`
2. Demuestra que no se pueden mezclar

### Parte 3: Structs Anidados

1. Revisa `Address`, ya resuelto como ejemplo
2. Implementa `new()`, `display()` y `city()` en `Person`, que contiene un `Address`

## ✅ Criterios de Éxito

- [ ] Tuple structs con métodos
- [ ] Newtype pattern aplicado
- [ ] Structs anidados funcionando

## 🧪 Ejecutar

```bash
cargo run
cargo test
```
