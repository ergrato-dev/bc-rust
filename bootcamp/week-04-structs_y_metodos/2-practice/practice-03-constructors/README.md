# 🏭 Práctica 03: Constructores

## 🎯 Objetivo

Implementar funciones asociadas y el patrón constructor `new()`.

## 📋 Instrucciones

El código inicial compila, pero las funciones pendientes contienen `todo!("pista")`: sustitúyelo por tu
código, función por función. `cargo test` te dice cuáles faltan.

### Parte 1: Constructor Básico

1. Revisa el struct `User`: `name`, `email`, `age`, `active`
2. Implementa `User::new(name, email)` con `age = 0`

### Parte 2: Múltiples Constructores

1. Implementa `User::with_age(name, email, age)`
2. Implementa `User::anonymous()` con valores por defecto
3. Implementa `User::from_email(email)`, que toma el nombre del texto anterior a `@`

### Parte 3: Validación en Constructor

1. Implementa `User::validated(name, email, age)`, que rechaza edades mayores que 150
2. Retorna `Option<User>`: `None` si la edad no es válida

### Parte 4: Métodos de Modificación

1. Implementa `have_birthday()` y `deactivate()`

## ✅ Criterios de Éxito

- [ ] Usar `Self` en lugar del nombre del struct
- [ ] Constructor `new()` implementado
- [ ] Llamadas con `Tipo::funcion()`

## 🧪 Ejecutar

```bash
cargo run
cargo test
```
