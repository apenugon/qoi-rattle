# Scope of the proofs

## Claims

The [public functions](qoi/src/lib.rt) have no preconditions. They are total under Rattle's model, including
on malformed files and invalid dimensions. The proof covers termination, arithmetic, casts and memory accesses.

- `decode_header` returns exactly the result of `header` in the [specification](qoi/specs/Lib.antt).
  It can succeed when later parts of the file are missing.
- `decode_to_vec` returns exactly the result of `decode`. A bad header gives `InvalidHeader`.
  Bad chunks, a partial run at the end, an incorrect marker or trailing data give `InvalidData`.
  The decoder accepts redundant encodings, including repeated references to the same index.
- `encode_to_vec` rejects exactly the arrays and dimensions that fail `fits`. Otherwise the actual decoder
  returns the same dimensions, inferred channel count, sRGB flag and original bytes. The
  [example](example/src/main.rt) uses both contracts to prove this for every input satisfying `fits`.

The decoder is a function on mathematical lists of natural numbers. The implementation works on byte slices.
The theorem connects the two for all byte slices representable on the target platform. The decoder's table
starts at transparent black, the previous pixel at opaque black. Every pixel updates its slot, even during runs.

The [proof of encoding](qoi/proofs/Writing.antt) maintains a statement for every possible continuation long
enough to contain the end marker. Flushing the current run or extending it preserves that statement. The final
continuation is the actual eight-byte marker. This also gives [uniqueness](qoi/specs/Lemmas.antt) of the input
for a successful file.

## Limits

A person still has to compare the model with [QOI 1.0](https://qoiformat.org/qoi-specification.pdf). The proof
does not establish a unique or optimal stream, canonical encoder choices, equivalence with any other implementation,
color conversion, visual quality, a time bound or a memory bound. The Rust comparison and speed measurements are
experiments. Benchmarks and tests use I/O and assertions outside the total codec.

The 400-million-pixel limit comes from the Rust crate. At four channels the output alone can occupy 1.6 GB.
The implementation grows output incrementally. Memory exhaustion can terminate the program, as can stack
exhaustion. Totality in this model excludes neither. A caller should inspect dimensions and impose a smaller
limit suited to its environment.

## Trusted components

Read Rattle's
[threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md).
The specification, contracts, front end, AnTT checker, machine and operating system models, standard library
contracts and build tools must all be trusted. Compiler mistakes can cause the verified program to differ from
the source the reader sees. Caches can also be stale. Rattle is a research preview and the port has no security audit.

No target in this repository adds an axiom or skips a proof. There is no unsafe code or foreign call in the codec.
The executable checks concern the binaries built here. A consumer needs to build and verify its own target.
Only a successful `bazel build //...` gives the complete verdict. See the [quickstart](README.md#quickstart).
