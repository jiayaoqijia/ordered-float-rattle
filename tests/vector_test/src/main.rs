// Copyright 2026 The ordered-float-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle say how to read it.

use ordered_float::{NotNan, OrderedFloat};
use std::cmp::Ordering;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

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

fn hashed(x: OrderedFloat) -> u64 {
    let mut state = DefaultHasher::new();
    x.hash(&mut state);
    state.finish()
}

fn number(x: f64) -> NotNan {
    match NotNan::new(x) {
        Ok(n) => n,
        Err(_) => panic!("the oracle gave a NaN"),
    }
}

fn answer(op: &[u8], x: &[u64]) -> std::vec::Vec<u64> {
    match (op[0], op[1]) {
        (b'o', b'c') => {
            let (a, b) = (OrderedFloat(f64::from_bits(x[0])), OrderedFloat(f64::from_bits(x[1])));
            vec![
                ordering(a.cmp(&b)),
                (a == b) as u64,
                (a < b) as u64,
                (a <= b) as u64,
                a.max(b).0.to_bits(),
                a.min(b).0.to_bits(),
            ]
        }
        (b'o', b'a') => {
            let (a, b) = (OrderedFloat(f64::from_bits(x[0])), OrderedFloat(f64::from_bits(x[1])));
            vec![result((a + b).0), result((a - b).0), result((a * b).0), result((a / b).0), result((-a).0)]
        }
        (b'o', b'h') => {
            let (h, k) = (hashed(OrderedFloat(f64::from_bits(x[0]))), hashed(OrderedFloat(f64::from_bits(x[1]))));
            vec![h, k, (h == k) as u64]
        }
        (b'n', b'n') => match NotNan::new(f64::from_bits(x[0])) {
            Ok(n) => vec![1, n.into_inner().to_bits()],
            Err(_) => vec![0],
        },
        (b'n', b'a') => {
            let (a, b) = (f64::from_bits(x[0]), f64::from_bits(x[1]));
            let (m, n) = (number(a), number(b));
            vec![
                if (a + b).is_nan() { 0 } else { (m + n).into_inner().to_bits() + 1 },
                if (a - b).is_nan() { 0 } else { (m - n).into_inner().to_bits() + 1 },
                if (a * b).is_nan() { 0 } else { (m * n).into_inner().to_bits() + 1 },
                if (a / b).is_nan() { 0 } else { (m / n).into_inner().to_bits() + 1 },
                ordering(m.cmp(&n)),
                (m == n) as u64,
            ]
        }
        (b'o', b's') => {
            let mut values = std::vec::Vec::new();
            let mut i = 1;
            while i <= x[0] as usize {
                values.push(OrderedFloat(f64::from_bits(x[i])));
                i += 1;
            }
            values.sort_unstable();
            let mut keys = std::vec::Vec::new();
            for v in values.iter() {
                keys.push(sort_key(v.0));
            }
            keys
        }
        _ => vec![u64::MAX],
    }
}

fn numbers(data: &[u8], mut at: usize) -> (std::vec::Vec<u64>, usize) {
    let mut out = std::vec::Vec::new();
    loop {
        while data[at] == b' ' {
            at += 1;
        }
        if data[at] == b':' || data[at] == b'\n' {
            return (out, at);
        }
        let mut value: u64 = 0;
        while data[at] != b' ' && data[at] != b'\n' {
            value = value * 10 + (data[at] - b'0') as u64;
            at += 1;
        }
        out.push(value);
    }
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut passed = 0u64;
    let mut failed = 0u64;
    let mut from = 0;
    let mut line = 0;
    while from < data.len() {
        line += 1;
        let op = &data[from..from + 2];
        let (args, colon) = numbers(&data, from + 2);
        let (expected, end) = numbers(&data, colon + 1);
        let results = answer(op, &args);
        if results == expected {
            passed += 1;
        } else {
            failed += 1;
            if failed < 20 {
                println!("wrong: line {}, {}: {:?} and not {:?}", line, op[0] as char, results, expected);
            }
        }
        from = end + 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
