# Práctica 01 — Criterion Básico

## 🎯 Objetivo
Medir una función con Criterion y comprobar qué pasa cuando el compilador hace trampas.

## 📋 Instrucciones

1. Completa `fib_iterative` en `src/lib.rs`
2. En `benches/fibonacci_bench.rs`, mídela con 20 y con 90
3. Quita `black_box` de una de las medidas y compara

## 🛠️ Cómo ejecutar

```bash
cargo test
cargo bench
```

## ✅ Criterios de Aceptación

- [ ] `cargo test` pasa (2 tests)
- [ ] `cargo bench` muestra al menos 3 medidas en el grupo `fibonacci`
- [ ] Sabes explicar por qué, sin `black_box`, el tiempo baja a menos de 1 ns
- [ ] Sabes decir cuántas veces más rápida es la versión iterativa con `n = 20`

## 💡 Pistas

- Un ciclo de CPU dura unos 0,25 ns: ninguna función que haga algo tarda menos
- La medida de `fib_recursive` sirve de modelo para las demás
- Los números cambian de una máquina a otra. Compara proporciones, no nanosegundos
