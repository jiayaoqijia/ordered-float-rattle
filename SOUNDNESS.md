# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Each comparison gives the crate's order.** A contract sees an `OrderedFloat` or a `NotNan` as the `Float` that it
holds. `cmp` gives `order`, and `==` gives `same`, which
[`ordered_float/specs/Lib.antt`](ordered_float/specs/Lib.antt) defines from IEEE 754's `<` and `==`: a NaN is above
every number and equal to every NaN, and -0 is equal to 0.

**The laws hold.** `order` is a total order, `same` is an equivalence, and the two agree, as Rattle's `Ord`, `Eq` and
`PartialOrd` ask. So a sort or a search that relies on them gets what it relies on.

**Equal values hash alike.** The key that `hash` writes is the same for every NaN and for both zeros, and for other
floats it is their bits. Two floats that are `same` have the same key, so the same hash with any hasher.

**The arithmetic is IEEE 754's.** `+`, `-`, `*` and `/` of `OrderedFloat` give the result of the standard in 64 bits,
apart from the bits of a NaN. On `NotNan` they give that result, and panic only if it is a NaN.

**No `NotNan` holds a NaN.** It is the type's invariant, and each function that makes one proves it.

**They never panic, except the arithmetic of `NotNan`, and always end.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate here has `unsafe` code, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Are the hashes the numbers that the crate gives? | The tests compare them with `DefaultHasher` |
| Are the bits of a NaN that the arithmetic gives the crate's? | Nothing. They may differ, and they compare and hash alike |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Are the answers those of `ordered-float`? | The tests compare them in many cases, on `f64` |
| Can a program run out of memory or stack? | Nothing. That ends the program, and the theorem allows that |

## What the proofs rest on

- **The contracts**, and the words that they use: those of `ordered_float/specs`, and IEEE 754's floats, their
  comparisons and arithmetic, and hashing, as Rattle's library defines them. A proof shows that the code does what
  they say, not that they say what you want.
- **The lemmas copied from Rattle's library** about IEEE 754's comparisons. Their proofs are checked with each build
  here.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
