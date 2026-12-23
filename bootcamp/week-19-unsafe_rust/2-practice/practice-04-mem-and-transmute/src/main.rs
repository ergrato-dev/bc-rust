//! Práctica 04: `std::mem`

use std::mem;

// --- Ejercicio 1: tamaño y alineación ---

/// Con `repr(C)` los campos conservan este orden, con relleno donde haga falta.
#[repr(C)]
pub struct Padded {
    pub a: u8,
    pub b: u32,
    pub c: u8,
}

/// Los mismos campos, de mayor a menor alineación.
#[repr(C)]
pub struct Compact {
    pub b: u32,
    pub a: u8,
    pub c: u8,
}

/// Bytes que ocupa cada struct. Calcúlalos a mano antes de ejecutar los tests.
pub const PADDED_SIZE: usize = 0; // TODO
pub const COMPACT_SIZE: usize = 0; // TODO

// --- Ejercicio 2: transmute con validación ---

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Level {
    Low = 0,
    Medium = 1,
    High = 2,
}

impl Level {
    /// Convierte un byte recibido del exterior, o devuelve `None` si no es válido.
    pub fn from_byte(byte: u8) -> Option<Level> {
        todo!("Rechaza los bytes sin variante antes de usar transmute")
    }
}

// --- Ejercicio 3: sacar un valor de una referencia ---

/// Devuelve el mensaje y deja un String vacío en su lugar, sin clonar.
pub fn take_message(message: &mut String) -> String {
    todo!("mem::take o mem::replace")
}

// --- Ejercicio 4: forget y transferencia de propiedad ---

/// Entrega la memoria del Vec: puntero, longitud y capacidad.
///
/// Quien la recibe debe devolverla a `rebuild`; si no, es un memory leak.
pub fn into_parts(mut v: Vec<i32>) -> (*mut i32, usize, usize) {
    todo!("Guarda puntero, longitud y capacidad antes de mem::forget")
}

/// Reconstruye el Vec entregado por `into_parts`.
///
/// # Safety
/// Los tres valores vienen de una misma llamada a `into_parts`, y solo se usan
/// una vez.
pub unsafe fn rebuild((ptr, len, capacity): (*mut i32, usize, usize)) -> Vec<i32> {
    todo!("Vec::from_raw_parts")
}

fn main() {
    println!("u8: {} byte, alineación {}", size_of::<u8>(), align_of::<u8>());
    println!("u64: {} bytes, alineación {}", size_of::<u64>(), align_of::<u64>());
    println!("Padded: {}, Compact: {}", size_of::<Padded>(), size_of::<Compact>());

    println!("{:?} {:?}", Level::from_byte(1), Level::from_byte(200));

    let mut message = String::from("hola");
    let taken = take_message(&mut message);
    println!("sacado: {taken:?}, queda: {message:?}");

    let parts = into_parts(vec![1, 2, 3]);
    // SAFETY: `parts` viene de into_parts y se usa una sola vez.
    println!("reconstruido: {:?}", unsafe { rebuild(parts) });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_are_predicted() {
        assert_eq!(PADDED_SIZE, size_of::<Padded>());
        assert_eq!(COMPACT_SIZE, size_of::<Compact>());
    }

    #[test]
    fn valid_bytes() {
        assert_eq!(Level::from_byte(0), Some(Level::Low));
        assert_eq!(Level::from_byte(1), Some(Level::Medium));
        assert_eq!(Level::from_byte(2), Some(Level::High));
    }

    #[test]
    fn invalid_bytes_are_rejected() {
        assert_eq!(Level::from_byte(3), None);
        assert_eq!(Level::from_byte(u8::MAX), None);
    }

    #[test]
    fn take_leaves_empty_string() {
        let mut message = String::from("hola");
        assert_eq!(take_message(&mut message), "hola");
        assert_eq!(message, "");
    }

    #[test]
    fn parts_roundtrip() {
        let original = vec![1, 2, 3];
        let address = original.as_ptr();
        let parts = into_parts(original);
        // SAFETY: `parts` viene de into_parts y se usa una sola vez.
        let rebuilt = unsafe { rebuild(parts) };
        assert_eq!(rebuilt, [1, 2, 3]);
        assert_eq!(rebuilt.as_ptr(), address, "no debe copiar los datos");
    }
}
