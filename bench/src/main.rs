// Copyright 2026 The bcrypt-rattle Authors
// Copyright 2026 The wyhash-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

// The library itself. bench/rust has a thin layer over the Rust crate with the same names.
mod api {
    pub use wyhash::{wyhash, WyHash, WyRng};

    pub fn seed_from_u64(seed: u64) -> WyRng {
        WyRng::seed_from_u64(seed)
    }
    pub fn next_u64(g: &mut WyRng) -> u64 {
        g.next_u64()
    }
    pub fn fill_bytes(g: &mut WyRng, dest: &mut [u8]) {
        g.fill_bytes(dest)
    }
}

fn main() {
    times::all();
}
