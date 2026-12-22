// Copyright 2026 The bcrypt-rattle Authors
// Copyright 2026 The wyhash-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes cases for the vector test, each with what the Rust crate `wyhash` gives. One case a line, numbers in decimal
// and bytes in hex:
//
//   h SEED BYTES | RESULT          the hash of the bytes: `wyhash`, a hasher, and a hasher from a builder
//   w SEED PART... | RESULT        a hasher after each write; `-` is an empty slice, and `nNUMBER` is a `write_u64`
//   r SEED COUNT | RESULT          `wyrng` that many times, and the seed after
//   g SEED LEN | RESULT            a generator: `next_u32`, `next_u64`, `fill_bytes` of LEN bytes, `next_u64`
//   s BYTES | RESULT               a generator from 8 bytes, and its first number

mod api;
#[path = "../../vector_test/src/run.rs"]
mod run;

use run::hex;
use std::io::Write;

struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    // Random bytes, or all 0, all 255 or counting up
    fn bytes(&mut self, n: usize) -> Vec<u8> {
        match self.below(6) {
            0 => vec![0; n],
            1 => vec![255; n],
            2 => (0..n).map(|i| i as u8).collect(),
            _ => (0..n).map(|_| self.next() as u8).collect(),
        }
    }
    fn seed(&mut self) -> u64 {
        match self.below(5) {
            0 => 0,
            1 => u64::MAX,
            2 => self.below(16),
            _ => self.next(),
        }
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("name the file to write");
    let mut out = std::io::BufWriter::new(std::fs::File::create(&path).unwrap());
    let mut r = Random(0x7779686173682d72);
    // Every length up to 300, three times, and some longer
    for len in (0..=300).chain([511, 512, 513, 1000, 4095, 4096, 65536, 100_000]) {
        let times = if len <= 300 { 3 } else { 1 };
        for _ in 0..times {
            let seed = r.seed();
            let bytes = r.bytes(len);
            writeln!(out, "h {} {} | {}", seed, hex(&bytes), run::hash(seed, &bytes)).unwrap();
        }
    }
    // Several writes, some empty and some numbers
    for _ in 0..1000 {
        let seed = r.seed();
        let count = 1 + r.below(6) as usize;
        let mut line = format!("w {}", seed);
        let mut parts = Vec::new();
        let mut numbers = Vec::new();
        for _ in 0..count {
            match r.below(5) {
                0 => {
                    line.push_str(" -");
                    parts.push(Vec::new());
                }
                1 => {
                    let n = r.next();
                    line.push_str(&format!(" n{}", n));
                    numbers.push(n);
                    parts.push(vec![0xff]);
                }
                _ => {
                    let len = 1 + r.below(70) as usize;
                    let mut bytes = r.bytes(len);
                    if bytes.len() == 1 && bytes[0] == 0xff {
                        bytes[0] = 0xfe;
                    }
                    line.push_str(&format!(" {}", hex(&bytes)));
                    parts.push(bytes);
                }
            }
        }
        writeln!(out, "{} | {}", line, run::writes(seed, &parts, &numbers)).unwrap();
    }
    // The random numbers
    for _ in 0..500 {
        let seed = r.seed();
        let count = 1 + r.below(20) as usize;
        writeln!(out, "r {} {} | {}", seed, count, run::rng(seed, count)).unwrap();
    }
    for len in (0..=70).chain([100, 255, 256, 1000]) {
        let seed = r.seed();
        writeln!(out, "g {} {} | {}", seed, len, run::generator(seed, len)).unwrap();
    }
    for _ in 0..200 {
        let bytes = r.bytes(8);
        let mut b = [0u8; 8];
        b.copy_from_slice(&bytes);
        writeln!(out, "s {} | {}", hex(&bytes), run::seeded(b)).unwrap();
    }
}
