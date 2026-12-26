# 📊 Rúbrica de Evaluación — Semana 24: `no_std` y Embedded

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

1. ¿Qué diferencia hay entre `core`, `alloc` y `std`? (5 pts)
2. `cargo test` pasa en tu máquina. ¿Por qué no demuestra que la librería sea `no_std`, y cómo lo compruebas? (5 pts)
3. ¿En qué se diferencian `#[panic_handler]` y `panic = "abort"`? (5 pts)
4. ¿Por qué una librería no debe definir `#[panic_handler]` ni `#[global_allocator]`? (5 pts)
5. ¿Qué ventaja y qué inconveniente tiene `heapless::Vec` frente a `alloc::vec::Vec`? (5 pts)
6. ¿Qué permite `embedded-hal` a quien escribe un driver y a quien lo prueba? (5 pts)

---

## ⚙️ Desempeño (40 pts)

| Práctica | Criterio | Puntos |
|----------|----------|--------|
| 01 | `parse_frame` rechaza toda trama incorrecta sin `panic!` | 10 pts |
| 02 | Contador sin ticks perdidos y pila que devuelve lo que no cabe | 10 pts |
| 03 | Buffer con estadísticas y resumen que trata el desbordamiento | 10 pts |
| 04 | Errores con `Display` y `Error`, y mensaje del `panic!` guardado | 10 pts |

Cada práctica debe pasar sus tests y compilar para `thumbv7em-none-eabihf`.

---

## 🏗️ Producto (30 pts): `project-firmware-sim`

| Criterio | Puntos |
|----------|--------|
| Los tests pasan y compila para `thumbv7em-none-eabihf` | 10 pts |
| Sin heap, `unsafe` ni coma flotante; ningún evento se pierde en silencio | 8 pts |
| Ampliación al dominio asignado: un evento y una salida nuevos, con tests | 8 pts |
| `cargo clippy` sin avisos y código formateado | 4 pts |
