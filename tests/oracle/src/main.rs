// Copyright 2026 The rust_decimal-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes one case a line, with the answer that rust_decimal 1.43.0 gives: `OP ARGS : ANSWER`. A decimal is written
// `SIGN:MANTISSA:SCALE`, with SIGN 1 when the sign bit is set, so that a negative zero shows. `-` is no answer, and a
// text is written as `x` and its bytes in hex.

use rust_decimal::prelude::ToPrimitive;
use rust_decimal::{Decimal, RoundingStrategy};
use std::io::Write;
use std::str::FromStr;

struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn parts(d: &Decimal) -> String {
    let b = d.serialize();
    let flags = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    let lo = u32::from_le_bytes([b[4], b[5], b[6], b[7]]) as u128;
    let mid = u32::from_le_bytes([b[8], b[9], b[10], b[11]]) as u128;
    let hi = u32::from_le_bytes([b[12], b[13], b[14], b[15]]) as u128;
    format!("{}:{}:{}", flags >> 31, lo | mid << 32 | hi << 64, (flags >> 16) & 0xff)
}

fn hex(bytes: &[u8]) -> String {
    let mut text = String::from("x");
    for b in bytes {
        text.push_str(&format!("{:02x}", b));
    }
    text
}

fn maybe(d: Option<Decimal>) -> String {
    match d {
        Some(d) => parts(&d),
        None => "-".to_string(),
    }
}

const LIMIT: u128 = (1 << 96) - 1;

fn mantissa(r: &mut Random) -> u128 {
    let wide = (r.next() as u128) << 64 | r.next() as u128;
    match r.below(12) {
        0 => [0, 1, 2, 5, 9, 10, 99, 100, 1000][r.below(9) as usize],
        1 => 10u128.pow(r.below(29) as u32),
        2 => 5 * 10u128.pow(r.below(28) as u32),
        3 => LIMIT - r.below(1000) as u128,
        4 => r.below(1 << 16) as u128,
        5 | 6 => wide % (1 << 32),
        7 => wide % (1 << 64),
        8 => wide % 10u128.pow(1 + r.below(28) as u32),
        9 => 10u128.pow(r.below(29) as u32) - 1,
        _ => wide % (1 << 96),
    }
}

fn decimal(r: &mut Random) -> Decimal {
    let m = mantissa(r);
    let scale = if r.below(3) == 0 { [0, 1, 2, 28][r.below(4) as usize] } else { r.below(29) as u32 };
    let mut d = Decimal::from_parts(m as u32, (m >> 32) as u32, (m >> 64) as u32, false, scale);
    d.set_sign_negative(r.below(2) == 1);
    d
}

const STRATEGIES: [RoundingStrategy; 7] = [
    RoundingStrategy::MidpointNearestEven,
    RoundingStrategy::MidpointAwayFromZero,
    RoundingStrategy::MidpointTowardZero,
    RoundingStrategy::ToZero,
    RoundingStrategy::AwayFromZero,
    RoundingStrategy::ToNegativeInfinity,
    RoundingStrategy::ToPositiveInfinity,
];

fn text(r: &mut Random) -> String {
    let alphabet = b"0123456789012345678901234567890123456789._-+e ";
    match r.below(4) {
        0 => {
            let n = r.below(12) as usize;
            (0..n).map(|_| alphabet[r.below(alphabet.len() as u64 - 2) as usize] as char).collect()
        }
        1 => {
            let mut t = String::new();
            if r.below(3) == 0 {
                t.push(['-', '+'][r.below(2) as usize]);
            }
            let whole = r.below(32) as usize;
            for _ in 0..whole {
                t.push((b'0' + r.below(10) as u8) as char);
                if r.below(12) == 0 {
                    t.push('_');
                }
            }
            if r.below(4) != 0 {
                t.push('.');
                for _ in 0..r.below(40) {
                    t.push((b'0' + r.below(10) as u8) as char);
                    if r.below(15) == 0 {
                        t.push('_');
                    }
                }
            }
            t
        }
        _ => {
            let d = decimal(r);
            let mut t = d.to_string();
            if r.below(3) == 0 {
                for _ in 0..r.below(8) {
                    t.push((b'0' + [0, 4, 5, 9][r.below(4) as usize]) as char);
                }
            }
            t
        }
    }
}

