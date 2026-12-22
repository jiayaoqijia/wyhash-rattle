<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">wyhash-rattle</h1>

<p align="center">
  <strong>The fast hash wyhash, version 1, proved equal to a written definition</strong>
  <br />
  The Rust crate <a href="https://github.com/eldruin/wyhash-rs"><code>wyhash</code></a> rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20wyhash%200.6.0-2%2C686%20cases-blue" alt="tested against wyhash 0.6.0: 2,686 cases" /></a>
  <a href="#what-the-proofs-rest-on"><img src="https://img.shields.io/badge/resists%20attackers-no-red" alt="resists attackers: no" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/eldruin/wyhash-rs"><img src="https://img.shields.io/badge/port%20of-wyhash-dea584?logo=rust&amp;logoColor=white" alt="port of: wyhash" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!CAUTION]
> **wyhash is no defence against an attacker.** Anyone who knows the seed, or can learn it from the hashes, can make
> many keys with the same hash, and the random numbers are easy to predict. Use it for hash maps whose keys you trust,
> and for random numbers in simulations and tests. Nothing here is proved about how good the hash is, or about time.

> [!IMPORTANT]
> **What is only tested, and not proved:** that the definition here is wyhash version 1 as its author published it.
> It is written from the Rust crate's source, and the tests compare it with the crate and with the numbers in the
> crate's examples. The second wyhash of the crate, `final3`, isn't here at all.

wyhash is Wang Yi's hash of byte strings: blocks of 32 bytes, each folded into the seed by a multiplication of two
words to 128 bits. It is fast and simple, and its generator of random numbers, `wyrng`, is a single step of the same
kind. This library is version 1 of both, with the interface of the Rust crate: the functions, a hasher for the
standard library's maps, and a generator.

```rust
use std::hash::Hasher;
use wyhash::{wyhash, wyrng, WyHash};

assert!(wyhash(&[0, 1, 2], 3) == 0xb0f9_4152_0b1a_d95d);

let mut hasher = WyHash::with_seed(3);
hasher.write(&[0, 1, 2]);
assert!(hasher.finish() == 0xb0f9_4152_0b1a_d95d);

let mut seed = 1;
assert!(wyrng(&mut seed) == 0xcdef_1695_e1f8_ed2c);
assert!(seed == 0xa076_1d64_78bd_6430);
```

| Claim | Basis |
|:--|:--|
| `wyhash` is the definition's hash, for every byte string and seed | **Proved** |
| `WyHash` holds the seed so far and the number of bytes, and each `write` and `finish` does what the definition says | **Proved** |
| `std::hash::Hasher` and `BuildHasher` see the same: the standard library's contracts say what a key hashes to | **Proved** |
| `wyrng` and `WyRng` give the definition's numbers, and `fill_bytes` their bytes, the lowest first | **Proved** |
| Nothing reads or writes memory that it shouldn't, and no call panics | **Proved**, for every input |
| It gives the same results as the Rust crate, in 2,686 cases, and the numbers in its examples and tests | **Tested** |
| It is as fast as the Rust crate | **Measured**, on one machine: as fast or faster, except `next_u64`, which takes 1.1 ns and not 0.7 ns |
| The hash spreads keys well, or resists an attacker | **No**, see above |

