# Práctica 02 — Benchmarking de Algoritmos de Ordenamiento

## 🎯 Objetivo
Comparar cuatro algoritmos con varios tamaños y varios tipos de datos.

## 📋 Instrucciones

`bubble_sort` y su benchmark están resueltos y sirven de modelo. Completa:

1. `insertion_sort` y `merge_sort`
2. En `bench_random`, las medidas de los otros tres algoritmos
3. `bench_almost_sorted`: los cuatro, con datos casi ordenados

## 🛠️ Cómo ejecutar

```bash
cargo test
cargo bench                    # todo
cargo bench -- random/std      # solo las medidas cuyo nombre lo contiene
```

## ✅ Criterios de Aceptación

- [ ] `cargo test` pasa (4 tests)
- [ ] 12 medidas con datos aleatorios y 4 con datos casi ordenados
- [ ] Con los tiempos de 1000 y 5000 elementos, sabes reconocer qué algoritmos son O(n²)
- [ ] Sabes explicar por qué un algoritmo O(n²) gana con datos casi ordenados

## 💡 Pistas

- Al multiplicar los datos por 5, un algoritmo O(n²) tarda unas 25 veces más
- `merge_sort` recibe un slice: `split_at_mut` lo divide en dos mitades
- Copia las mitades ordenadas antes de mezclar, o las sobrescribirás
