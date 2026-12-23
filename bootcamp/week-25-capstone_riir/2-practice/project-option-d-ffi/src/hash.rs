//! Los algoritmos. Rust seguro: no sabe nada de C.

/// Hash FNV-1a de 64 bits, calculado a trozos.
pub struct Fnv1a {
    state: u64,
}

impl Fnv1a {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0100_0000_01b3;

    pub const fn new() -> Self {
        Fnv1a {
            state: Self::OFFSET,
        }
    }

    /// Añade datos. Trocear la entrada no cambia el resultado.
    pub fn update(&mut self, data: &[u8]) {
        todo!(
            "Por cada byte: XOR y después multiplicar por {:#x}",
            Self::PRIME
        )
    }

    pub const fn finish(&self) -> u64 {
        self.state
    }
}

/// CRC-32, el que usan ZIP, PNG y Ethernet.
pub fn crc32(data: &[u8]) -> u32 {
    /// Polinomio 0x04C11DB7 con los bits en orden inverso.
    const POLYNOMIAL: u32 = 0xEDB8_8320;
    todo!("Sigue el algoritmo del README con {POLYNOMIAL:#x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fnv(data: &[u8]) -> u64 {
        let mut hasher = Fnv1a::new();
        hasher.update(data);
        hasher.finish()
    }

    #[test]
    fn fnv1a_matches_the_published_values() {
        assert_eq!(fnv(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv(b"a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(fnv(b"foobar"), 0x8594_4171_f739_67e8);
    }

    #[test]
    fn fnv1a_can_be_fed_in_pieces() {
        let mut hasher = Fnv1a::new();
        hasher.update(b"foo");
        hasher.update(b"");
        hasher.update(b"bar");
        assert_eq!(hasher.finish(), fnv(b"foobar"));
    }

    #[test]
    fn crc32_matches_the_published_values() {
        assert_eq!(crc32(b""), 0);
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }
}
