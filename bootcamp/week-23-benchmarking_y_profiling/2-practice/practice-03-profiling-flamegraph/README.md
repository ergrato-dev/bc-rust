# Práctica 03 — Profiling con Flamegraph

## 🎯 Objetivo
Encontrar con un flamegraph la función que hace lento un programa, y arreglarla.

## 📋 Instrucciones

El programa funciona, pero tarda más de lo que debería. Sin mirar aún el código con detalle:

1. Apunta tu apuesta: ¿qué función crees que gasta más tiempo?
2. Genera el flamegraph y compruébalo
3. Optimiza **solo** esa función
4. Genera otro flamegraph y compara los tiempos

## 🛠️ Cómo generar el flamegraph

La imagen del bootcamp trae `perf` y `cargo-flamegraph`. Leer los contadores de la CPU necesita un permiso que
Docker no da por defecto. Desde la raíz del repositorio:

```bash
docker compose run --rm --cap-add PERFMON rust-dev
```

Y dentro del contenedor:

```bash
cd bootcamp/week-23-benchmarking_y_profiling/2-practice/practice-03-profiling-flamegraph
CARGO_PROFILE_RELEASE_DEBUG=true cargo flamegraph --bin cpu-load
```

Abre `flamegraph.svg` en el navegador: cada bloque responde al clic.

## ✅ Criterios de Aceptación

- [ ] Tienes el flamegraph de antes y el de después
- [ ] `cargo test` sigue pasando (3 tests)
- [ ] La salida del programa no ha cambiado
- [ ] La función que optimizaste ya no es la más ancha
- [ ] Sabes decir qué porcentaje ocupaba y cuántas veces más rápido es ahora el programa

## 💡 Pistas

- `CARGO_PROFILE_RELEASE_DEBUG=true` conserva los nombres de las funciones sin quitar optimizaciones
- Lo que importa es el ancho, no la altura ni el color
- Si una función parece inocente, pregúntate cuántas veces se ejecuta lo que hay dentro de su bucle
