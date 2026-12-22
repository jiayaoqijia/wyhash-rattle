# Security

**Don't use this library in production.** It is a research project, nobody has audited it, and only the newest commit on
`main` gets fixes.

**wyhash is no defence against an attacker.** Anyone who knows the seed, or can learn it, can make many keys with the
same hash, and the random numbers of `wyrng` are easy to predict. Use a keyed hash such as SipHash for keys from
strangers, and a cryptographic generator for secrets.

## Report a bug

Please report security bugs [privately on GitHub](https://github.com/jiayaoqijia/wyhash-rattle/security/advisories/new),
and not in a public issue. Say which commit you used, and give the bytes, the seed or the code that shows the bug.

These count as security bugs:

- Undefined behaviour in a program that Rattle has verified, such as a read outside a slice.
- A result that breaks a function's contract, or a number that the Rust crate doesn't give.
- A contract that is proved but says the wrong thing or too little, or a proof that rests on an axiom.

These are known, so they need no report:

- Collisions that someone who knows the seed makes on purpose, and predictable random numbers.
- A program can end because it has no stack or heap left.

[RustSec](https://rustsec.org) lists no advisory for the Rust crate `wyhash` (looked up on 2026-12-23).

Bugs in the compiler, the proof checker or the standard library belong to
[Rattle](https://github.com/anthropics/rattle).
