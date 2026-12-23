//! Práctica 03: Colecciones de capacidad fija con `heapless`
#![no_std]

use heapless::{String, Vec};

/// Lecturas que caben en el buffer.
pub const CAPACITY: usize = 16;

/// Buffer de temperaturas en grados Celsius.
#[derive(Debug, Default)]
pub struct TemperatureBuffer {
    readings: Vec<f32, CAPACITY>,
}

impl TemperatureBuffer {
    /// Crea un buffer vacío.
    pub const fn new() -> Self {
        TemperatureBuffer {
            readings: Vec::new(),
        }
    }

    /// Añade una lectura. Si no cabe, la devuelve en el error.
    pub fn add(&mut self, celsius: f32) -> Result<(), f32> {
        todo!("push ya devuelve el valor que no cabe")
    }

    /// Media de las lecturas, o `None` si no hay ninguna.
    pub fn average(&self) -> Option<f32> {
        todo!("Trata aparte el buffer vacío")
    }

    /// Lectura mínima y máxima, o `None` si no hay ninguna.
    pub fn range(&self) -> Option<(f32, f32)> {
        todo!("f32 no implementa Ord: usa f32::min y f32::max")
    }

    /// Resumen para una pantalla de 20 caracteres, como `18.5C (17.0..20.0)`.
    ///
    /// Sin lecturas, devuelve `sin datos`. Si el texto no cabe, devuelve error.
    pub fn summary(&self) -> Result<String<20>, core::fmt::Error> {
        todo!("Usa write! sobre un String<20> y propaga su error")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn buffer(readings: &[f32]) -> TemperatureBuffer {
        let mut buffer = TemperatureBuffer::new();
        for &reading in readings {
            buffer.add(reading).unwrap();
        }
        buffer
    }

    #[test]
    fn full_buffer_returns_the_reading() {
        let mut buffer = buffer(&[20.0; CAPACITY]);
        assert_eq!(buffer.add(99.0), Err(99.0));
    }

    #[test]
    fn average_and_range() {
        let buffer = buffer(&[20.0, -4.0, 26.0]);
        assert_eq!(buffer.average(), Some(14.0));
        assert_eq!(buffer.range(), Some((-4.0, 26.0)));
    }

    #[test]
    fn empty_buffer_has_no_statistics() {
        let buffer = TemperatureBuffer::new();
        assert_eq!(buffer.average(), None);
        assert_eq!(buffer.range(), None);
        assert_eq!(buffer.summary().unwrap(), "sin datos");
    }

    #[test]
    fn summary_has_one_decimal() {
        assert_eq!(
            buffer(&[17.0, 20.0]).summary().unwrap(),
            "18.5C (17.0..20.0)"
        );
    }

    #[test]
    fn long_summary_is_an_error() {
        assert!(buffer(&[-1000.0, 5000.0]).summary().is_err());
    }
}
