# 🦀 Semana 24: `no_std` e Intro a Embedded

## 📋 Información General

| Campo | Detalle |
|-------|---------|
| **Semana** | 24 de 25 |
| **Tema** | Rust sin sistema operativo: `#![no_std]`, `heapless` y HAL |
| **Duración** | 4 horas |
| **Nivel** | Avanzado — Fase de Sistemas y Performance |
| **Requisitos** | Semanas 08 (traits), 16 (concurrencia) y 19 (`unsafe`). No hace falta ninguna placa |

---

## 🎯 Objetivos de Aprendizaje

1. **Distinguir** qué aportan `core`, `alloc` y `std`
2. **Escribir** una librería `no_std` y comprobar que compila para un microcontrolador
3. **Compartir** datos con una interrupción sin `static mut`
4. **Usar** colecciones de capacidad fija y tratar el caso «no cabe»
5. **Definir** qué hace el equipo ante un `panic!`
6. **Probar** la lógica de un firmware sin el hardware, gracias a los traits

---

## 📚 Contenido

| Bloque | Contenido | Tiempo |
|--------|-----------|--------|
| [Teoría](1-theory/README.md) | `core`, panics, `heapless`, HAL y RTIC | 60 min |
| [Práctica 01](2-practice/practice-01-no-std-lib/README.md) | Librería sin `std` ni panics | 30 min |
| [Práctica 02](2-practice/practice-02-core-primitivos/README.md) | Contador atómico y pila fija | 30 min |
| [Práctica 03](2-practice/practice-03-heapless/README.md) | Buffer de temperaturas | 25 min |
| [Práctica 04](2-practice/practice-04-panic-handler/README.md) | Errores y panic handler | 30 min |
| [Proyecto](2-practice/project-firmware-sim/README.md) | Núcleo de un firmware | 65 min |

- [Glosario](5-glossary/README.md)
- [Recursos](4-resources/RECURSOS.md)
- [Rúbrica de evaluación](RUBRICA_EVALUACION.md)

---

## 🛠️ Preparación

El target ARM está en `rust-toolchain.toml`: `rustup` lo instala la primera vez que usas `cargo` en el repositorio. Si trabajas con Docker, reconstruye la imagen:

```bash
docker compose build rust-dev
```
