// Copyright 2026 The bcrypt-rattle Authors
// Copyright 2026 The wyhash-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Checks published results, and then the cases of the file named on the command line, which tests/oracle wrote with
// what the Rust crate gives. Its first lines say how to read it.

mod published;
mod run;

// The library itself. tests/oracle has a thin layer over the Rust crate with the same names.
mod api {
    pub use wyhash::{wyhash, wyrng, WyHash, WyHasherBuilder, WyRng};

    pub fn seed_from_u64(seed: u64) -> WyRng {
        WyRng::seed_from_u64(seed)
    }
    pub fn from_seed(seed: [u8; 8]) -> WyRng {
        WyRng::from_seed(seed)
    }
    pub fn next_u32(g: &mut WyRng) -> u32 {
        g.next_u32()
    }
    pub fn next_u64(g: &mut WyRng) -> u64 {
        g.next_u64()
    }
    pub fn fill_bytes(g: &mut WyRng, dest: &mut [u8]) {
        g.fill_bytes(dest)
    }
}

// The field at `from`, and where the next one starts
fn field(data: &[u8], from: usize) -> (&[u8], usize) {
    let mut i = from;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        i += 1;
    }
    (&data[from..i], i + 1)
}

fn number(text: &[u8]) -> u64 {
    let mut value: u64 = 0;
    for &c in text {
        value = value.wrapping_mul(10).wrapping_add((c - b'0') as u64);
    }
    value
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let (wrong, all) = published::check();
    println!("published results: {} of {} right", all - wrong, all);
    let mut passed = 0;
    let mut failed = 0;
    let mut from = 0;
    while from < data.len() {
        let mut end = from;
        while data[end] != b'\n' {
            end += 1;
        }
        let line = &data[from..end];
        let mut bar = 0;
        while line[bar] != b'|' {
            bar += 1;
        }
        let want = &line[bar + 2..];
        let (kind, at) = field(line, 0);
        let (seed, at) = field(line, at);
        let got = if kind == b"h" {
            let (bytes, _) = field(line, at);
            run::hash(number(seed), &run::unhex(bytes))
        } else if kind == b"w" {
            let mut parts = Vec::new();
            let mut numbers = Vec::new();
            let mut at = at;
            while at < bar {
                let (part, next) = field(line, at);
                if part.len() > 0 && part[0] == b'n' {
                    numbers.push(number(&part[1..]));
                    parts.push(vec![0xffu8]);
                } else if part != b"-" {
                    parts.push(run::unhex(part));
                } else {
                    parts.push(Vec::new());
                }
                at = next;
                if at < line.len() && line[at] == b'|' {
                    break;
                }
            }
            run::writes(number(seed), &parts, &numbers)
        } else if kind == b"r" {
            let (count, _) = field(line, at);
            run::rng(number(seed), number(count) as usize)
        } else if kind == b"g" {
            let (len, _) = field(line, at);
            run::generator(number(seed), number(len) as usize)
        } else {
            let bytes = run::unhex(seed);
            let mut b = [0u8; 8];
            b.copy_from_slice(&bytes[..8]);
            run::seeded(b)
        };
        if got.as_bytes() == want {
            passed += 1;
        } else {
            failed += 1;
            if failed <= 10 {
                println!("wrong: {}", String::from_utf8_lossy(line));
                println!("  got: {}", got);
            }
        }
        from = end + 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed > 0 || wrong > 0 || passed == 0 {
        std::process::exit(1);
    }
}
