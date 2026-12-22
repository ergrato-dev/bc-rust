/// Carga de CPU artificial para generar un flamegraph interesante.
///
/// Simula tres "hot paths" con pesos distintos para que el flamegraph
/// muestre claramente cuál función consume más tiempo.

fn compute_primes(limit: u64) -> Vec<u64> {
    let mut primes = Vec::new();
    for n in 2..=limit {
        if is_prime(n) {
            primes.push(n);
        }
    }
    primes
}

fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    if n == 2 {
        return true;
    }
    if n % 2 == 0 {
        return false;
    }
    let mut i = 3;
    while i * i <= n {
        if n % i == 0 {
            return false;
        }
        i += 2;
    }
    true
}

fn factorial_sum(n: u64) -> u64 {
    (1..=n).fold(1u64, |acc, x| acc.saturating_mul(x))
}

fn hash_simple(data: &[u8]) -> u64 {
    let mut h: u64 = 5381;
    for &b in data {
        h = h.wrapping_mul(33).wrapping_add(b as u64);
    }
    h
}

fn main() {
    // Hot path 1: primos (dominante)
    let primes = compute_primes(100_000);
    println!("Primos hasta 100k: {}", primes.len());

    // Hot path 2: factoriales
    let sum: u64 = (1..=20).map(factorial_sum).sum();
    println!("Suma de factoriales 1..20: {sum}");

    // Hot path 3: hash
    let data: Vec<u8> = (0u8..=255).cycle().take(100_000).collect();
    let h = hash_simple(&data);
    println!("Hash de 100k bytes: {h}");

    println!("✓ Genera un flamegraph con: cargo flamegraph --bin cpu-load");
}
