// Copyright 2026 The wyhash-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The Rust crate, with the interface of this library: the methods of the generator as functions.

use rand_core::{RngCore, SeedableRng};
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
