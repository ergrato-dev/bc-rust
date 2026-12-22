//! Uso de `heapless` para estructuras de datos sin allocación dinámica.
#![no_std]

use heapless::{String, Vec};

/// Buffer de temperatura con capacidad máxima de 16 lecturas.
pub struct BufferTemperatura {
    readings: Vec<f32, 16>,
}

impl BufferTemperatura {
    /// Crea un buffer vacío.
    pub fn new() -> Self {
        BufferTemperatura {
            readings: Vec::new(),
        }
    }

    /// Agrega una lectura. Retorna `Err(())` si el buffer está lleno.
    pub fn add(&mut self, temp: f32) -> Result<(), ()> {
        self.readings.push(temp).map_err(|_| ())
    }

    /// Calcula el promedio de las lecturas.
    pub fn average(&self) -> Option<f32> {
        if self.readings.is_empty() {
            return None;
        }
        let sum: f32 = self.readings.iter().sum();
        Some(sum / self.readings.len() as f32)
    }

    /// Retorna la temperatura mínima.
    pub fn minimum(&self) -> Option<f32> {
        self.readings
            .iter()
            .copied()
            .reduce(f32::min)
    }

    /// Retorna la temperatura máxima.
    pub fn maximum(&self) -> Option<f32> {
        self.readings
            .iter()
            .copied()
            .reduce(f32::max)
    }

    /// Retorna el número de lecturas almacenadas.
    pub fn len(&self) -> usize {
        self.readings.len()
    }

    /// Retorna `true` si el buffer está vacío.
    pub fn is_empty(&self) -> bool {
        self.readings.is_empty()
    }

    /// Retorna `true` si el buffer está lleno.
    pub fn is_full(&self) -> bool {
        self.readings.is_full()
    }
}

impl Default for BufferTemperatura {
    fn default() -> Self {
        Self::new()
    }
}

/// Formatea un número en una cadena `heapless::String<32>`.
pub fn format_temp(temp: f32) -> String<32> {
    let mut s: String<32> = String::new();
    // Usamos formato manual simple ya que write! requiere std en algunos contextos.
    // En un sistema real se usaría `ufmt` o `defmt`.
    let integer = temp as i32;
    let decimal = ((temp - integer as f32) * 10.0).abs() as u32;
    let _ = core::fmt::write(
        &mut s,
        format_args!("{integer}.{decimal}C"),
    );
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buffer_average() {
        let mut buf = BufferTemperatura::new();
        buf.add(20.0).unwrap();
        buf.add(22.0).unwrap();
        buf.add(24.0).unwrap();
        let avg = buf.average().unwrap();
        assert!((avg - 22.0).abs() < 0.001);
    }

    #[test]
    fn full_buffer_returns_err() {
        let mut buf = BufferTemperatura::new();
        for i in 0..16 {
            buf.add(i as f32).unwrap();
        }
        assert!(buf.is_full());
        assert!(buf.add(99.0).is_err());
    }

    #[test]
    fn min_max_correct() {
        let mut buf = BufferTemperatura::new();
        for t in [15.0f32, 22.0, 30.0, 10.0, 25.0] {
            buf.add(t).unwrap();
        }
        assert_eq!(buf.minimum(), Some(10.0));
        assert_eq!(buf.maximum(), Some(30.0));
    }
}
