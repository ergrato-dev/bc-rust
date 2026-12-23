//! Práctica 04: Guardar el mensaje de un panic
//!
//! Sin sistema operativo nadie muestra el mensaje de un panic. Los equipos
//! reales lo guardan en memoria y lo envían al volver a arrancar.
#![no_std]

use core::fmt;

/// Errores de un sensor. El número es el código que se envía por radio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SensorError {
    /// El sensor no respondió a tiempo.
    Timeout = 1,
    /// Llegó un valor imposible.
    OutOfRange = 2,
}

impl SensorError {
    /// Código numérico del error.
    pub const fn code(self) -> u8 {
        self as u8
    }
}

impl fmt::Display for SensorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("Escribe un mensaje para cada variante")
    }
}

// TODO: implementa core::error::Error para SensorError. No necesita métodos.

/// Texto de hasta `N` bytes. Lo que no cabe se descarta.
pub struct CrashBuffer<const N: usize> {
    bytes: [u8; N],
    len: usize,
}

impl<const N: usize> CrashBuffer<N> {
    /// Crea un buffer vacío.
    pub const fn new() -> Self {
        CrashBuffer {
            bytes: [0; N],
            len: 0,
        }
    }

    /// Texto guardado.
    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.bytes[..self.len]).unwrap_or("mensaje dañado")
    }
}

impl<const N: usize> Default for CrashBuffer<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> fmt::Write for CrashBuffer<N> {
    /// Guarda lo que quepa de `s`, sin partir ningún carácter.
    ///
    /// Nunca falla: medio mensaje es mejor que ninguno.
    fn write_str(&mut self, s: &str) -> fmt::Result {
        todo!("Copia los bytes que quepan; str::floor_char_boundary evita partir")
    }
}

/// Solo existe al compilar para un target sin sistema operativo. En tu máquina,
/// `std` ya tiene el suyo.
#[cfg(target_os = "none")]
mod handler {
    use super::CrashBuffer;
    use core::panic::PanicInfo;

    static mut CRASH: CrashBuffer<256> = CrashBuffer::new();

    #[panic_handler]
    fn panic(_info: &PanicInfo) -> ! {
        // TODO: escribe info en CRASH. Usa &raw mut: una referencia a un
        // static mut es un error en la edición 2024.
        let _ = &raw mut CRASH;
        loop {
            core::hint::spin_loop();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::fmt::Write;

    #[test]
    fn errors_have_code_and_message() {
        assert_eq!(SensorError::Timeout.code(), 1);
        assert!(!SensorError::Timeout.to_string().is_empty());
        assert_ne!(
            SensorError::Timeout.to_string(),
            SensorError::OutOfRange.to_string()
        );
    }

    #[test]
    fn buffer_joins_writes() {
        let mut buffer = CrashBuffer::<32>::new();
        write!(buffer, "línea {}", 42).unwrap();
        buffer.write_str(": fallo").unwrap();
        assert_eq!(buffer.as_str(), "línea 42: fallo");
    }

    #[test]
    fn buffer_cuts_long_text() {
        let mut buffer = CrashBuffer::<4>::new();
        assert!(buffer.write_str("abc").is_ok());
        assert!(buffer.write_str("defg").is_ok());
        assert!(buffer.write_str("h").is_ok());
        assert_eq!(buffer.as_str(), "abcd");
    }

    #[test]
    fn buffer_never_splits_a_char() {
        // La ñ ocupa 2 bytes y solo queda 1
        let mut buffer = CrashBuffer::<3>::new();
        buffer.write_str("añ").unwrap();
        buffer.write_str("ñ").unwrap();
        assert_eq!(buffer.as_str(), "añ");
    }

    extern crate std;
    use std::string::ToString;
}
