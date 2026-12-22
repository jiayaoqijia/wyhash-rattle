// Copyright 2026 The bcrypt-rattle Authors
// Copyright 2026 The wyhash-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../../tests/oracle/src/api.rs"]
#[allow(dead_code)]
mod api;
#[path = "../../src/times.rs"]
mod times;

fn main() {
    times::all();
}
