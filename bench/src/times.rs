// Copyright 2026 The ordered-float-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The benchmark. It also compiles against the Rust crate `ordered-float`, with which it compares: see README.md. The
// type `F` and the functions below `use` stand for each crate's own.

use crate::{add, compare, inner, make, not_nan_sum, sort, F};
use std::hint::black_box;
use std::time::Instant;

const RUNS: usize = 9;
const SORTED: usize = 100_000;
const PAIRS: usize = 4096;

fn report(name: &str, best: u64, calls: usize) {
    let hundredths = best * 100 / calls as u64;
    println!("{:<44} {:>11}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

/// Floats from a fixed sequence, one in 64 a NaN.
fn floats(count: usize) -> Vec<f64> {
    let mut out = Vec::new();
    let mut state: u64 = 2026;
    for _ in 0..count {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        if state >> 58 == 0 {
            out.push(f64::from_bits(0x7ff8_0000_0000_0000));
        } else {
            out.push(((state >> 11) as f64) / 1_000_000.0 - 4_000_000_000.0);
        }
    }
    out
}

pub fn all() {
    let values = floats(SORTED);
    let pairs = floats(2 * PAIRS);
    let wrapped: Vec<F> = pairs.iter().map(|&x| make(x)).collect();
    let (mut best_sort, mut best_cmp, mut best_add, mut best_sum) = (u64::MAX, u64::MAX, u64::MAX, u64::MAX);
    let mut check: u64 = 0;
    for _ in 0..RUNS {
        let mut list: Vec<F> = values.iter().map(|&x| make(x)).collect();
        let start = Instant::now();
        sort(black_box(&mut list));
        best_sort = best_sort.min(start.elapsed().as_nanos() as u64);
        check = check.wrapping_add(inner(list[SORTED / 2]).to_bits());

        let start = Instant::now();
        let mut less = 0;
        for i in 0..PAIRS {
            less += compare(black_box(wrapped[2 * i]), black_box(wrapped[2 * i + 1]));
        }
        best_cmp = best_cmp.min(start.elapsed().as_nanos() as u64);
        check = check.wrapping_add(less);

        let start = Instant::now();
        let mut total = make(0.0);
        for i in 0..PAIRS {
            total = add(total, black_box(wrapped[i]));
        }
        best_add = best_add.min(start.elapsed().as_nanos() as u64);
        check = check.wrapping_add(inner(total).is_nan() as u64);

        let start = Instant::now();
        let sum = not_nan_sum(black_box(&pairs));
        best_sum = best_sum.min(start.elapsed().as_nanos() as u64);
        check = check.wrapping_add(sum.to_bits() >> 40);
    }
    println!("check: {}", check);
    report("sort_unstable of 100000, per element", best_sort, SORTED);
    report("cmp of two OrderedFloat", best_cmp, PAIRS);
    report("+ of two OrderedFloat", best_add, PAIRS);
    report("NotNan::new and +, per element", best_sum, 2 * PAIRS);
}
