<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">ordered-float-rattle</h1>

<p align="center">
  <strong>Total orders on floats, proved correct</strong>
  <br />
  <code>OrderedFloat</code> and <code>NotNan</code> of the Rust crate <a href="https://github.com/reem/rust-ordered-float"><code>ordered-float</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20ordered--float%205.5.1-96%2C426%20cases-blue" alt="tested against ordered-float 5.5.1: 96,426 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/reem/rust-ordered-float"><img src="https://img.shields.io/badge/port%20of-ordered--float-dea584?logo=rust&amp;logoColor=white" alt="port of: ordered-float" /></a>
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

> [!NOTE]
> **It has `OrderedFloat<f64>` and `NotNan<f64>`, with their order, hashing and arithmetic, all proved.** The `f32`
> versions, the traits of `num-traits`, parsing and printing, and the operators with a plain `f64` on one side are not
> here: see [What is missing](#what-is-missing). That the hashes are the very numbers that the crate gives is tested.

A float has no total order: a NaN is neither below, equal to nor above anything, itself included, so floats can't be
sorted or used as keys. `OrderedFloat` puts every NaN above every number and makes them equal to each other, and
`NotNan` holds only numbers. Both have `Ord`, `Eq` and `Hash`, and here their laws are proved, so a sort or a map that
relies on them gets what it relies on.

```rust
use ordered_float::{NotNan, OrderedFloat};

let nan = f64::from_bits(0x7ff8_0000_0000_0000);
let mut readings = vec![OrderedFloat(2.5), OrderedFloat(nan), OrderedFloat(-1.0), OrderedFloat(-0.0)];
readings.sort_unstable();                             // -1, -0, 2.5, NaN
assert!(OrderedFloat(nan) == OrderedFloat(nan));
assert!(OrderedFloat(-0.0) == OrderedFloat(0.0));

let a = NotNan::new(1.5);                              // Ok
let b = NotNan::new(nan);                              // Err(FloatIsNan)
```

| Claim | Basis |
|:--|:--|
| `cmp`, `partial_cmp`, `==`, `<` and the rest give the crate's order | **Proved** |
| That order is total, and `==` is an equivalence that agrees with it | **Proved** |
| Equal values hash alike: every NaN, and -0 with 0 | **Proved** |
| `+`, `-`, `*`, `/` and `-` give IEEE 754's results; on `NotNan` they panic only for a NaN | **Proved** |
| No `NotNan` holds a NaN | **Proved** |
| It gives the same answers and the same hashes as the Rust crate, in 96,426 cases | **Tested** |
| Sorting is a quarter faster than with the crate, a lone `cmp` three times slower, and the arithmetic as fast | **Measured**, on one machine |

## Features

- **`OrderedFloat`**, a tuple struct around an `f64`, with `into_inner`, `is_nan` and `From<f64>`.
- **`NotNan`**, with `new`, which gives `Err(FloatIsNan)` for a NaN, and `into_inner`.
- **`Ord`, `PartialOrd`, `Eq`, `PartialEq` and `Hash`** for both, with every law that Rattle's traits ask for.
- **Arithmetic**: `+`, `-`, `*`, `/` and unary `-` of two of a kind. On `NotNan` a result that is a NaN panics, as in
  the crate.
- **No `unsafe`** and no axioms.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/ordered-float-rattle.git
cd ordered-float-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/ordered-float.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/ordered-float.txt

# The benchmark, here and with the Rust crate
bazel run //bench
(cd bench/rust && cargo run --release)
```

The first build also checks the proofs of Rattle's standard library, which takes about half an hour on 8 cores. This
library's own proofs take a minute more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "ordered_float_rattle")
local_path_override(module_name = "ordered_float_rattle", path = "../ordered-float-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@ordered_float_rattle//ordered_float",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. A contract sees an
`OrderedFloat` or a `NotNan` as the `Float` that it holds, IEEE 754's number in Rattle's library, with `lt` and `eq` as
the standard defines them. [`ordered_float/specs`](ordered_float/specs/Lib.antt) defines the crate's order from them:

```
at_least a b = is_nan a || le b a                 -- a >= b, where a NaN is at least anything
order a b = cond (at_least a b) (cond (at_least b a) Equal Greater) Less
same a b = cond (is_nan a) (is_nan b) (eq a b)    -- ==, where two NaNs are equal and -0 is 0
```

`cmp` says `result ≡ order self other`, and Rattle's `Ord` asks for a proof that `order` is a total order and that
`same` agrees with it. Sorting with `sort_unstable` then gives a list in which no element is above the next. `Hash`
asks for a proof that two values that are `same` give the same hash.

```mermaid
flowchart LR
    src["<b>ordered_float/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>ordered_float/specs</b><br/>the order, the hash"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>ordered_float/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `cmp`, `partial_cmp` | `order` of the two floats, and `Some` of it |
| `==` | `same` of the two floats |
| The laws of `Ord` and `Eq` | `order` is antisymmetric, transitive and agrees with `same`; `same` is an equivalence |
| `hash` | It hashes 8 bytes: the bits of the quiet NaN for a NaN, 0 for a zero, and else the float's bits |
| The law of `Hash` | Two floats that are `same` give the same key, so the same hash, whatever the hasher |
| `+`, `-`, `*`, `/` of `OrderedFloat` | IEEE 754's result in 64 bits; a NaN may have any bits |
| `-` of `OrderedFloat` | The float with the other sign |
| `NotNan::new` | `Ok` of the float if it isn't a NaN, and `Err` if it is |
| `+`, `-`, `*`, `/`, `-` of `NotNan` | IEEE 754's result, which is no NaN; they panic only if it would be one |
| `into_inner`, `is_nan`, `from` | The float itself, whether it is a NaN, and the float wrapped |

`NotNan` has an invariant, that its float is no NaN, and each function that makes one proves it. Nothing panics except
the arithmetic of `NotNan`, as in the crate. Every call ends.

[`example`](example) has a function `largest` with a contract that says that no reading is above its result and that
the result is one of the readings. Its proof uses the laws of the order, through Rattle's lemmas on total orders.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The contracts and the definitions.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the contracts in [`ordered_float/src`](ordered_float/src), and the definitions in
  [`ordered_float/specs`](ordered_float/specs).
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library (here those of floats and of hashing), and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes and what can be learnt from its timing.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Part | Code | Contracts and specification | Proofs |
|:--|--:|--:|--:|
| `ordered_float` | 226 | 75 | 293 |

The code is short, and most of the proofs are the laws. Rattle's library proves that IEEE 754's `<` is a partial order,
and its lemmas on comparing fractions are copied here, about 120 lines. From them, the total order takes about 60 lines.
The law of `Hash` takes 70: two floats that are equal and not zero have the same sign and value, and
then the same bits, by a lemma on dividing whole numbers.

## Design

**One width.** Here there is no generic `OrderedFloat<T>`: both types hold an `f64`, so a program writes
`OrderedFloat` where it would write `OrderedFloat<f64>` in Rust.

**NaN bits.** A float that is a NaN has bits that IEEE 754 leaves open, and Rattle's contracts say nothing of them.
`OrderedFloat`'s arithmetic goes through Rattle's `MaybeNan`, so a NaN result may have other bits than the crate's.
They compare and hash alike, so no program that uses the order or the hash sees a difference.

**The hash.** The crate hashes `(x + 0.0).to_bits()`, so that -0 becomes 0, and a fixed pattern for a NaN. Here the
key is written as a test, `if x == 0.0 { 0 }`, which gives the same numbers and is easier to prove.

## API

| Group | Available |
|:--|:--|
| `OrderedFloat` | `OrderedFloat(x)`, `.0`, `into_inner`, `is_nan`, `from`, `clone` |
| `NotNan` | `new`, `into_inner`, `clone` |
| Both | `==`, `!=`, `<`, `<=`, `>`, `>=`, `cmp`, `partial_cmp`, `max`, `min`, `clamp`, `hash`, `+`, `-`, `*`, `/`, unary `-` |
| Errors | `FloatIsNan` |

### What is missing

- `OrderedFloat<f32>` and `NotNan<f32>`, and a generic `T: Float`.
- The traits of `num-traits`, such as `Float`, `Zero`, `One`, `Num` and `Bounded`, and with them `sqrt`, `abs` and the
  rest of the float methods.
- `Display`, `Debug`, `FromStr`, and the features `serde`, `rand`, `rkyv`, `speedy`, `borsh`, `schemars` and the like.
- Operators with a plain `f64` on one side, such as `NotNan + f64`, `%`, the assignment operators `+=` and the like,
  `Sum`, `Product`, `NotNan::new_unchecked`, `TryFrom`, `Deref` and `Borrow`.

## Use it with an AI model

[`skills/ordered-float-rattle`](skills/ordered-float-rattle/SKILL.md) is a skill for Claude Code and other tools that
read [Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/ordered-float-rattle
/plugin install ordered-float-rattle@ordered-float-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/ordered-float-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Keep readings that may be NaN in a sorted list of OrderedFloat, and prove that my function returns the largest.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`ordered_float/src`](ordered_float/src) | The code, with its contracts |
| [`ordered_float/specs`](ordered_float/specs) | The order and the hash key, and the lemmas that the laws need |
| [`ordered_float/proofs`](ordered_float/proofs) | The answers to the goals of the laws |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 96,426 cases, and compares each with what the Rust crate 5.5.1 gave, on `f64`. They are
20,000 rounds, and each round takes two floats at random and compares them, hashes them, adds, subtracts, multiplies and
divides them, as `OrderedFloat` and as `NotNan`, and makes a `NotNan` of the first. One round in twenty also sorts up to
40 floats. A quarter of the floats are hard ones: both zeros, both infinities, NaNs with several bit patterns,
subnormals and the largest numbers, and another quarter are their neighbours, a few units away in the last place. The
hashes are those of `DefaultHasher::new()`, and they are the same numbers as the crate's. The bits of a NaN that the
arithmetic gives are not compared, since IEEE 754 leaves them open; the cases say only that the result is a NaN.

<details>
<summary><b>Thirteen planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- in comparing:
  - `>=` of the crate's order becomes `>`
  - `cmp` gives `Greater` where it should give `Less`
  - `cmp` makes the same test twice, not each way once
  - `==` makes a NaN equal to anything
- in hashing: the key keeps the sign of a zero, or the bits of a NaN
- in `NotNan::new`: it refuses infinities, and not NaNs
- in the arithmetic:
  - `+` of `OrderedFloat` subtracts, and `-` of one doesn't negate
  - `+` of `NotNan` panics for every number
  - `*` of `NotNan` divides, and `-` of two adds
  - `==` of `NotNan` is `<=`

Each was refused because a contract or the invariant of `NotNan` was no longer proved. One more, a `NotNan` sum that
tests for an infinity and not a NaN, didn't compile, and isn't counted. The sources without the bugs build again.

</details>

## Benchmarks

The lower the better. `Rust` is `ordered-float` 5.5.1 on `f64`, compiled by rustc 1.97 with LTO. Rattle always
assumes a processor with AVX2, and the last column lets rustc assume it too.

| Call | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `sort_unstable` of 100,000 `OrderedFloat`, one in 64 a NaN, per element | **32.1 ns** | 42.1 ns | 38.3 ns |
| `cmp` of two `OrderedFloat` | 4.87 ns | 1.61 ns | **1.35 ns** |
| `+` of two `OrderedFloat` | 1.50 ns | **1.43 ns** | **1.43 ns** |
| `NotNan::new` and `+`, per element | 1.69 ns | 1.56 ns | **1.48 ns** |

These are the best of three runs of 9 rounds each, on a shared cloud machine (Intel Xeon at 2.2 GHz) that others were
using at the time, so small differences mean little. The sort is Rattle's own `sort_unstable`, which is proved too. A
lone `cmp` goes through two tests of `at_least`, as the crate's code does, where rustc finds a shorter way.
`bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `ordered-float` there.

### Does it rule out RUSTSEC-2020-0082?

That advisory is about the crate's assignment operators, such as `*=` on a `NotNan`, which could leave a NaN behind
when they panicked. This port has no assignment operators. For the operators that it has, the invariant of `NotNan` is
proved, so a `NotNan` that holds a NaN can't be made.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //ordered_float:ordered_float.dev` is faster than a build and
lists the goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/ordered-float-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

ordered-float-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The interface and the order follow [`ordered-float`](https://github.com/reem/rust-ordered-float) by Jonathan Reem and
others, which is under the [MIT](licenses/ordered-float/LICENSE) license. Its code has no part in this port. Some lemmas
about IEEE 754's comparisons are copied from Rattle's library, under the Apache License 2.0.
[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
