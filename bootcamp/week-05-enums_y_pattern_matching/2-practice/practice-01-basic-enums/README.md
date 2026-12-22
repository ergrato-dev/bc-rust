# Práctica 01: Enums Básicos

## 🎯 Objetivo

Aprender a definir y usar enums simples en Rust.

## 📋 Instrucciones

### Ejercicio 1: Definir un Enum

El código inicial no compila todavía, a propósito: faltan las variantes. Completa el enum `Weekday` con las 7 variantes para los días de la semana.

### Ejercicio 2: Función con Enum

Implementa la función `is_business_day` que reciba un `Weekday` y retorne `true` si es día laboral (lunes a viernes).

### Ejercicio 3: Enum con Métodos

Agrega un método `next` al enum que retorne el siguiente día de la semana.

## 🧪 Tests

```bash
cargo test
```

## ✅ Criterios de Éxito

- [ ] El enum tiene las 7 variantes
- [ ] `is_business_day` funciona correctamente
- [ ] El método `next` cicla correctamente
- [ ] Todos los tests pasan

## 💡 Pistas

<details>
<summary>Pista 1: Definir enum</summary>

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
enum Weekday {
    Monday,
    Tuesday,
    // ...
}
```

</details>

<details>
<summary>Pista 2: Match con OR</summary>

```rust
match day {
    Weekday::Saturday | Weekday::Sunday => false,
    _ => true,
}
```

</details>
