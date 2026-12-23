# Proyecto — Núcleo de un firmware

## 🎯 Objetivo

Escribir el núcleo de un firmware sin heap y probarlo en tu máquina, sin el hardware.

## 📋 Instrucciones

Un sensor avisa por interrupción de cada muestra. El firmware enciende una alarma si la media de las últimas 4 supera un umbral, y un botón la silencia.

```text
interrupción ──on_interrupt──▶ cola de 8 eventos ──run_pending──▶ handle ──▶ alarma
```

| Pieza | Qué hace |
|-------|----------|
| `SampleWindow::add` | Guarda la muestra, con máscara de 12 bits. Llena, descarta la más antigua |
| `SampleWindow::average_x100` | Media en punto fijo: 12,34 es `1234` |
| `Firmware::on_interrupt` | Solo encola: una interrupción debe durar lo mínimo |
| `Firmware::run_pending` | Procesa todos los eventos y devuelve cuántos |
| `Firmware::handle` | `Sample`: actualiza la alarma. `ButtonPressed`: la apaga y olvida las muestras |

La alarma es un tipo genérico `P: OutputPin`. En el equipo sería un pin del HAL; en los tests es `FakePin`, que anota su nivel. Así se prueba la lógica sin placa.

Cuando los tests pasen, **amplía el proyecto** con el dominio que te asigne el instructor: añade al menos un tipo de evento y una segunda salida, con sus tests.

## 🛠️ Cómo probar

```bash
# Los tests se ejecutan en tu máquina
cargo test -p project-firmware-sim

# Y la librería debe compilar para un microcontrolador, sin sistema operativo
cargo build -p project-firmware-sim --target thumbv7em-none-eabihf
```

## ✅ Criterios de Aceptación

- [ ] Los tests pasan y compila para `thumbv7em-none-eabihf`
- [ ] No usa `alloc`, `unsafe` ni coma flotante
- [ ] Ningún evento se pierde en silencio: con la cola llena, vuelve a quien llama
- [ ] La ampliación tiene un evento y una salida nuevos, con tests
- [ ] `cargo clippy` sin avisos

## 💡 Pistas

- `heapless::Deque` tiene `is_full`, `pop_front` y `push_back`.
- 4 muestras de 4095 suman 16 380; multiplicadas por 100 ya no caben en `u16`.
- `checked_div` devuelve `None` al dividir entre 0.
- Compara la media y el umbral en la misma escala: multiplica el umbral por 100.
