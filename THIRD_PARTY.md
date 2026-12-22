# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## ruint-rattle

[ruint-rattle](https://github.com/jiayaoqijia/ruint-rattle/tree/cc566dc0b235065ec8672c9529049428289cec1b) at commit
`cc566dc0b235065ec8672c9529049428289cec1b`, by the same author, under GPL-3.0. Its package `ruint`, with its proofs, is
the package `ruint` here, unchanged. It comes in turn from evm-rattle, and its names from the Rust crate
[`ruint`](https://github.com/alloy-rs/ruint), copyright (c) 2022 Remco Bloemen, under the [MIT
license](licenses/ruint/LICENSE).

## itoa-rattle

[itoa-rattle](https://github.com/jiayaoqijia/itoa-rattle/tree/f3ce8bd41659d1994adf3bd63f36d011f022c8d2) at commit
`f3ce8bd41659d1994adf3bd63f36d011f022c8d2`, by the same author, under GPL-3.0. Its package `itoa` is the package `itoa`
here. One contract is new: `Buffer::format` also says that its text is the decimal text of the integer
(`ensures spelled`), with a proof of three steps in `itoa/proofs/Integers.antt`. Its interface is that of the Rust
crate [`itoa`](https://github.com/dtolnay/itoa) by David Tolnay, under the [MIT](licenses/itoa/LICENSE-MIT) or the
[Apache 2.0](licenses/itoa/LICENSE-APACHE) license.

## The Rust crate `rust_decimal`

[`rust_decimal`](https://github.com/paupino/rust-decimal/tree/8592462ca2d928ea46e6358e530a5c7d4b38f7d6) 1.43.0 is
copyright (c) 2016 Paul Mason, under the [MIT license](licenses/rust_decimal/LICENSE). The names of the types, the
functions and the error texts in `rust_decimal/src` are the crate's, and what each one does was read from its source.
No code is copied: the arithmetic here works in 256-bit words, where the crate works in 32-bit ones.
