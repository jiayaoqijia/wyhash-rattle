// Copyright 2026 The bcrypt-rattle Authors
// Copyright 2026 The wyhash-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times hashing and random numbers. This file also compiles against the Rust crate `wyhash`, with which it compares:
// see README.md.

use crate::api::{fill_bytes, next_u64, seed_from_u64, wyhash, WyHash};
use std::hash::Hasher;
use std::hint::black_box;
use std::time::Instant;

fn line(name: &str, best: u64, rounds: u64) {
    let tenths = best * 10 / rounds;
    println!("{:<34} {:>8}.{} ns", name, tenths / 10, tenths % 10);
}

// The best of 9 runs of `rounds` calls.
macro_rules! time {
    ($name:expr, $rounds:expr, $body:expr) => {{
        let rounds: u64 = $rounds;
        let mut best = u64::MAX;
        for _ in 0..9 {
            let start = Instant::now();
            for _ in 0..rounds {
                $body;
            }
            best = best.min(start.elapsed().as_nanos() as u64);
        }
        line($name, best, rounds);
    }};
}

pub fn all() {
    let mut data = Vec::new();
    for i in 0..65536u32 {
        data.push((i * 7 + 3) as u8);
    }
    let seed = black_box(42u64);
    time!("wyhash, 8 bytes", 1_000_000, {
        black_box(wyhash(black_box(&data[..8]), seed));
    });
    time!("wyhash, 64 bytes", 1_000_000, {
        black_box(wyhash(black_box(&data[..64]), seed));
    });
    time!("wyhash, 1 KiB", 100_000, {
        black_box(wyhash(black_box(&data[..1024]), seed));
    });
    time!("wyhash, 64 KiB", 2_000, {
        black_box(wyhash(black_box(&data[..]), seed));
    });
    time!("WyHash, write 20 bytes and finish", 1_000_000, {
        let mut h = WyHash::with_seed(seed);
        h.write(black_box(&data[..20]));
        black_box(h.finish());
    });
    let mut g = seed_from_u64(seed);
    time!("WyRng::next_u64", 1_000_000, {
        black_box(next_u64(&mut g));
    });
    let mut buffer = Vec::new();
    for _ in 0..4096 {
        buffer.push(0u8);
    }
    time!("WyRng::fill_bytes, 4 KiB", 10_000, {
        fill_bytes(&mut g, &mut buffer);
        black_box(buffer[17]);
    });
}
