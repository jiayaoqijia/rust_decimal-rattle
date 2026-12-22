<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">rust_decimal-rattle</h1>

<p align="center">
  <strong>96-bit decimal numbers for money, with exact arithmetic, rounding and printing that are proved</strong>
  <br />
  The Rust crate <a href="https://github.com/paupino/rust-decimal/tree/8592462ca2d928ea46e6358e530a5c7d4b38f7d6"><code>rust_decimal</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-one%20block%2C%20proved-brightgreen" alt="unsafe: one block, proved" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20rust__decimal%201.43.0-600%2C000%20cases-blue" alt="tested against rust_decimal 1.43.0: 600,000 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/paupino/rust-decimal"><img src="https://img.shields.io/badge/port%20of-rust__decimal-dea584?logo=rust&amp;logoColor=white" alt="port of: rust_decimal" /></a>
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

> [!IMPORTANT]
> **Proved:** making decimals, from integers too; `checked_add`, `checked_sub`, `checked_mul` and the operators `+`,
> `-`, `*`, `+=`, `-=`, `*=` and unary `-`, which panic only where the checked form gives `None`; `Ord`, `PartialOrd`
> and `==`; `round_dp` with every rounding strategy, `trunc`, `fract`, `normalize`, `to_i64`, `to_u64`, `to_i128`,
> `to_u128` and `to_string`. Each is proved against a definition in whole numbers, for every input. `checked_div`,
> `/` and `/=` are proved to give the quotient to half a unit of its last place. **Tested, but not proved:** how many
> decimal places the quotient has, its sign, how a tie is rounded, when it is `None`, and reading a decimal from text,
> which is proved only to end without overflow. **Missing:** `%`, scientific notation, and the maths of the feature `maths`. The
> [whole list](#what-is-missing) is below.

`rust_decimal` is the Rust crate for amounts of money and other numbers that must not lose a cent to binary fractions: a
sign, a mantissa below 2^96 and a scale from 0 to 28, so that 12.50 is 1250 at scale 2. Its arithmetic keeps every digit
while it can, and rounds, half to even, only when a result needs more than 96 bits. Here each of those steps is proved
to give exactly the result of a definition over whole numbers: the sum is the exact sum at the larger scale, rounded at
the largest scale where it fits, and the same for the product, the rounding to a number of places, and the text.

```rust
use rust_decimal::{Decimal, RoundingStrategy};

let price = Decimal::new(1999, 2);                                                   // 19.99
let mut total = price * Decimal::from(3);                                            // 59.97
total += Decimal::new(5, 3);
println!("{}", total.to_string());                                                   // 59.975
println!("{}", total > price);                                                       // true
println!("{:?}", Decimal::new(-7505, 2).to_i64());                                   // Some(-75)
println!("{}", Decimal::new(2675, 3).round_dp(2).to_string());                       // 2.68
println!("{}", Decimal::new(-2675, 3).round_dp_with_strategy(2, RoundingStrategy::ToZero).to_string()); // -2.67
println!("{}", Decimal::ONE.checked_div(Decimal::new(3, 0)).unwrap().to_string());   // 0.3333333333333333333333333333
```

| Claim | Basis |
|:--|:--|
| `checked_add`, `checked_sub` and `checked_mul` give exactly the result of the definitions in [`rust_decimal/specs`](rust_decimal/specs), with the crate's rounding, signs of zero and `None` | **Proved**, for every two decimals |
| `+`, `-`, `*`, `+=`, `-=` and `*=` give what the checked forms give, and panic only where those give `None` | **Proved** |
| `cmp`, `<` and the rest, and `==` order decimals by their values, and `Ord`'s laws hold | **Proved** |
| `From` for every integer type, `to_i64`, `to_u64`, `to_i128`, `to_u128`, `fract` and `normalize` give the crate's values | **Proved** |
| `round_dp_with_strategy`, `round_dp`, `round`, `trunc`, `floor` and `ceil` round as each of the seven strategies says | **Proved**, for every decimal and number of places |
| `to_string` writes the digits, the zeros, the point and the sign as the crate does | **Proved** |
| Every decimal keeps a mantissa below 2^96 and a scale of at most 28, and nothing panics or overflows | **Proved**, except `from_parts` and `new` with a scale above 28, which panic as in the crate |
| `checked_div`, `/` and `/=` give the quotient to half a unit of its last place | **Proved**, for every input |
| `checked_div`, `/` and `from_str` give the crate's answers | **Tested**, in 160,000 cases. Proved to end without overflow |
| It gives the same answers as the Rust crate, in 600,000 cases | **Tested** |
| It takes less time than the Rust crate to round and to write text, and 1.7 to 3.2 times as long to add, multiply, divide and read text | **Measured**, on one machine |

**Related work.** A search on GitHub found no other port of `rust_decimal` to Rattle. The arithmetic runs on the
256-bit words of [ruint-rattle](https://github.com/jiayaoqijia/ruint-rattle), and the digits of the mantissa come from
[itoa-rattle](https://github.com/jiayaoqijia/itoa-rattle), both copied here with their proofs.

## Features

- **Exact until it can't be**: a sum or product keeps every digit while it fits in 96 bits, and is rounded half to even
  at the largest scale where it fits, as in the crate.
- **The crate's signs of zero**: `0 - x`, a difference or product that is 0, a rounded zero and the whole part of
  -0.5 keep or drop the sign as the crate does, and `-0` is printed as the crate prints it.
- **Seven rounding strategies**, from `MidpointNearestEven` to `ToPositiveInfinity`, to any number of places.
- **The Rust crate's names and types**, so a program for `rust_decimal` needs few changes.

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
git clone https://github.com/jiayaoqijia/rust_decimal-rattle.git
cd rust_decimal-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release > ../vectors/rust_decimal.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/rust_decimal.txt
```

The first build also checks the proofs of Rattle's standard library, which took about 25 minutes on 8 cores. This
library's own proofs take a few minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "rust_decimal_rattle")
local_path_override(module_name = "rust_decimal_rattle", path = "../rust_decimal-rattle")
```

Then add `"@rust_decimal_rattle//rust_decimal"` to the `deps` of your target, beside `"@rattle//library/std"`.

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. A decimal is three fields, a
sign, a mantissa and a scale, and the type says that the mantissa is below 2^96 and the scale at most 28. The contracts
speak of these fields, and the definitions in [`rust_decimal/specs`](rust_decimal/specs) say what the crate does with
them in whole numbers. Rounding, for instance:

```
-- v / p rounded to the nearest whole number, and to the even one of two that are as near
half_even v p = cond (ltb p (2 * (v % p)) || (eqb (2 * (v % p)) p && eqb (v / p % 2) 1)) (v / p + 1) (v / p)

-- v at scale s as a mantissa and a scale: at the largest scale up to s and up to 28 where v, rounded half to even,
-- is below 2^96. None if it doesn't fit even at scale 0.
fit v s = fit_from (suc (min s max_scale)) v s (s - max_scale)
```

The sum of two decimals is `fit` of the exact sum at the larger scale, and their product `fit` of the exact product at
the sum of the scales, with the crate's own way for small mantissas and for zeros written out case by case. The order
compares the two values brought to scale 28, as integers. The code works in 256-bit words, which are large enough for
every exact sum and product, and the proof shows that each word holds the whole number that the definition names.

```mermaid
flowchart LR
    src["<b>rust_decimal/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>rust_decimal/specs</b><br/>the definitions in whole numbers"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>rust_decimal/proofs</b><br/>answers to the goals"] --> antt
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
| `new`, `try_new`, `from_i128_with_scale`, `try_from_i128_with_scale`, `from_parts` | The decimal of the number and the scale, or the crate's error, or a panic only for a scale above 28 or a number that doesn't fit |
| `scale`, `mantissa`, `is_zero`, `is_sign_negative`, `set_sign_negative`, `neg`, `abs` | The fields, as the crate gives them |
| `checked_add`, `checked_sub` | `add_sub`: the other one where one is 0, and `0 - x` is `-x`; else the exact sum at the larger scale, rounded half to even at the largest scale where it fits, or `None` |
| `checked_mul` | `product`: 0 where one is 0; the crate's way for two mantissas below 2^32; else `fit` of the exact product, or `None` |
| `cmp`, `==`, `Ord`, `PartialOrd` | The order of the two values, so `1.0 == 1.00` and `-0 == 0`; a total order, by Rattle's lemmas on integers |
| `+`, `-`, `*`, `+=`, `-=`, `*=` | As `checked_add`, `checked_sub` and `checked_mul`; a panic only where those give `None` |
| unary `-` | The other sign, also for a 0, as in the crate |
| `From<i8>` to `From<i128>`, `From<u8>` to `From<u128>` | The number at scale 0, never a negative 0; `i128` and `u128` panic only beyond 96 bits |
| `to_i64`, `to_u64`, `to_i128`, `to_u128` | The whole part, cut toward 0, or `None` where it doesn't fit; the unsigned ones give `None` for any value whose sign is set |
| `fract` | The digits after the point at the same scale, as `self - self.trunc()` gives them |
| `normalize` | The same value, with no zero at the end of the digits after the point, and a 0 at scale 0 that isn't negative |
| `round_dp_with_strategy`, `round_dp`, `round` | `rounded`: the value cut at the given place, and one more where the strategy says so; a scale at or below it is kept, and a 0 is not negative |
| `trunc`, `floor`, `ceil` | `cut`: the whole part with the sign kept, and one more away from 0 for `floor` of a negative value and `ceil` of a positive one with a fraction |
| `to_string`, `Display` | `text`: `-` where the sign is set, the digits with zeros in front up to the scale, and a point before the last `scale` of them |
| `checked_div`, `/`, `/=` | `Quotient`: the mantissa m at scale k is within 1 / (2 · 10^k) of the exact quotient, so it is the exact quotient rounded at its last place; they end, and the decimal is in range |
| `from_str` | That it ends, and that the decimal it gives is in range |

The laws in [`rust_decimal/specs/Laws.antt`](rust_decimal/specs/Laws.antt), such as `fit_small` (a value that already
fits is kept as it is) and `order_by_sides`, can be cited by a program that uses the library.
[`example`](example) totals an invoice and its tax in cents, with a proof that it can't panic whatever the amounts.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. The definitions follow the crate's source, and the tests are what show that they are the crate's answers.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes. A program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones, in `rust_decimal` alone:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 868 | 365 | 781 |

Rattle's default tactic closes most goals by itself, with a dozen lemmas of one or two lines each about powers of 10,
products and rounding. By hand are the order, where the code compares two sums of words and the definition two
integers; the three ways of the product; and the proof that the text is ASCII, so that it is a `String`. The laws of
`Ord` come from Rattle's lemmas on the order of integers, by the value at scale 28. The quotient of the division is by hand too: each
way through the long division ends in a small lemma about a quotient m, a divisor a and a value b with
|2 · m · a − 2 · b| ≤ a, and the zeros dropped at the end keep it.

## Design

**One function rounds.** `fit` takes an exact whole number and its scale, and finds the largest scale up to 28 where
the value, rounded half to even, is below 2^96. Addition, subtraction and multiplication each work out the exact result
in a 256-bit word and hand it to `fit`, so the rounding is proved once.

```mermaid
flowchart LR
    a["two decimals"] --> exact["exact result<br/>in 256 bits"]
    exact --> fit["fit: the largest scale<br/>up to 28 where it fits"]
    fit -- "fits" --> d["decimal"]
    fit -- "not even at scale 0" --> none["None"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    class fit step
```

**The crate's quirks are part of the definition.** Where the crate takes a faster way that gives another result, such
as a product of two small mantissas whose scales add up to more than 47, which it gives as 0, or `trunc` and `ceil` of
-0.5, which keep the sign and give -0, the definition takes the same way, so the proof covers what the crate does and
not what it might be expected to do.

**The order compares two sums.** Each value is brought to scale 28; the left side takes what is above 0 on one side
and below 0 on the other, so that no subtraction is needed, and the proof shows that this is the order of the two
integers.

## API

| Part | Available |
|:--|:--|
| `Decimal` | `new`, `try_new`, `from_i128_with_scale`, `try_from_i128_with_scale`, `from_parts`, the constants `ZERO` to `MAX` and `MIN`, `scale`, `mantissa`, `is_zero`, `is_sign_negative`, `is_sign_positive`, `set_sign_negative`, `set_sign_positive`, `neg`, `abs`, `checked_add`, `checked_sub`, `checked_mul`, `checked_div`, the operators `+ - * /`, unary `-`, `+= -= *= /=`, `cmp`, `==`, `Ord`, `PartialOrd`, `From` for the integer types, `to_i64`, `to_u64`, `to_i128`, `to_u128`, `fract`, `normalize`, `round_dp`, `round_dp_with_strategy`, `round`, `trunc`, `floor`, `ceil`, `to_string`, `Display`, `from_str` and `FromStr` |
| `RoundingStrategy` | The seven strategies that the crate doesn't mark as deprecated |
| `Error` | The crate's five kinds, with its texts |

### What is missing

- `checked_rem`, `%` and `%=`, and the operators on references, such as `&a + &b`.
- Scientific notation: `from_scientific`, `{:e}`, and `to_string` with a precision. Also `from_str_exact` and
  `from_str_radix`.
- `signum`, `rescale`, `round_sf`, `to_i32` and the other narrow conversions, `TryFrom`, the conversions from and to
  floats, `serialize` and `deserialize`.
- The features `maths`, `serde`, `db-postgres` and the others.

### How it differs

- `to_i64`, `to_u64`, `to_i128` and `to_u128` are methods of `Decimal` itself, not of the trait `ToPrimitive`.
- `from_str` reads the same texts as the crate's, which takes no exponent either; `from_scientific` is missing.
- `Error` has the crate's five kinds and texts, but no `ConversionTo` and no conversions to it.

## Use it with an AI model

[`skills/rust_decimal-rattle`](skills/rust_decimal-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/rust_decimal-rattle
/plugin install rust_decimal-rattle@rust_decimal-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/rust_decimal-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Split this bill between three people in cents, and prove that the three shares add up to the total.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`rust_decimal/src`](rust_decimal/src) | The code, with its contracts |
| [`rust_decimal/specs`](rust_decimal/specs) | The definitions, and laws for callers |
| [`rust_decimal/proofs`](rust_decimal/proofs) | The proofs |
| [`ruint`](ruint), [`itoa`](itoa) | 256-bit words and the digits of integers, from ruint-rattle and itoa-rattle, with their proofs |
| [`example`](example) | A small program with a proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 600,000 cases, and compares each answer with what the Rust crate 1.43.0 gave: the sign bit,
the mantissa and the scale of each decimal, `None`, the bytes of each text, and the text of each error. They are

- 60,000 pairs of decimals, each added, subtracted, multiplied, divided and compared: 300,000 cases;
- 40,000 decimals written as text, 40,000 rounded to a random number of places with a random strategy, and 40,000
  given to `round`, `trunc`, `floor` and `ceil`;
- 60,000 texts read with `from_str`: random bytes from digits, `.`, `_`, `+`, `-`, `e` and a space; numbers of up to
  31 digits before the point and 39 after it, with `_` here and there; and the text of a decimal with more digits after
  it, so that it has to be rounded;
- 40,000 more pairs, each given to `+`, `-`, `*` and `/` where the checked form gives a value, to `<`, `<=`, `>`,
  `>=`, `==` and `!=`, to unary `-` and to `+=`; the first of each pair to `normalize`, `fract`, `to_i64`, `to_u64`,
  `to_i128` and `to_u128`; and 40,000 integers made decimals with `From<i64>`, `From<u64>`, `From<i32>` and
  `From<i128>`: 120,000 cases.

The decimals are drawn so that edges come up often: 0, powers of 10, 5 × 10^k, 10^k − 1, mantissas just below 2^96 and
below 2^32 and 2^64, scales 0, 1, 2 and 28, and both signs, a negative zero among them. The [quickstart](#quickstart)
has the commands.

<details>
<summary><b>31 planted bugs, and the build refused each of them</b></summary>

| Planted bug | What refused it |
|:--|:--|
| `try_new` makes 0 negative | the contract of `try_new`, at the number 0 |
| `from_parts` keeps the sign of a 0 | the contract of `from_parts` |
| `0 - x` keeps the sign of `x` | `add_sub`, where the first is 0 |
| A sum takes the sign of the second | `add_sub` |
| A difference that is 0 keeps the sign | `add_sub` |
| `checked_mul` doesn't see a second factor of 0 | `product`, where the second is 0 |
| Ties are rounded up, not to even | `half_even` |
| `fit` takes 2^96 + 1 as the limit | the contract of `limit` |
| `fit` keeps any scale, also above 28 | `fit` |
| `MidpointAwayFromZero` rounds a tie down | `rounded` |
| `ToNegativeInfinity` rounds a positive value up | `rounded` |
| `cmp` swaps the two sides | the proof of the order fails at the swapped sums |
| `to_string` writes `+` for a negative value | `text` |
| `to_string` writes one zero too few after the point | `text`, and a subtraction that could go below 0 |
| `trunc` adds one where nothing was cut off | `cut` |
| `floor` rounds a negative value up | `cut` |
| `fract` keeps the sign of a 0 | the contract of `fract` |
| `normalize` drops a digit that is a 5 | the invariant of its loop |
| `to_i64` drops the sign of a negative whole part | the contract of `to_i64` |
| `to_u64` takes 2^64 as fitting | the conversion to `u64` |
| `+` subtracts | `add_sub`, at the panic of `+` |
| `Ord` swaps the two sides | the contract of `Ord::cmp` |
| `From<u64>` gives one more | `From`'s contract |
| unary `-` gives the absolute value | `Neg`'s contract |
| `*=` adds | the contract of `+` that `*=` now calls |
| `checked_div` rounds up by two | the proof fails at a computed quotient |
| `finish` drops three zeros where it should drop four | the proof fails at a computed mantissa |
| `finish` takes one off the scale for two zeros dropped | the proof fails at a computed scale |
| An exact quotient gets the sum of the scales | the invariant of `Decimal` |
| 2^96 is rounded to the wrong tenth | the proof fails at the computed quotient |
| A step of the long division adds one | the proof fails at a computed step |

Four more were refused too, but by a proof that no longer fit the code's shape, so they are not counted here.

</details>

## Benchmarks

One call, and the lower the better. `Rust` is `rust_decimal` 1.43.0, compiled by rustc 1.97 with LTO. Rattle always
assumes a processor with AVX2, and the last column lets rustc assume it too. The amounts are prices in cents and
quantities with up to three places, as on an invoice.

| Operation | This port | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `checked_add` | 25.2 ns | 7.8 ns | 8.2 ns |
| `checked_mul` | 11.1 ns | 6.4 ns | 6.7 ns |
| `checked_div` | 189 ns | 84.7 ns | 84.3 ns |
| `round_dp(2)` of a product | 53.0 ns | 67.8 ns | 68.5 ns |
| `to_string` | 49.7 ns | 109.9 ns | 109.7 ns |
| `parse` | 38.3 ns | 22.8 ns | 22.8 ns |

These are the best of three runs on a shared cloud machine (AMD EPYC 7B12) that others were using at the time, so small
differences mean little. The load average was 60 to 80 on 32 cores. Addition and division take longer here because they
work in 128- and 256-bit words where the crate takes 32-bit shortcuts for small mantissas. `bazel run //bench` and
`cargo run --release` in `bench/rust` time the same source.

## FAQ

### Why are parts of division and reading text only tested?

The quotient of a division is proved to be the exact one rounded at its last place. Which last place the crate picks,
how it breaks a tie there, and when it gives up are its own choices, and the contract leaves them to the tests. A
contract for reading would have to describe the crate's reader byte by byte. Reading is proved to end without overflow
and to give a decimal in range, and the tests compare both with the crate.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `rust_decimal` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //rust_decimal:rust_decimal.dev` is faster than a build and lists
the goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/rust_decimal-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

rust_decimal-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The types, the functions and their answers follow [`rust_decimal`](https://github.com/paupino/rust-decimal) by Paul
Mason and its contributors, under the [MIT license](licenses/rust_decimal/LICENSE). It has no part in this port. The
256-bit words come from ruint-rattle, after [`ruint`](https://github.com/alloy-rs/ruint), and the digits of integers from
itoa-rattle, after [`itoa`](https://github.com/dtolnay/itoa); their licenses are in [`licenses`](licenses).
[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
