# 📊 Rúbrica de Evaluación — Semana 23: Benchmarking y Profiling

<!-- uso-ia:inicio -->
> [!IMPORTANT]
> **Condición para evaluar:** la entrega incluye `USO-IA.md` completo, según la
> [política de uso de IA](../../docs/uso-de-ia.md). Si falta, se devuelve sin nota y se puede corregir una vez. Ocultar
> el uso de IA se trata como plagio. Declararlo no baja la nota.
<!-- uso-ia:fin -->

## 📋 Distribución de Puntos

| Tipo | Peso | Puntos |
|------|------|--------|
| **Conocimiento** | 30% | 30 pts |
| **Desempeño** | 40% | 40 pts |
| **Producto** | 30% | 30 pts |

---

## 🧠 Conocimiento (30 pts)

1. ¿Qué aporta Criterion frente a medir con `Instant::now()`? (5 pts)
2. ¿Qué es la varianza estadística en benchmarks y cómo afecta los resultados? (5 pts)
3. ¿Qué es un flamegraph y qué información proporciona? (5 pts)
4. ¿Por qué el compilador vectoriza la suma de enteros y no la de `f32`? (5 pts)
5. ¿Por qué un microbenchmark puede mejorar sin que el programa mejore? (5 pts)
6. ¿Qué hace `std::hint::black_box`? (5 pts)

---

## ⚙️ Desempeño (40 pts)

- [ ] Benchmark con `criterion::BenchmarkGroup` y múltiples configuraciones (20 pts)
- [ ] Análisis de resultados: identificar la implementación más rápida (20 pts)

---

## 🏗️ Producto (30 pts): `project-optimization`

| Criterio | Puntos |
|----------|--------|
| Al menos 3 benchmarks comparando implementaciones | 15 pts |
| Optimización demostrable entre v1 y v2 | 10 pts |
| `RESULTADOS.md` con tabla y conclusiones | 5 pts |
