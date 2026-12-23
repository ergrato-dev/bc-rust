//! Práctica 01: Una librería sin biblioteca estándar
//!
//! Sin `Vec` ni `String`: los resultados son números, partes de la entrada o
//! texto escrito en un buffer que pone quien llama.
#![no_std]

/// Suma de comprobación: XOR de todos los bytes.
pub fn checksum(data: &[u8]) -> u8 {
    data.iter().fold(0, |acc, byte| acc ^ byte)
}

/// Valor mínimo y máximo, o `None` si no hay datos.
pub fn min_max(data: &[i32]) -> Option<(i32, i32)> {
    todo!("Recorre los datos una sola vez")
}

/// Escribe `value` en hexadecimal, con 4 cifras, y devuelve el texto.
pub fn to_hex(value: u16, buffer: &mut [u8; 4]) -> &str {
    todo!("Escribe cada cifra en su byte y usa core::str::from_utf8")
}

/// Primer byte de una trama.
pub const START: u8 = 0x7E;

/// Extrae el contenido de una trama, sin copiarlo.
///
/// Formato: [`START`], longitud, contenido y [`checksum`] del contenido.
/// Devuelve `None` si la trama está incompleta o es incorrecta.
pub fn parse_frame(frame: &[u8]) -> Option<&[u8]> {
    todo!("Usa get y split_at_checked: indexar puede entrar en panic")
}

// Los tests se ejecutan en tu máquina, que sí tiene `std`.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn min_max_in_one_pass() {
        assert_eq!(min_max(&[5, -3, 8, 1]), Some((-3, 8)));
        assert_eq!(min_max(&[7]), Some((7, 7)));
        assert_eq!(min_max(&[]), None);
    }

    #[test]
    fn hex_keeps_leading_zeros() {
        let mut buffer = [0; 4];
        assert_eq!(to_hex(0x0A3F, &mut buffer), "0A3F");
        assert_eq!(to_hex(0, &mut buffer), "0000");
    }

    #[test]
    fn frame_returns_its_content() {
        assert_eq!(
            parse_frame(&[START, 2, 0x10, 0x01, 0x11]),
            Some(&[0x10, 0x01][..])
        );
        assert_eq!(parse_frame(&[START, 0, 0]), Some(&[][..]));
    }

    #[test]
    fn broken_frames_are_rejected() {
        let broken: [&[u8]; 6] = [
            &[],
            &[START],
            &[0x00, 1, 5, 5],    // no empieza por START
            &[START, 1, 5, 4],   // checksum incorrecto
            &[START, 200, 5, 5], // promete más datos de los que hay
            &[START, 1, 5],      // falta el checksum
        ];
        for frame in broken {
            assert_eq!(parse_frame(frame), None, "{frame:?}");
        }
    }
}
