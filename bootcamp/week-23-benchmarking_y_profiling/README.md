# 🦀 Semana 23: Benchmarking y Profiling

## 📋 Información General

| Campo | Detalle |
|-------|---------|
| **Semana** | 23 de 25 |
| **Tema** | Benchmarking con Criterion, Profiling, SIMD básico |
| **Duración** | 4 horas |
| **Nivel** | Avanzado — Fase de Sistemas y Performance |
| **Requisitos** | Semana 22, conocimiento de algoritmos básicos |

---

## 🎯 Objetivos de Aprendizaje

1. **Escribir** benchmarks estadísticamente rigurosos con `criterion`
2. **Interpretar** sus resultados: intervalos, ruido y regresiones
3. **Usar** flamegraph y `perf` para profiling
4. **Identificar** cuellos de botella en código Rust
5. **Aplicar** optimizaciones guiadas por datos
6. **Escribir** código que el compilador pueda vectorizar (SIMD)

---

## 🛠️ Setup

```bash
# El contenedor trae perf y cargo-flamegraph.
# PERFMON da permiso para leer los contadores de la CPU (práctica 03).
docker compose run --rm --cap-add PERFMON rust-dev

# Dentro, en la carpeta de cada práctica
cargo bench
CARGO_PROFILE_RELEASE_DEBUG=true cargo flamegraph --bin cpu-load
```

Los tiempos cambian de una máquina a otra: compara proporciones, no valores.
