# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Every function computes what [`wyhash/specs/Lib.antt`](wyhash/specs/Lib.antt) defines**, for every input:

- `wyhash` gives `wyhash bytes seed`: the blocks of 32 bytes, the seed xor p0, the bytes that are left in the crate's
  order of reading, and the last folded multiply with the length.
- `WyHash` holds the seed so far and the number of bytes written. `write` does what `write` of the definition says,
  and `finish` gives `finish size seed`. `with_seed`, `Default` and `WyHasherBuilder::build_hasher` start at size 0.
- The impls of `std::hash::Hasher` and `BuildHasher` give the standard library's contracts a real state: the seed and
  the size as one number, and a step that is `write`. So a proof about a key in a map can say which number its hash is.
- `wyrng` and `WyRng::next_u64` give `rng_value seed` and move the seed by p0, `next_u32` gives the low half, and
  `fill_bytes` gives byte `i % 8` of number `i / 8`, the lowest first, with one step for each number that it uses.
- `from_seed` takes the 8 bytes as a number, the lowest first, and `seed_from_u64` the number itself.

**The functions never panic, and always end.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is the definition wyhash version 1? | Tested only. It is written from the crate's source, and the tests compare it with the crate and with the eight numbers in the crate's examples and tests. Wang Yi's own version 1 wasn't run |
| Is the hash good, or hard to attack? | No claim. Anyone who knows the seed can make keys that collide, and a multiplication by a word of 0 gives 0 |
| Are the random numbers good? | No claim. They are easy to predict from one of them |
| Does the time depend on the input? | Nothing is proved about time |
| Does it behave as the Rust crate does? | 2,686 cases give the same results. The contracts say nothing of the crate |
| `final3`, `make_secret`, `mum32bit` | Not here |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition.** If it copied the crate wrongly, the code would compute something else, and the proofs would
  hold. Against that, the vector test compares the code with the Rust crate.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions of the language**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
