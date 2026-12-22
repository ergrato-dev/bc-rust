//! Simulación de firmware embebido con cola de eventos y buffer de sensores.
//!
//! Usa solo `core::` y `heapless` — sin allocación dinámica.
#![no_std]

use heapless::spsc::Queue;
use heapless::Vec;

/// Tipos de evento del sistema.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    ButtonPressed,
    SensorReady(u16),
    Timeout,
    ErrorHardware,
    Reset,
}

/// Cola de eventos — capacidad máxima 16, comunicación entre "ISR" y main loop.
pub struct EventQueue {
    // `Queue<T, N>` guarda N - 1 elementos: 17 da capacidad para 16
    queue: Queue<Event, 17>,
}

impl EventQueue {
    /// Crea una cola de eventos vacía.
    pub fn new() -> Self {
        EventQueue {
            queue: Queue::new(),
        }
    }

    /// Encola un evento (llamado desde "ISR"). Retorna `Err` si la cola está llena.
    pub fn send(&mut self, event: Event) -> Result<(), Event> {
        self.queue.enqueue(event)
    }

    /// Desencola el próximo evento (llamado desde el main loop).
    pub fn receive(&mut self) -> Option<Event> {
        self.queue.dequeue()
    }

    /// Retorna el número de eventos pendientes.
    pub fn pending(&self) -> usize {
        self.queue.len()
    }
}

impl Default for EventQueue {
    fn default() -> Self {
        Self::new()
    }
}

/// Buffer circular de lecturas de un sensor ADC (12 bits, max 32 muestras).
pub struct BufferAdc {
    samples: Vec<u16, 32>,
}

impl BufferAdc {
    /// Crea un buffer vacío.
    pub fn new() -> Self {
        BufferAdc {
            samples: Vec::new(),
        }
    }

    /// Agrega una muestra (valor 0–4095). Retorna `Err` si el buffer está lleno.
    pub fn add(&mut self, sample: u16) -> Result<(), ()> {
        self.samples.push(sample & 0x0FFF).map_err(|_| ())
    }

    /// Calcula el promedio de las muestras en punto fijo (×100 para 2 decimales).
    pub fn average_fp(&self) -> Option<u32> {
        if self.samples.is_empty() {
            return None;
        }
        let sum: u32 = self.samples.iter().map(|&x| x as u32).sum();
        Some(sum * 100 / self.samples.len() as u32)
    }

    /// Retorna el número de muestras almacenadas.
    pub fn len(&self) -> usize {
        self.samples.len()
    }

    /// Retorna `true` si no hay muestras.
    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }
}

impl Default for BufferAdc {
    fn default() -> Self {
        Self::new()
    }
}

// Una librería `no_std` no define `#[panic_handler]`: lo hace una sola vez el
// binario final (ver practice-04-panic-handler).

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_send_receive() {
        let mut queue = EventQueue::new();
        queue.send(Event::ButtonPressed).unwrap();
        queue.send(Event::SensorReady(1234)).unwrap();
        assert_eq!(queue.pending(), 2);
        assert_eq!(queue.receive(), Some(Event::ButtonPressed));
        assert_eq!(queue.receive(), Some(Event::SensorReady(1234)));
        assert_eq!(queue.receive(), None);
    }

    #[test]
    fn full_queue_returns_err() {
        let mut queue = EventQueue::new();
        for _ in 0..16 {
            queue.send(Event::Timeout).unwrap();
        }
        assert!(queue.send(Event::Reset).is_err());
    }

    #[test]
    fn adc_average() {
        let mut buf = BufferAdc::new();
        buf.add(100).unwrap();
        buf.add(200).unwrap();
        buf.add(300).unwrap();
        // promedio = 200, × 100 = 20000
        assert_eq!(buf.average_fp(), Some(20000));
    }

    #[test]
    fn adc_mask_12bits() {
        let mut buf = BufferAdc::new();
        buf.add(0xFFFF).unwrap(); // se enmasca a 0x0FFF = 4095
        assert_eq!(buf.samples[0], 4095);
    }
}
