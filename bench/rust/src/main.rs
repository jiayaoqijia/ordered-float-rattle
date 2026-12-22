// Copyright 2026 The ordered-float-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

use ordered_float::{NotNan, OrderedFloat};
use std::cmp::Ordering;

pub(crate) type F = OrderedFloat<f64>;

pub(crate) fn make(x: f64) -> F {
    OrderedFloat(x)
}

pub(crate) fn inner(x: F) -> f64 {
    x.into_inner()
}

pub(crate) fn sort(list: &mut Vec<F>) {
    list.sort_unstable();
}

pub(crate) fn compare(a: F, b: F) -> u64 {
    (a.cmp(&b) == Ordering::Less) as u64
}

pub(crate) fn add(a: F, b: F) -> F {
    a + b
}

/// The sum of the numbers, skipping the NaNs.
pub(crate) fn not_nan_sum(values: &[f64]) -> f64 {
    let mut total = match NotNan::new(0.0) {
        Ok(n) => n,
        Err(_) => return 0.0,
    };
    for &x in values.iter() {
        if let Ok(n) = NotNan::new(x) {
            total = total + n;
        }
    }
    total.into_inner()
}

fn main() {
    times::all();
}