fn main() {
    let out = std::io::stdout();
    let mut out = std::io::BufWriter::new(out.lock());
    let mut r = Random(0x9e37_79b9_7f4a_7c15);
    for _ in 0..60000 {
        let (a, b) = (decimal(&mut r), decimal(&mut r));
        writeln!(out, "add {} {} : {}", parts(&a), parts(&b), maybe(a.checked_add(b))).unwrap();
        writeln!(out, "sub {} {} : {}", parts(&a), parts(&b), maybe(a.checked_sub(b))).unwrap();
        writeln!(out, "mul {} {} : {}", parts(&a), parts(&b), maybe(a.checked_mul(b))).unwrap();
        writeln!(out, "div {} {} : {}", parts(&a), parts(&b), maybe(a.checked_div(b))).unwrap();
        let order = match a.cmp(&b) {
            std::cmp::Ordering::Less => "L",
            std::cmp::Ordering::Equal => "E",
            std::cmp::Ordering::Greater => "G",
        };
        writeln!(out, "cmp {} {} : {}", parts(&a), parts(&b), order).unwrap();
    }
    for _ in 0..40000 {
        let a = decimal(&mut r);
        writeln!(out, "text {} : {}", parts(&a), hex(a.to_string().as_bytes())).unwrap();
        let dp = r.below(30) as u32;
        let way = r.below(7) as usize;
        writeln!(out, "round {} {} {} : {}", parts(&a), dp, way, parts(&a.round_dp_with_strategy(dp, STRATEGIES[way])))
            .unwrap();
        writeln!(out, "whole {} : {} {} {} {}", parts(&a), parts(&a.round()), parts(&a.trunc()), parts(&a.floor()),
            parts(&a.ceil())).unwrap();
    }
    for _ in 0..60000 {
        let t = text(&mut r);
        let answer = match Decimal::from_str(&t) {
            Ok(d) => parts(&d),
            Err(e) => format!("E{}", hex(e.to_string().as_bytes())),
        };
        writeln!(out, "parse {} : {}", hex(t.as_bytes()), answer).unwrap();
    }
    // The operators, the order, normalize, fract and the conversions, from a seed of their own
    let mut r = Random(0x2545_f491_4f6c_dd1d);
    for _ in 0..40000 {
        let (a, b) = (decimal(&mut r), decimal(&mut r));
        let sum = if a.checked_add(b).is_some() { parts(&(a + b)) } else { "-".to_string() };
        let difference = if a.checked_sub(b).is_some() { parts(&(a - b)) } else { "-".to_string() };
        let product = if a.checked_mul(b).is_some() { parts(&(a * b)) } else { "-".to_string() };
        let quotient = if a.checked_div(b).is_some() { parts(&(a / b)) } else { "-".to_string() };
        let flags = [a < b, a <= b, a > b, a >= b, a == b, a != b].iter().map(|&f| if f { '1' } else { '0' }).collect::<String>();
        let mut c = a;
        if c.checked_add(b).is_some() {
            c += b;
        }
        writeln!(out, "ops {} {} : {} {} {} {} {} {} {}", parts(&a), parts(&b), sum, difference, product, quotient,
            flags, parts(&-a), parts(&c)).unwrap();
        let small = |v: Option<i64>| v.map(|x| x.to_string()).unwrap_or("-".to_string());
        writeln!(out, "conv {} : {} {} {} {} {} {}", parts(&a), parts(&a.normalize()), parts(&a.fract()),
            small(a.to_i64()), a.to_u64().map(|x| x.to_string()).unwrap_or("-".to_string()),
            a.to_i128().map(|x| x.to_string()).unwrap_or("-".to_string()),
            a.to_u128().map(|x| x.to_string()).unwrap_or("-".to_string())).unwrap();
        let wide = ((r.next() as i128) << 64 | r.next() as i128) >> r.below(64);
        let big = if wide.unsigned_abs() < 1 << 96 { parts(&Decimal::from(wide)) } else { "-".to_string() };
        let n = r.next() as i64 >> r.below(64);
        writeln!(out, "from {} {} {} {} : {} {} {} {}", n, n as u64, n as i32, wide, parts(&Decimal::from(n)),
            parts(&Decimal::from(n as u64)), parts(&Decimal::from(n as i32)), big).unwrap();
    }
}
