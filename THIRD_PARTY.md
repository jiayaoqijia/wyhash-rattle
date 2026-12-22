# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## foldhash-rattle and bcrypt-rattle

By the same author, under the GNU General Public License, version 3. These files are adapted from
[foldhash-rattle](https://github.com/jiayaoqijia/foldhash-rattle) and
[bcrypt-rattle](https://github.com/jiayaoqijia/bcrypt-rattle), with their copyright lines:

| Files | Follow |
|:--|:--|
| `wymum`, `read64`, `read32` and `byte` in `wyhash/src/functions.rt`, `halves` and `one_byte` in `wyhash/proofs/Pieces.antt` | The folded multiply and the loads of foldhash-rattle, with their proofs |
| `tests/vector_test/src/main.rs`, `tests/oracle/src/main.rs`, `bench/src/times.rs`, the pages | The test program, the benchmark and the layout of the pages |

## The Rust crate `wyhash`

By Diego Barrios Romero, under the [MIT](licenses/wyhash/LICENSE-MIT) or [Apache-2.0](licenses/wyhash/LICENSE-APACHE)
license, as you choose.

| Files | Follow |
|:--|:--|
| `wyhash/specs/Lib.antt`, `wyhash/src` | The algorithm as `src/v1/functions.rs` writes it, the primes, the names and signatures of `src/v1`, and `fill_bytes` as `rand_core` 0.9 fills a slice |
| `tests/vector_test/src/published.rs` | The numbers in the crate's examples and tests |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it with `rand_core`. No copy of either is
in this repository.
