// Copyright 2026 The rust_decimal-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The benchmark. It also compiles against the Rust crate `rust_decimal`, with which it compares: see README.md.

use rust_decimal::Decimal;
use std::hint::black_box;
use std::time::Instant;

const RUNS: usize = 25;
const COUNT: usize = 10000;

fn report(name: &str, best: u64) {
    let hundredths = best * 100 / COUNT as u64;
    println!("{:<24} {:>9}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

// Prices in cents and quantities of up to three decimals, as an invoice has them
fn amounts() -> Vec<(Decimal, Decimal)> {
    let mut state: u64 = 20261222;
    let mut all = Vec::new();
    for _ in 0..COUNT {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let price = Decimal::new((state >> 40) as i64, 2);
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let quantity = Decimal::new((state >> 50) as i64 + 1, 3);
        all.push((price, quantity));
    }
    all
}

fn time<F: FnMut(&(Decimal, Decimal))>(name: &str, all: &[(Decimal, Decimal)], mut f: F) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for pair in all {
            f(black_box(pair));
        }
        let took = start.elapsed().as_nanos() as u64;
        if took < best {
            best = took;
        }
    }
    report(name, best);
}

pub fn all() {
    let all = amounts();
    let texts: Vec<String> = all.iter().map(|pair| pair.0.to_string()).collect();
    time("checked_add", &all, |pair| {
        black_box(pair.0.checked_add(pair.1));
    });
    time("checked_mul", &all, |pair| {
        black_box(pair.0.checked_mul(pair.1));
    });
    time("checked_div", &all, |pair| {
        black_box(pair.0.checked_div(pair.1));
    });
    time("round_dp(2) of a product", &all, |pair| {
        black_box(pair.0.checked_mul(pair.1).unwrap().round_dp(2));
    });
    time("to_string", &all, |pair| {
        black_box(pair.0.to_string());
    });
    let mut i = 0;
    time("parse", &all, |_| {
        black_box(texts[i % COUNT].parse::<Decimal>().is_ok());
        i += 1;
    });
}
