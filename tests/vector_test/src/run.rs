// Copyright 2026 The wyhash-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// One case and its result as text. tests/oracle runs the same code over the Rust crate, and vector_test over this
// library, so the two texts are equal when the two give the same results.

use crate::api::{fill_bytes, from_seed, next_u32, next_u64, seed_from_u64, wyhash, wyrng, WyHash, WyHasherBuilder};
use std::hash::{BuildHasher, Hasher};

pub fn hex(bytes: &[u8]) -> String {
    let digits = b"0123456789abcdef";
    let mut s = String::new();
    for &b in bytes {
        s.push(digits[(b / 16) as usize] as char);
        s.push(digits[(b % 16) as usize] as char);
    }
    s
}

fn nibble(c: u8) -> u8 {
    if c >= b'a' { c - b'a' + 10 } else { c - b'0' }
}

pub fn unhex(text: &[u8]) -> Vec<u8> {
    let mut v = Vec::new();
    let mut i = 0;
    while i + 1 < text.len() {
        v.push(nibble(text[i]) * 16 + nibble(text[i + 1]));
        i += 2;
    }
    v
}

/// The function, a hasher with one write, and a hasher from a builder with one write
pub fn hash(seed: u64, bytes: &[u8]) -> String {
    let mut one = WyHash::with_seed(seed);
    one.write(bytes);
    let mut built = WyHasherBuilder::new(seed).build_hasher();
    built.write(bytes);
    format!("{} {} {}", wyhash(bytes, seed), one.finish(), built.finish())
}

/// A hasher after several writes, and after each a `finish`. A part that starts with `n` is a number for `write_u64`.
pub fn writes(seed: u64, parts: &[Vec<u8>], numbers: &[u64]) -> String {
    let mut h = WyHash::with_seed(seed);
    let mut s = String::new();
    let mut k = 0;
    for part in parts {
        if part.len() == 1 && part[0] == 0xff && k < numbers.len() {
            h.write_u64(numbers[k]);
            k += 1;
        } else {
            h.write(part);
        }
        s.push_str(&format!("{} ", h.finish()));
    }
    s
}

/// `count` numbers of `wyrng`, and the seed after them
pub fn rng(seed: u64, count: usize) -> String {
    let mut seed = seed;
    let mut s = String::new();
    for _ in 0..count {
        let v = wyrng(&mut seed);
        s.push_str(&format!("{} ", v));
    }
    s.push_str(&format!("{}", seed));
    s
}

/// A generator: a `u32`, a `u64`, `len` bytes, and a `u64` after them
pub fn generator(seed: u64, len: usize) -> String {
    let mut g = seed_from_u64(seed);
    let a = next_u32(&mut g);
    let b = next_u64(&mut g);
    let mut bytes = Vec::new();
    for _ in 0..len {
        bytes.push(0u8);
    }
    fill_bytes(&mut g, &mut bytes);
    let c = next_u64(&mut g);
    format!("{} {} {} {}", a, b, hex(&bytes), c)
}

/// A generator from 8 bytes, and its first number
pub fn seeded(bytes: [u8; 8]) -> String {
    let mut g = from_seed(bytes);
    format!("{}", next_u64(&mut g))
}
