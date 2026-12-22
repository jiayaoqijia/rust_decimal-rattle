---
name: rust_decimal-rattle
description: "Use rust_decimal-rattle, the Rust crate `rust_decimal` proved in Rattle. Use when Rattle code (.rt files) needs exact decimal numbers, amounts of money, prices, tax, rounding to cents or to a number of places, printing or reading decimals, when porting Rust code that uses `rust_decimal::Decimal`, or when a proof has to say what such a sum, product or rounding is."
license: GPL-3.0-only
---

# rust_decimal-rattle

`Decimal`: a sign, a mantissa below 2^96 and a scale from 0 to 28, with the answers of the Rust crate `rust_decimal`
1.43.0. Making decimals, `checked_add`, `checked_sub`, `checked_mul`, the operators `+ - *` and `+= -= *=`, `Ord`,
`==`, `From` for integers, `to_i64` and the other whole-part conversions, `fract`, `normalize`, the rounding functions
and `to_string` are proved against definitions in whole numbers, so your own proofs can build on them. `checked_div`
and `/` are proved to give the quotient to half a unit of its last place (`specs.Quotient`); their exact digits, and
`from_str`, are only tested.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `rust_decimal-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/rust_decimal-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "rust_decimal_rattle")
   local_path_override(module_name = "rust_decimal_rattle", path = "../rust_decimal-rattle")
   ```

3. Add `"@rust_decimal_rattle//rust_decimal"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`.

[`example`](../../example) totals an invoice in cents and is proved not to panic. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use rust_decimal::{Decimal, RoundingStrategy};

let price = Decimal::new(1999, 2);                          // 19.99
let line = price.checked_mul(Decimal::new(3, 0));            // Some(59.97)
let total = price * Decimal::from(3) + Decimal::new(5, 3);   // 59.975; panics where checked_ gives None
let more = total > price;                                    // true
let whole = total.to_i64();                                  // Some(59), cut toward 0
let cents = Decimal::new(2675, 3).round_dp(2);               // 2.68, half to even
let down = Decimal::new(2675, 3).round_dp_with_strategy(2, RoundingStrategy::ToZero); // 2.67
let text = cents.to_string();                                // "2.68"
let read = "12_345.67".parse::<Decimal>();                    // Ok(12345.67)
```

- **In proved code, prefer the `checked_` forms.** `+`, `-` and `*` panic where those give `None`, so a proof that
  they don't panic needs the fact that the checked form gives a value. `None` means the result doesn't fit even at
  scale 0, or division by 0. `/` may panic, and its proof says nothing about when.
- **`Ord` and `==` compare values**: `1.0 == 1.00`, and `-0 == 0`.
- There is no `%`, no scientific notation and no `maths` feature. The README has the list.

## Prove with it

`Rattle.rust_decimal.specs` has the definitions. A proof sees a decimal as its fields `negative` (`Bool`), `mantissa`
and `scale` (`ℕ`).

| Word | Meaning |
|:--|:--|
| `half_even v p` | `v / p` rounded half to even |
| `fit v s` | `some (m, k)`: `v` at scale `s`, rounded at the largest scale `k ≤ min(s, 28)` where `m < 2^96`; or `none` |
| `add_sub subtract n1 m1 s1 n2 m2 s2` | `some (n, m, s)` of the sum or difference, or `none` |
| `product n1 m1 s1 n2 m2 s2` | `some (n, m, s)` of the product, or `none` |
| `order n1 m1 s1 n2 m2 s2` | The `Ordering` of the two values |
| `rounded way dp n m s` | `(n, m, s)` rounded to `dp` places |
| `cut away n m s` | The whole part that `trunc`, `floor` and `ceil` give, with the sign kept |
| `text n m s` | The bytes that `to_string` writes |

| After | The fact is |
|:--|:--|
| `a.checked_add(b)` | `Some it ↦ add_sub false a.negative a.mantissa a.scale b.negative … ≡ some (it.negative, it.mantissa, it.scale)` |
| `a.checked_mul(b)` | The same with `product` |
| `a + b`, `a * b` | `add_sub false … ≡ some (result.negative, result.mantissa, result.scale)`, or `product`; a panic only where it is `none` |
| `a.checked_div(b)`, `a / b` | `Some it ↦ Quotient a.mantissa a.scale b.mantissa b.scale it.mantissa it.scale`, which is `Near m (m2 * 10 ^ s1) (m1 * 10 ^ (s2 + k))`: m · m2 · 10^s1 within half of m2 · 10^s1 of m1 · 10^(s2 + k) |
| `a.to_i64()` | `Some it ↦ it ≡ signed a.negative (a.mantissa / 10 ^ a.scale)` |
| `a.round_dp(dp)` | `rounded types.MidpointNearestEven dp a.negative a.mantissa a.scale ≡ (result.negative, …)` |
| `a.to_string()` | `result ≡ text a.negative a.mantissa a.scale` |

`Rattle.rust_decimal.specs.Laws` has lemmas to cite, such as `fit_small` (a value below 2^96 at scale up to 28 is kept
as it is), `half_even_le` and `order_by_sides`.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
