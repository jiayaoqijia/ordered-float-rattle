# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `ordered-float`

Copyright (c) 2015 Jonathan Reem, under the [MIT](licenses/ordered-float/LICENSE) license. Its source is at
[reem/rust-ordered-float](https://github.com/reem/rust-ordered-float).

| Files | Follow |
|:--|:--|
| `ordered_float/src/lib.rt` | The interface of `OrderedFloat` and `NotNan` in version 5.5.1: the names, what each method does, the order of its `PartialOrd` and `Ord`, the bits that its `Hash` writes, and the messages of its panics |

The code inside is new. `tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is
in this repository.

## Rattle's library

[`ordered_float/specs/Lemmas/FloatCmp.antt`](ordered_float/specs/Lemmas/FloatCmp.antt) is copied from Rattle's
`library/core/specs/Lemmas/Traits/FloatCmp.antt`, at commit `3237c1496`, without its last part. It is Copyright 2026
Anthropic PBC, under the Apache License 2.0, and keeps that license and its notice; the Apache License 2.0 is one that
GPL-3.0 can include.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
