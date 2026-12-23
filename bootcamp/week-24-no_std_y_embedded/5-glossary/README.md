# Glosario — Semana 24: `no_std` e Embedded

| Término | Definición |
|---------|-----------|
| **`#![no_std]`** | Atributo para que un crate no use `std` por defecto. Queda `core` y, si se pide, `alloc` |
| **`core`** | Parte de la biblioteca estándar que no necesita heap ni sistema operativo |
| **`alloc`** | Parte de la biblioteca estándar con `Vec`, `Box` y `String`. Necesita un allocator |
| **`#[global_allocator]`** | Atributo para registrar un allocator de memoria personalizado |
| **`panic = "abort"`** | Opción para terminar sin recorrer la pila. No sustituye a `#[panic_handler]` |
| **`#[panic_handler]`** | Función que se ejecuta en un `panic!` sin `std`. Solo puede haber una por programa |
| **heapless** | Crate con estructuras de datos de capacidad fija en compile-time (sin heap) |
| **`heapless::Vec<T, N>`** | Vector de hasta `N` elementos, guardados dentro del propio valor |
| **`heapless::spsc::Queue`** | Cola con un solo productor y un solo consumidor. Caben `N - 1` elementos |
| **HAL** | Hardware Abstraction Layer — implementa los traits de `embedded-hal` para una familia de equipos |
| **embedded-hal** | Traits comunes para los periféricos: pines, SPI, I2C, PWM y esperas |
| **RTIC** | Real-Time Interrupt-driven Concurrency — framework de tareas con prioridades, activadas por interrupciones |
| **probe-rs** | Herramienta para grabar y depurar microcontroladores |
| **defmt** | Mensajes compactos: el equipo envía un número y el ordenador recupera el texto |
| **RTT** | Real-Time Transfer — mensajes a través de la memoria del equipo, que lee la sonda |
| **ISR** | Interrupt Service Routine — función que ejecuta el hardware cuando ocurre un evento |
| **bare metal** | Programación directa sobre el hardware, sin sistema operativo |
| **PAC** | Peripheral Access Crate — acceso con tipos a los registros de un equipo |
| **Punto fijo** | Guardar decimales en un entero con una escala conocida: 12,34 como `1234` |
| **Embassy** | Framework para usar `async` / `await` en microcontroladores |
