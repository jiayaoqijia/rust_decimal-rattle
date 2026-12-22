// Copyright 2026 The rust_decimal-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, works out each case with this library, and
// compares the answers. The first lines of tests/oracle say how to read a case.

use rust_decimal::{Decimal, RoundingStrategy};
use std::cmp::Ordering;

fn hex(bytes: &[u8]) -> String {
    let mut text = String::from("x");
    for b in bytes {
        text.push_str(&format!("{:02x}", b));
    }
    text
}

fn unhex(token: &[u8]) -> Vec<u8> {
    let value = |c: u8| if c <= b'9' { c - b'0' } else { c - b'a' + 10 };
    let mut bytes = Vec::new();
    let mut i = 1;
    while i + 1 < token.len() {
        bytes.push(value(token[i]) * 16 + value(token[i + 1]));
        i += 2;
    }
    bytes
}

fn number(token: &[u8]) -> u128 {
    let mut n: u128 = 0;
    for &b in token {
        n = n * 10 + (b - b'0') as u128;
    }
    n
}

fn signed(token: &[u8]) -> i128 {
    if token[0] == b'-' {
        -(number(&token[1..]) as i128)
    } else {
        number(token) as i128
    }
}

fn decimal(token: &[u8]) -> Decimal {
    let fields: Vec<&[u8]> = token.split(|&b| b == b':').collect();
    let m = number(fields[1]);
    let mut d = Decimal::from_parts(m as u32, (m >> 32) as u32, (m >> 64) as u32, false, number(fields[2]) as u32);
    d.set_sign_negative(fields[0] == b"1");
    d
}

fn parts(d: &Decimal) -> String {
    let sign = if d.is_sign_negative() { 1 } else { 0 };
    format!("{}:{}:{}", sign, d.mantissa().unsigned_abs(), d.scale())
}

fn maybe(d: Option<Decimal>) -> String {
    match d {
        Some(d) => parts(&d),
        None => "-".to_string(),
    }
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

fn main() {
    let file = match std::env::args().nth(1) {
        Some(file) => file,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&file) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", file);
            std::process::exit(2);
        }
    };
    let mut passed = 0;
    let mut failed = 0;
    let names: [&[u8]; 12] =
        [b"add", b"sub", b"mul", b"div", b"cmp", b"text", b"round", b"whole", b"parse", b"ops", b"conv", b"from"];
    let mut by_op = [0usize; 12];
    for line in data.split(|&b| b == b'\n') {
        if line.is_empty() {
            continue;
        }
        let tokens: Vec<&[u8]> = line.split(|&b| b == b' ').collect();
        let op = tokens[0];
        let colon = tokens.iter().position(|t| *t == b":").unwrap();
        let want = tokens[colon + 1..].join(&b' ');
        let got = if op == b"add" || op == b"sub" || op == b"mul" || op == b"div" || op == b"cmp" {
            let (a, b) = (decimal(tokens[1]), decimal(tokens[2]));
            if op == b"add" {
                maybe(a.checked_add(b))
            } else if op == b"sub" {
                maybe(a.checked_sub(b))
            } else if op == b"mul" {
                maybe(a.checked_mul(b))
            } else if op == b"div" {
                maybe(a.checked_div(b))
            } else {
                match a.cmp(&b) {
                    Ordering::Less => "L".to_string(),
                    Ordering::Equal => "E".to_string(),
                    Ordering::Greater => "G".to_string(),
                }
            }
        } else if op == b"text" {
            hex(decimal(tokens[1]).to_string().as_bytes())
        } else if op == b"round" {
            let a = decimal(tokens[1]);
            parts(&a.round_dp_with_strategy(number(tokens[2]) as u32, STRATEGIES[number(tokens[3]) as usize]))
        } else if op == b"whole" {
            let a = decimal(tokens[1]);
            format!("{} {} {} {}", parts(&a.round()), parts(&a.trunc()), parts(&a.floor()), parts(&a.ceil()))
        } else if op == b"ops" {
            let (a, b) = (decimal(tokens[1]), decimal(tokens[2]));
            let sum = if a.checked_add(b).is_some() { parts(&(a + b)) } else { "-".to_string() };
            let difference = if a.checked_sub(b).is_some() { parts(&(a - b)) } else { "-".to_string() };
            let product = if a.checked_mul(b).is_some() { parts(&(a * b)) } else { "-".to_string() };
            let quotient = if a.checked_div(b).is_some() { parts(&(a / b)) } else { "-".to_string() };
            let mut flags = String::new();
            for f in [a < b, a <= b, a > b, a >= b, a == b, a != b] {
                flags.push(if f { '1' } else { '0' });
            }
            let mut c = a;
            if c.checked_add(b).is_some() {
                c += b;
            }
            format!("{} {} {} {} {} {} {}", sum, difference, product, quotient, flags, parts(&-a), parts(&c))
        } else if op == b"conv" {
            let a = decimal(tokens[1]);
            let text = |v: Option<String>| match v {
                Some(t) => t,
                None => "-".to_string(),
            };
            format!("{} {} {} {} {} {}", parts(&a.normalize()), parts(&a.fract()), text(a.to_i64().map(|x| x.to_string())),
                text(a.to_u64().map(|x| x.to_string())), text(a.to_i128().map(|x| x.to_string())),
                text(a.to_u128().map(|x| x.to_string())))
        } else if op == b"from" {
            let n = signed(tokens[1]) as i64;
            let wide = signed(tokens[4]);
            let big = if wide.unsigned_abs() < 1 << 96 { parts(&Decimal::from(wide)) } else { "-".to_string() };
            format!("{} {} {} {}", parts(&Decimal::from(n)), parts(&Decimal::from(number(tokens[2]) as u64)),
                parts(&Decimal::from(signed(tokens[3]) as i32)), big)
        } else {
            let text = unhex(tokens[1]);
            match Decimal::from_str(std::str::from_utf8(&text).unwrap()) {
                Ok(d) => parts(&d),
                Err(e) => format!("E{}", hex(e.to_string().as_bytes())),
            }
        };
        if got.as_bytes() == &want[..] {
            passed += 1;
        } else {
            failed += 1;
            let kind = names.iter().position(|n| *n == op).unwrap_or(8);
            by_op[kind] += 1;
            if by_op[kind] <= 5 {
                println!("differs: {} | got {}", String::from_utf8_lossy(line), got);
            }
        }
    }
    for k in 0..12 {
        if by_op[k] > 0 {
            println!("{}: {} differ", String::from_utf8_lossy(names[k]), by_op[k]);
        }
    }
    println!("{} cases agree with the crate, {} differ", passed, failed);
    if failed > 0 {
        std::process::exit(1);
    }
}