**Related work.** The [wyhash](https://github.com/wangyi-fudan/wyhash) of Wang Yi is in C, and has newer versions.
This one has the interface of the Rust crate, and proofs that its numbers are those of the definition. The proofs
follow [foldhash-rattle](https://github.com/jiayaoqijia/foldhash-rattle), by the same author, which has the same folded
multiply.

## Features

- **The interface of `wyhash` 0.6.0, version 1**: `wyhash`, `wyrng`, `WyHash` with `with_seed`, `write` and `finish`,
  `WyHasherBuilder` with `new` and `build_hasher`, and `WyRng` with `next_u32`, `next_u64`, `fill_bytes`, `from_seed`
  and `seed_from_u64`, as methods.
- **Proved from a short definition** of about a hundred lines, which names the crate's functions.
- **Real contracts for `std::hash::Hasher`**, so a proof about a key in a map can say which number it hashes to.
- **No `unsafe`.**

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3, Rust and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more. Then, from a folder that has the checkout `rattle` built in it:

```bash
git clone https://github.com/jiayaoqijia/wyhash-rattle.git
cd wyhash-rattle

# Check every proof, and run the example
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/wyhash.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/wyhash.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take about a minute more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "wyhash_rattle")
local_path_override(module_name = "wyhash_rattle", path = "../wyhash-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@wyhash_rattle//wyhash",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on a
definition of wyhash version 1 on numbers and lists of bytes, [`wyhash/specs/Lib.antt`](wyhash/specs/Lib.antt). It
has about a hundred lines, and names the crate's functions. These are its main parts:

```
-- wymum: the product of two words has 128 bits, and its halves are joined by xor
mum a b = bit_xor (a * b % 2 ^ 64) (a * b / 2 ^ 64)

-- One block of 32 bytes, from `at` on
block at bytes seed =
    mum (bit_xor seed p0)
      (bit_xor (mum (bit_xor (word 8 at bytes) p1) (bit_xor (word 8 (at + 8) bytes) p2))
        (mum (bit_xor (word 8 (at + 16) bytes) p3) (bit_xor (word 8 (at + 24) bytes) p4)))

-- The blocks, then the seed xor p0, then the bytes that are left; then the length
core bytes seed = ... cond (eqb (len % 32) 0) mixed (tail (len / 32 * 32) (len % 32) bytes mixed)
wyhash bytes seed = mum (core bytes seed) (bit_xor (length bytes) p5)

-- The generator
rng_step seed = (seed + p0) % 2 ^ 64
rng_value seed = mum (bit_xor (rng_step seed) p1) (rng_step seed)
```

```mermaid
flowchart LR
    src["<b>wyhash/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>wyhash/specs</b><br/>wyhash as a definition"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>wyhash/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

A contract sees a `WyHash` as its seed so far and its size, a `WyHasherBuilder` and a `WyRng` as their seeds.

| Function | Promise |
|:--|:--|
| `wyhash` | `wyhash bytes seed` |
| `wyrng` | The number `rng_value seed`, and the seed moves to `rng_step seed` |
| `WyHash::with_seed`, `Default` | The seed, and size 0 |
| `WyHash::write` | `write bytes`: an empty slice xors the seed with p0, and any other goes through `core`, and adds its length to the size, as a word |
| `WyHash::finish` | `finish size seed`, and the hasher stays as it is |
| `Hasher` and `BuildHasher` | The same, through `state`, which the standard library's contracts use |
| `WyHasherBuilder::new`, `build_hasher` | A hasher with the builder's seed and size 0 |
| `WyRng::next_u64`, `next_u32` | `rng_value`, or its low half, and one step |
| `WyRng::fill_bytes` | Byte `i` is byte `i % 8` of number `i / 8`, and the generator takes as many steps as numbers were used |
| `WyRng::from_seed`, `seed_from_u64` | The 8 bytes as a number, the lowest first, or the number itself |

So a key written to a new `WyHash` hashes to `wyhash key seed`, if it isn't empty, and the
[example](example/src/main.rt) proves the hash of a record that takes two writes.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. Compare [`Lib.antt`](wyhash/specs/Lib.antt) with the crate's `src/v1/functions.rs`, and read the contracts of
  the functions that you use. No standard defines wyhash, and no proof computes the crate's numbers from the
  definition. The vector test checks them on the code.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

**The proofs say nothing about how good the hash is.** When one word of a folded multiply is 0, the product is 0
whatever the other word is, and bytes that make it so are easy to find for anyone who knows the seed. That is in the
definition, and is how wyhash works. A program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 257 | 140 | 266 |

The largest part of the proofs is on `fill_bytes`, which writes the 8 bytes of each number at once, and then a part of
one more. The hash itself
needed little more than the loop of blocks: each function has the shape of a part of the definition.

## Design

```mermaid
flowchart LR
    bytes["bytes"] --> blocks["<b>blocks of 32</b><br/>4 words, 3 folded multiplies"]
    seed["seed"] --> blocks
    blocks --> mix["seed xor p0"]
    mix --> tail["<b>the rest</b><br/>1 to 31 bytes,<br/>up to 4 words"]
    tail --> fin["<b>finish</b><br/>with the length and p5"]
    fin --> hash["hash<br/>64 bits"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class blocks,tail,fin step
    class hash done
```

The code follows the crate's: a loop over the blocks, one branch for each kind of tail, and `carrying_mul` for the
product of two words, which the compiler turns into one instruction. The rest of fewer than 8 bytes is read byte by
byte in the crate's own order, which isn't the order of the bytes.

## API

| Part | Available |
|:--|:--|
| Functions | `wyhash`, `wyrng` |
| `WyHash` | `with_seed`, `write`, `finish`, `Default`, `Hasher`, `Clone`, `Copy` |
| `WyHasherBuilder` | `new`, `build_hasher`, `Default`, `BuildHasher`, `Clone`, `Copy` |
| `WyRng` | `next_u32`, `next_u64`, `fill_bytes`, `from_seed`, `seed_from_u64`, `Default`, `Clone`, `Copy` |

### What is missing

- The module `final3`, the crate's second wyhash, with its own `wyhash`, `wyrng`, `make_secret`, `WyHash`,
  `WyHasherBuilder` and `WyRng`.
- The traits `RngCore` and `SeedableRng` of `rand_core`. `WyRng` has their methods as its own.
- The feature `mum32bit`, which gives other numbers.
- `Debug`, `PartialEq`, `Eq`, `Ord` and `Hash` on the types.

### What differs

- A write of more than 2 ^ 64 - 1 bytes would be cut into parts in the crate. No slice is that long, so here each
  write is one.
- The size of a hasher wraps around after 2 ^ 64 bytes, as in a release build of the crate.

## Use it with an AI model

[`skills/wyhash-rattle`](skills/wyhash-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, what the library doesn't promise, and how to use the contracts in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/wyhash-rattle
/plugin install wyhash-rattle@wyhash-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/wyhash-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Put the hash of each user's name in a map with `WyHasherBuilder`, and prove which number each name hashes to.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`wyhash/src`](wyhash/src) | The code, with its contracts |
| [`wyhash/specs`](wyhash/specs) | wyhash version 1 as a definition |
| [`wyhash/proofs`](wyhash/proofs) | The proofs |
| [`example`](example) | A small program with contracts and their proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program computes 2,686 cases, and compares each with what the Rust crate 0.6.0 gives. They hash every
length up to 300 bytes three times and some longer ones up to 100,000 bytes, with `wyhash`, a hasher and a hasher from a
builder. Others make up to six writes to one hasher, some of them empty and some `write_u64`, and take `finish` after
each. The rest draw up to 20 numbers from `wyrng`, and use generators with `next_u32`, `next_u64` and `fill_bytes` of
every length up to 70 and some longer, and `from_seed`. The bytes are random, all 0, all 255 or counting up, and so are
the seeds.

The same program checks the eight numbers in the crate's examples and tests. The [quickstart](#quickstart) has the
commands.

<details>
<summary><b>Nineteen planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time. For each,
the build's log shows a proof that fails over a value, or a goal that stays open, not only a name that went missing:

- `wymum` keeps only the lower half of the product
- a prime is one off
- `read32` reads from one byte later
- three bytes of the rest are read in the other order
- the swapped read has its halves the wrong way
- a block takes p2 where p4 goes
- the tail of 9 to 16 bytes mixes with p3
- the core skips the xor with p0
- the core leaves the last block to the tail
- `finish` mixes the length with p4
- `wyrng` takes the product the other way
- an empty write leaves the seed as it is
- `write` doesn't count the bytes
- a builder's hasher starts with size 1
- `fill_bytes` takes a new number every 4 bytes
- `fill_bytes` leaves the last byte when one is left
- `next_u32` keeps the upper half
- `from_seed` flips the lowest bit
- `Hasher::finish` of the trait swaps the seed and the size

</details>

## Benchmarks

The lower the better. `Rust` is `wyhash` 0.6.0, compiled by rustc 1.97 with LTO. Rattle always uses AVX2, and the last
column lets Rust do that too.

| What | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `wyhash`, 8 bytes | 5.2 ns | 7.5 ns | 6.7 ns |
| `wyhash`, 64 bytes | 9.7 ns | 9.7 ns | 10.2 ns |
| `wyhash`, 1 KiB | 74.6 ns | 88.2 ns | 120.8 ns |
| `wyhash`, 64 KiB | 4.57 µs | 5.00 µs | 6.94 µs |
| `WyHash`, write 20 bytes and `finish` | 10.8 ns | 10.1 ns | 9.0 ns |
| `WyRng::next_u64` | 1.1 ns | 0.7 ns | 0.7 ns |
| `WyRng::fill_bytes`, 4 KiB | 442 ns | 689 ns | 782 ns |

`next_u64` is slower here, by 0.4 ns a call. Its code is that of the crate, and the cause isn't known yet. The hasher is about as fast. A long message hashes at about 14 GB/s here and 13 GB/s in Rust.

These are the best of 9 runs, three times, on a shared cloud machine that was busy (Intel Xeon at 2.2 GHz), so small
differences mean little. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Can I use it for a hash map whose keys come from strangers?

Not safely. Someone who can choose many keys can find ones with the same hash and slow the map down. Use a keyed hash
such as SipHash there, with a secret key.

### Why version 1 and not a newer wyhash?

It is the version that the Rust crate gives at its top level. Its numbers differ from those of newer wyhash versions,
and from the crate's `final3`, which isn't here.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `wyhash` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definition in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //wyhash:wyhash.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug in it, please report it
[privately](https://github.com/jiayaoqijia/wyhash-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

wyhash-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with
its source.

The interface and the definition follow [`wyhash`](https://github.com/eldruin/wyhash-rs) by Diego Barrios Romero,
under the MIT or Apache-2.0 license, as you choose, which follows Wang Yi's wyhash. None of them has a part in this
port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
