# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Every decimal is in range.** The type `Decimal` carries the fact that its mantissa is below 2^96 and its scale at
most 28, and every function that makes one proves it.

**The arithmetic gives the result of the definitions.** For every two decimals, `checked_add`, `checked_sub` and
`checked_mul` give exactly the sign, the mantissa and the scale of `add_sub` and `product` in
[`rust_decimal/specs/Arithmetic.antt`](rust_decimal/specs/Arithmetic.antt), or `None` exactly when those give none.
The definitions are whole numbers: the exact sum or product, and `fit`, which rounds it half to even at the largest
scale up to 28 where it is below 2^96. The operators `+`, `-` and `*`, and `+=`, `-=` and `*=`, give the same, and
panic only where the checked form gives `None`.

**The order, rounding and text.** `cmp` is the order of the two values as integers at scale 28, and `==` holds exactly
when that order says equal. The traits `Ord` and `PartialOrd` give that order, and their laws (a total order, which
agrees with `==`) follow from Rattle's lemmas on integers. `From` for the integer types gives the number at scale 0,
and `to_i64`, `to_u64`, `to_i128` and `to_u128` the whole part cut toward 0, or `None` where it doesn't fit.
`fract` gives the digits after the point, and `normalize` the same value with no zero at the end of its digits after
the point. `round_dp_with_strategy` and the functions on top of it give
`rounded` for each strategy. `to_string` gives the bytes of `text`.

**Nothing panics, and every call ends,** except `from_parts`, `new`, `from_i128_with_scale`, `From<i128>`,
`From<u128>` and the operators, which panic as the crate's do for a scale above 28, a number that doesn't fit or a
result that doesn't fit. `/` and `/=` may panic, at a divisor of 0 or a quotient that doesn't fit, but the proof
doesn't say when. The quotient that `checked_div`, `/` and `/=` give is proved to be within half a unit of its last
place of the exact quotient (`Quotient` in [`specs/Arithmetic.antt`](rust_decimal/specs/Arithmetic.antt)), along every
way through the crate's long division: the exact first quotient, the digits added a few at a time, the digit dropped
when one too many fit, the rounding on the remainder, and the zeros dropped at the end. `from_str` is proved only to end
and give a decimal in range.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- One block is `unsafe`: `to_string` turns its bytes into a `String` without a check, and the proof shows that they are
  ASCII, and so UTF-8. No crate here calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Are the definitions the crate's? | They follow the crate's source, and 600,000 cases give the crate's answers, in the tests |
| Which digits and sign do `checked_div`, `/` and `/=` give, and when does `/` panic? | That the quotient is the exact one to half a unit of its last place, but not which last place, the side of a tie or the sign. The tests compare it with the crate |
| What does `from_str` give? | Only that it ends, and that its decimal is in range. The tests compare it with the crate |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definitions** in [`rust_decimal/specs`](rust_decimal/specs), and the contracts of the copied packages `ruint`
  and `itoa`, which are proved in the same build.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
