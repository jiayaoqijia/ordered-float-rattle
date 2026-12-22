// Copyright 2026 The ordered-float-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `ordered-float` 5.5.1, on `f64`.
//!
//! A case is a line `OP ARGS : RESULTS`, all numbers in base 10. A float is given by its bits. A float that is a
//! result is 0 if it is a NaN, and its bits plus 1 if not, since a NaN's bits are not part of what is compared. The
//! operations:
//!
//! - `oc A B` with `OrderedFloat`: `cmp` as 0, 1 or 2 for less, equal and greater; `==`; `<`; `<=`; and the bits of
//!   `max` and `min`
//! - `oa A B` with `OrderedFloat`: `+`, `-`, `*`, `/` and `-A`, as results
//! - `nn A` `NotNan::new`: 1 and the bits, or 0
//! - `na A B` with `NotNan`, for two numbers: `+`, `-`, `*` and `/`, each 0 if it panics and its bits plus 1 if not;
//!   then `cmp` and `==`
//! - `oh A B` the hashes of `OrderedFloat(A)` and `OrderedFloat(B)` with `DefaultHasher::new()`, and whether they
//!   are equal
//! - `os N A…` sorts N values with `OrderedFloat`'s `sort_unstable`: for each, 0 for a NaN, 1 for a zero, and its bits
//!   plus 2 for the others, since equal values may come in any order

use ordered_float::{NotNan, OrderedFloat};
use std::cmp::Ordering;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::io::Write;
use std::panic;

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    /// A float, often one of the hard ones: zeros, infinities, NaNs with other bits, and the ends of the range.
    fn float(&mut self) -> f64 {
        const SPECIAL: [u64; 20] = [
            0x0000_0000_0000_0000, // 0
            0x8000_0000_0000_0000, // -0
            0x7ff0_0000_0000_0000, // inf
            0xfff0_0000_0000_0000, // -inf
            0x7ff8_0000_0000_0000, // NaN
            0xfff8_0000_0000_0000, // -NaN
            0x7ff0_0000_0000_0001, // a signalling NaN
            0x7ff4_0000_0000_1234, // a NaN with a payload
            0x3ff0_0000_0000_0000, // 1
            0xbff0_0000_0000_0000, // -1
            0x0000_0000_0000_0001, // the least subnormal
            0x8000_0000_0000_0001,
            0x000f_ffff_ffff_ffff, // the greatest subnormal
            0x0010_0000_0000_0000, // the least normal
            0x7fef_ffff_ffff_ffff, // the greatest
            0xffef_ffff_ffff_ffff,
            0x3fb9_9999_9999_999a, // 0.1
            0x3fd5_5555_5555_5555, // 1/3
            0x4000_0000_0000_0000, // 2
            0x4340_0000_0000_0000, // 2^53
        ];
        match self.below(4) {
            0 => f64::from_bits(SPECIAL[self.below(SPECIAL.len() as u64) as usize]),
            1 => f64::from_bits(self.next()),
            2 => (self.below(41) as f64 - 20.0) / 4.0,
            _ => {
                let near = f64::from_bits(SPECIAL[self.below(SPECIAL.len() as u64) as usize]);
                f64::from_bits(near.to_bits().wrapping_add(self.below(5)).wrapping_sub(2))
            }
        }
    }
}

fn line(out: &mut Vec<u8>, op: &str, args: &[u64], results: &[u64]) {
    out.extend_from_slice(op.as_bytes());
    for a in args {
        write!(out, " {}", a).unwrap();
    }
    out.extend_from_slice(b" :");
    for r in results {
        write!(out, " {}", r).unwrap();
    }
    out.push(b'\n');
}

fn result(x: f64) -> u64 {
    if x.is_nan() { 0 } else { x.to_bits() + 1 }
}

fn ordering(o: Ordering) -> u64 {
    match o {
        Ordering::Less => 0,
        Ordering::Equal => 1,
        Ordering::Greater => 2,
    }
}

fn sort_key(x: f64) -> u64 {
    if x.is_nan() {
        0
    } else if x == 0.0 {
        1
    } else {
        x.to_bits() + 2
    }
}

fn hashed(x: OrderedFloat<f64>) -> u64 {
    let mut state = DefaultHasher::new();
    x.hash(&mut state);
    state.finish()
}

fn caught(f: impl FnOnce() -> f64 + panic::UnwindSafe) -> u64 {
    match panic::catch_unwind(f) {
        Ok(x) => x.to_bits() + 1,
        Err(_) => 0,
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    let rounds: u64 = std::env::args().nth(2).map(|s| s.parse().unwrap()).unwrap_or(20000);
    let mut random = Random { state: 2026 };
    let mut out = Vec::new();
    panic::set_hook(Box::new(|_| {}));

    for _ in 0..rounds {
        let (a, b) = (random.float(), random.float());
        let (x, y) = (OrderedFloat(a), OrderedFloat(b));
        line(
            &mut out,
            "oc",
            &[a.to_bits(), b.to_bits()],
            &[
                ordering(x.cmp(&y)),
                (x == y) as u64,
                (x < y) as u64,
                (x <= y) as u64,
                x.max(y).0.to_bits(),
                x.min(y).0.to_bits(),
            ],
        );
        line(
            &mut out,
            "oa",
            &[a.to_bits(), b.to_bits()],
            &[result((x + y).0), result((x - y).0), result((x * y).0), result((x / y).0), result((-x).0)],
        );
        let (h, k) = (hashed(x), hashed(y));
        line(&mut out, "oh", &[a.to_bits(), b.to_bits()], &[h, k, (h == k) as u64]);
        match NotNan::new(a) {
            Ok(n) => line(&mut out, "nn", &[a.to_bits()], &[1, n.into_inner().to_bits()]),
            Err(_) => line(&mut out, "nn", &[a.to_bits()], &[0]),
        }
        if let (Ok(m), Ok(n)) = (NotNan::new(a), NotNan::new(b)) {
            line(
                &mut out,
                "na",
                &[a.to_bits(), b.to_bits()],
                &[
                    caught(move || (m + n).into_inner()),
                    caught(move || (m - n).into_inner()),
                    caught(move || (m * n).into_inner()),
                    caught(move || (m / n).into_inner()),
                    ordering(m.cmp(&n)),
                    (m == n) as u64,
                ],
            );
        }
        if random.below(20) == 0 {
            let count = 1 + random.below(40);
            let mut values: Vec<OrderedFloat<f64>> = (0..count).map(|_| OrderedFloat(random.float())).collect();
            let args: Vec<u64> = std::iter::once(count).chain(values.iter().map(|v| v.0.to_bits())).collect();
            values.sort_unstable();
            let keys: Vec<u64> = values.iter().map(|v| sort_key(v.0)).collect();
            line(&mut out, "os", &args, &keys);
        }
    }
    std::fs::write(&path, &out).expect("the file to write");
    let cases = out.iter().filter(|&&c| c == b'\n').count();
    println!("oracle: {} cases in {}", cases, path);
}
