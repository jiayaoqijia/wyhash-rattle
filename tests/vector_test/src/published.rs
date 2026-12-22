// Copyright 2026 The wyhash-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Published results: the numbers in the Rust crate's examples and tests.

use wyhash::{wyhash, wyrng, WyHash, WyHasherBuilder, WyRng};

/// How many are wrong, of how many
pub fn check() -> (usize, usize) {
    let mut results = Vec::new();
    results.push(wyhash(&[0, 1, 2], 3) == 0xb0f9_4152_0b1a_d95d);
    let mut seed = 1;
    let v = wyrng(&mut seed);
    results.push(v == 0xcdef_1695_e1f8_ed2c);
    results.push(seed == 0xa076_1d64_78bd_6430);
    let mut h = WyHash::with_seed(3);
    h.write(&[0, 1, 2]);
    results.push(h.finish() == 0xb0f9_4152_0b1a_d95d);
    let mut d = WyHash::with_seed(0);
    d.write(&[0]);
    results.push(d.finish() == 0x8c73_a8ab_4659_6ae4);
    let mut b = WyHasherBuilder::new(0).build_hasher();
    b.write(&[0]);
    results.push(b.finish() == 0x8c73_a8ab_4659_6ae4);
    let mut g1 = WyRng::from_seed([0, 1, 2, 3, 4, 5, 6, 7]);
    results.push(g1.next_u64() == 0xd730_1357_74c6_ae31);
    let mut g2 = WyRng::seed_from_u64(3);
    results.push(g2.next_u64() == 0x03e9_9a77_2750_dcbe);
    let mut wrong = 0;
    for &ok in &results {
        if !ok {
            wrong += 1;
        }
    }
    (wrong, results.len())
}
