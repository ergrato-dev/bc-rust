# Proyecto — Optimización Guiada por Benchmarks

## 🎯 Objetivo
Optimizar tres funciones y demostrar con medidas cuánto se gana y cuándo.

## 📋 Instrucciones

| Función | Qué hace lenta a `v1` | Técnica |
|---------|----------------------|---------|
| `sum_squares` | Un `Vec` que se usa una vez | No reservar memoria |
| `join` | Copia todo el texto en cada vuelta | Reservar una vez |
| `has_duplicates` | Compara cada par | Otro algoritmo |

1. Escribe las tres versiones `_v2`, sin tocar las `_v1`
2. Escribe los benchmarks que faltan
3. Mide `has_duplicates` con 10, 100, 1000 y 10 000 elementos
4. Crea `RESULTADOS.md` con una tabla de tiempos y tus conclusiones

## 🛠️ Cómo ejecutar

```bash
cargo test
cargo bench
```

## ✅ Criterios de Aceptación

- [ ] `cargo test` pasa (4 tests)
- [ ] `cargo bench` compara `v1` y `v2` en las tres funciones
- [ ] `RESULTADOS.md` dice qué mejora es la mayor, y cuál apenas se nota
- [ ] `RESULTADOS.md` dice a partir de qué tamaño compensa `has_duplicates_v2`
- [ ] `cargo clippy --all-targets -- -D warnings` pasa limpio

## 💡 Pistas

- `HashSet::insert` devuelve `false` si el valor ya estaba
- Con pocos datos, un algoritmo peor puede ganar: calcular un hash también cuesta
- El tamaño exacto en que se cruzan depende de tu máquina
