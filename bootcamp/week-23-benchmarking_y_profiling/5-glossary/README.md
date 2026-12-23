# Glosario — Semana 23: Benchmarking y Profiling

| Término | Definición |
|---------|-----------|
| **Microbenchmark** | Medición aislada del rendimiento de una función pequeña |
| **Criterion** | Crate de benchmarking estadístico para Rust |
| **`black_box`** | Función de `std::hint` que oculta un valor al optimizador |
| **`BenchmarkGroup`** | Agrupación lógica de benchmarks relacionados en Criterion |
| **`BenchmarkId`** | Identificador único para un benchmark con parámetro variable |
| **Flamegraph** | Visualización de call stacks donde el ancho indica tiempo de CPU |
| **Hot path** | Ruta de código ejecutada con mayor frecuencia (crítica para performance) |
| **Ley de Amdahl** | Límite de la mejora total: depende de cuánto ocupa la parte que optimizas |
| **Autovectorización** | Conversión automática de loops escalares a instrucciones SIMD por el compilador |
| **SIMD** | Single Instruction Multiple Data — instrucciones que operan en paralelo |
| **`perf`** | Herramienta de profiling de Linux; usa los contadores de la PMU |
| **PMU** | Performance Monitoring Unit — hardware que cuenta eventos de CPU |
| **Cache miss** | Acceso a memoria que no está en caché (lento) |
| **Zero-cost abstraction** | Abstracción Rust que no genera overhead en runtime |
| **`cargo bench`** | Comando que compila en release y ejecuta los benchmarks |
| **Regresión de performance** | Degradación de rendimiento que Criterion detecta entre dos ejecuciones |
