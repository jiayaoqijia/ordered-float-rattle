---
name: ordered-float-rattle
description: "Use ordered-float-rattle, proved total orders on floats for Rattle, with the OrderedFloat and NotNan of the Rust crate ordered-float: cmp, ==, hash, sort_unstable, and arithmetic, with every NaN equal and above every number. Use when Rattle code (.rt files) has to sort floats, use them as keys of a map or set, find the largest of readings that may be NaN, or reject NaNs, when porting Rust code that uses `ordered-float`, or when a proof needs the laws of an order on floats."
license: GPL-3.0-only
---

# ordered-float-rattle

`OrderedFloat` and `NotNan` hold an `f64` and give it `Ord`, `Eq` and `Hash`. The contracts and the laws are proved,
so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `ordered-float-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/ordered-float-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "ordered_float_rattle")
   local_path_override(module_name = "ordered_float_rattle", path = "../ordered-float-rattle")
   ```

3. Add `"@ordered_float_rattle//ordered_float"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use ordered_float::{NotNan, OrderedFloat};

let mut list = vec![OrderedFloat(2.5), OrderedFloat(-1.0)];
list.sort_unstable();                     // sorted by the crate's order; a NaN goes last
OrderedFloat(x) == OrderedFloat(y);       // true for two NaNs, and for -0 and 0
OrderedFloat(x) + OrderedFloat(y);        // never panics; the result may be a NaN
let n = NotNan::new(x);                   // Ok(..) or Err(FloatIsNan)
n1 + n2;                                  // panics only if the result is a NaN, as in the crate
n.into_inner();                           // the f64, which is no NaN
```

- Both types hold an `f64`; write `OrderedFloat`, not `OrderedFloat<f64>`. There is no `f32` version.
- `NotNan`'s field is private: make one with `NotNan::new`.
- Arithmetic is between two values of one type. There is no `NotNan + f64` and no `+=`.

## Prove with it

A proof sees each type as the `Float` that it holds. The words are in `Rattle.ordered_float.specs`.

| After | The fact is |
|:--|:--|
| `a.cmp(&b)` | `result ≡ order a.now b.now` |
| `a == b` | `result ≡ same a.now b.now` |
| `a.is_nan()` | `result ≡ is_nan a` |
| `a + b` on `OrderedFloat` | `forget_nan_bits result ≡ add a b` |
| `a + b` on `NotNan` | `result ≡ add a b`, and it panics only if `is_nan (add a b) ≡ true` |
| `NotNan::new(x)` | `result ≡ Ok it → it ≡ x`; `result ≡ Err e → is_nan x ≡ true`; `is_nan x ≡ false → result ≡ Ok x` |

The laws are in `Rattle.ordered_float.specs.Lemmas.Order`: `total : IsTotalOrder order`, `ties`, `equivalence`. With
Rattle's lemmas on total orders, `Rattle.core.specs.Lemmas.Traits.Cmp`, a proof can chain comparisons:
`at_most_trans total x y z p q` gives `order x z ≢ Greater` from `order x y ≢ Greater` and `order y z ≢ Greater`.
Import the words in a clause with `ghost { from Rattle.ordered_float.specs use Float, order };`.

## When the build fails

- An open goal names the step and the facts it may use. After `a > b`, the fact is about
  `partial_cmp a b ≡ Some (order a b)`; match on its branches to get `order a b ≡ Greater`.
- `bazel run //PACKAGE:NAME.dev` lists open goals faster than a build, but gives no verdict. Only `bazel build` does.
- Rattle's own skills, `rattle` and `antt`, help with the language and the proofs.
