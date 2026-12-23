//! Práctica 03: Encontrar el cuello de botella con un flamegraph
//!
//! El programa resume un registro de visitas. Es correcto, pero más lento de lo
//! que debería. No lo cambies hasta haber visto el flamegraph.
//!
//! `#[inline(never)]` conserva cada función como un bloque del flamegraph.

/// Una línea del registro: `hora usuario bytes`.
#[derive(Debug)]
struct Visit {
    hour: usize,
    user: String,
    bytes: u64,
}

#[inline(never)]
fn generate_log(lines: usize) -> String {
    let mut x = 12345_u64;
    let mut log = String::new();
    for _ in 0..lines {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
        let r = x >> 33;
        let line = format!("{} user{:05} {}\n", r % 24, r % 20_011, r % 5_000);
        log.push_str(&line);
    }
    log
}

#[inline(never)]
fn parse(log: &str) -> Vec<Visit> {
    log.lines()
        .filter_map(|line| {
            let mut parts = line.split(' ');
            Some(Visit {
                hour: parts.next()?.parse().ok()?,
                user: parts.next()?.to_string(),
                bytes: parts.next()?.parse().ok()?,
            })
        })
        .collect()
}

#[inline(never)]
fn total_bytes(visits: &[Visit]) -> u64 {
    visits.iter().map(|visit| visit.bytes).sum()
}

#[inline(never)]
fn busiest_hour(visits: &[Visit]) -> Option<usize> {
    let mut count = [0; 24];
    for visit in visits {
        count[visit.hour] += 1;
    }
    (0..24)
        .filter(|&hour| count[hour] > 0)
        .max_by_key(|&hour| count[hour])
}

#[inline(never)]
fn unique_users(visits: &[Visit]) -> usize {
    let mut seen: Vec<&str> = Vec::new();
    for visit in visits {
        if !seen.contains(&visit.user.as_str()) {
            seen.push(&visit.user);
        }
    }
    seen.len()
}

fn main() {
    let log = generate_log(60_000);
    let visits = parse(&log);
    println!("Visitas:          {}", visits.len());
    println!("Bytes:            {}", total_bytes(&visits));
    println!("Hora con más:     {:?}", busiest_hour(&visits));
    println!("Usuarios únicos:  {}", unique_users(&visits));
}

// Deben seguir pasando después de optimizar.
#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "9 ana 100\n10 luis 50\nlínea rota\n10 ana 25\n";

    #[test]
    fn parse_skips_broken_lines() {
        assert_eq!(parse(LOG).len(), 3);
    }

    #[test]
    fn summary_is_correct() {
        let visits = parse(LOG);
        assert_eq!(total_bytes(&visits), 175);
        assert_eq!(busiest_hour(&visits), Some(10));
        assert_eq!(unique_users(&visits), 2);
    }

    #[test]
    fn empty_log() {
        assert_eq!(busiest_hour(&[]), None);
        assert_eq!(unique_users(&[]), 0);
    }
}
