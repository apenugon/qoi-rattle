# Third-party sources

This project is licensed under [GPL-3.0-only](LICENSE). The licenses below apply to their respective materials.

## QOI 1.0

The [format specification](https://qoiformat.org/qoi-specification.pdf) by Dominic Szablewski defines the header,
pixel cache, chunk tags, differences, runs and end marker used by [the model](qoi/specs/Lib.antt). The implementation
and proofs here are original.

## Rust crate

The public names, default color space and 400-million-pixel limit follow
[aldanor/qoi-rust 0.4.1](https://github.com/aldanor/qoi-rust/tree/e97077e527618a07413f7895a3792a6859afac59).
Copyright © 2022 Ivan Smirnov, under [MIT](licenses/qoi/LICENSE-MIT) or
[Apache-2.0](licenses/qoi/LICENSE-APACHE). The Rust oracle and benchmark use that version through Cargo.
No Rust codec source is bundled here.

## Build

[Rattle and its standard library](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56)
use Apache-2.0. Built executables include standard library code.
