# Práctica 02: Pattern Matching

## 🎯 Objetivo

Dominar la expresión `match` y sus patrones avanzados.

## 📋 Instrucciones

### Ejercicio 1: Match Básico

Con el enum `Currency` (`Peso`, `Dollar`, `Euro`, `Pound`), implementa la función `to_pesos` que convierta cualquier moneda a pesos.

### Ejercicio 2: Enums con Datos

El enum `Shape` tiene variantes que contienen datos:
- `Circle(f64)` - radio
- `Rectangle { width: f64, height: f64 }`
- `Triangle(f64, f64)` - base, altura

Implementa `calculate_area` y `shape_name`.

### Ejercicio 3: Patrones Avanzados

Implementa `classify_number` que use guards y rangos:
- 0: "cero"
- 1-10: "pequeño"
- 11-100: "mediano"
- > 100: "grande"
- negativos: "negativo"

## 🧪 Tests

```bash
cargo test
```

## ✅ Criterios de Éxito

- [ ] Match exhaustivo en todos los casos
- [ ] Extracción correcta de datos
- [ ] Guards funcionando
- [ ] Todos los tests pasan
