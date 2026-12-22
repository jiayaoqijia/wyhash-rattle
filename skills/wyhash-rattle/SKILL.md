---
name: wyhash-rattle
description: "Use wyhash-rattle, the fast hash wyhash version 1 (the crate wyhash 0.6.0) with proofs, for Rattle. Use when Rattle code (.rt files) hashes byte strings or map keys with wyhash, uses `WyHash`, `WyHasherBuilder` or `WyRng`, needs fast non-cryptographic random numbers, when porting Rust code that uses the `wyhash` crate, or when a proof has to say which number a key hashes to."
license: GPL-3.0-only
---

# wyhash-rattle

wyhash version 1 with the interface of the Rust crate `wyhash` 0.6.0: the functions `wyhash` and `wyrng`, the hasher
`WyHash`, its builder and the generator `WyRng`. Its contracts are proved from a short definition, so your proofs can
build on them.

Before you use it, know what it doesn't give:

- **It doesn't resist an attacker.** Anyone who knows the seed can make keys that collide, and the random numbers are
  easy to predict. For keys from strangers, tell the user to use a keyed hash such as SipHash with a secret key. Never
  use `WyRng` for secrets.
- **The definition is the crate's.** It is tested against the crate, but no standard defines wyhash.
- **`final3` isn't here**, nor `make_secret` or the feature `mum32bit`. Their numbers differ from version 1.
- This is research code that nobody has audited.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `wyhash-rattle`. If there is none, clone `https://github.com/jiayaoqijia/wyhash-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "wyhash_rattle")
   local_path_override(module_name = "wyhash_rattle", path = "../wyhash-rattle")
   ```

3. Add `"@wyhash_rattle//wyhash"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with contracts and their proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use wyhash::{wyhash, wyrng, WyHash, WyHasherBuilder, WyRng};

let h = wyhash(key, seed);                       // key: &[u8], seed: u64
let mut hasher = WyHash::with_seed(seed);        // or WyHasherBuilder::new(seed).build_hasher()
hasher.write(name);
hasher.write(&id.to_le_bytes());                 // each write goes on from the one before
let h2 = hasher.finish();
let mut s = 7;
let r = wyrng(&mut s);                           // moves s on
let mut rng = WyRng::seed_from_u64(7);           // next_u32, next_u64, fill_bytes, from_seed
```

- `WyRng` has the methods of `RngCore` and `SeedableRng` as its own. There is no `rand_core` here.
- Two writes don't give the hash of both in one, and an empty write changes the hasher.

## Prove with it

A contract sees a `WyHash` as `specs.Hasher`, a record of `h` (the seed so far) and `size`. `Rattle.wyhash.specs` has
the words:

| Word | Meaning |
|:--|:--|
| `wyhash bytes seed` | The hash of a byte string |
| `hasher h size` | A hasher with this seed and size |
| `write bytes it`, `digest_of it` | A hasher after a write, and its `finish` |
| `rng_step seed`, `rng_value seed` | The seed after one number, and the number |
| `fill n seed`, `steps n seed` | The `n` bytes of `fill_bytes`, and the seed after `n` numbers |

| After | The fact is |
|:--|:--|
| `let h = wyhash(key, seed)` | `h ≡ wyhash key.now seed` |
| `let mut w = WyHash::with_seed(s)` | `w ≡ hasher s 0` |
| `w.write(b)` | `w.new ≡ write b.now w.old` |
| `w.finish()` | `result ≡ digest_of w.now` |
| `wyrng(&mut s)` | `s.new ≡ rng_step s.old`, `result ≡ rng_value s.old` |

So a function has a contract such as this one:

```rattle
ghost { from Rattle.wyhash.specs use digest_of, hasher, write };

#[total]
pub fn of_pair(seed: u64, a: &[u8], b: &[u8]) -> u64
    ensures { result ≡ digest_of (write b.now (write a.now (hasher seed 0))) }
{
    let mut h = WyHash::with_seed(seed);
    h.write(a);
    h.write(b);
    h.finish()
}
```

The standard library's own tactic proves it. [`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) has the line
that names it:

```antt
pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
```

`std::hash::Hasher` sees a `WyHash` through `specs.state`, so the standard library's contracts on maps and hashing say
what a key hashes to with `WyHasherBuilder`.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
