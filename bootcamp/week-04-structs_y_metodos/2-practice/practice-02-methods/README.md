# 🔧 Práctica 02: Métodos

## 🎯 Objetivo

Implementar métodos usando bloques `impl`.

## 📋 Instrucciones

El código inicial compila, pero las funciones pendientes contienen `todo!("pista")`: sustitúyelo por tu
código, función por función. `cargo test` te dice cuáles faltan.

### Parte 1: Métodos de Lectura (&self)

1. Revisa el struct `Rectangle` y el método `area()`, ya resuelto como ejemplo
2. Implementa `perimeter()` e `is_square()`

### Parte 2: Métodos de Modificación (&mut self)

1. Revisa `scale(&mut self, factor: u32)`, ya resuelto como ejemplo
2. Implementa `double(&mut self)` reutilizando `scale()`
3. Implementa `rotate(&mut self)`, que intercambia ancho y alto

### Parte 3: Métodos con Parámetros

1. Implementa `can_contain(&self, other: &Rectangle) -> bool`
2. Implementa `is_larger_than(&self, other: &Rectangle) -> bool`, que compara áreas

## ✅ Criterios de Éxito

- [ ] Usar `&self` para métodos de lectura
- [ ] Usar `&mut self` para métodos de modificación
- [ ] Tests pasan correctamente

## 🧪 Ejecutar

```bash
cargo run
cargo test
```
