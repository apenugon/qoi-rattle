---
name: qoi-rattle
description: Use QOI images in Rattle, port the qoi slice API and prove RGB or RGBA round trips.
license: GPL-3.0-only
---

# qoi-rattle

Use this library in research programs on x86-64 Linux. It is unaudited. The proofs target Rattle commit
`3237c1496bb7566637d2bacf51c67d8c984d4e56`.

## Build

Check for sibling checkouts of `rattle` and `qoi-rattle`. Set up the consumer's `MODULE.bazel` with the actual paths.

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")
bazel_dep(name = "qoi_rattle")
local_path_override(module_name = "qoi_rattle", path = "../qoi-rattle")
```

Add `"@qoi_rattle//qoi"` and `"@rattle//library/std"` to the consumer's dependencies. See the
[example](../../example/src/main.rt) for a complete program. Run `bazel build //...` in the consumer checkout
to verify that program.

## Choose a function

- Call `qoi::decode_header(&data)` to check the first 14 bytes. Read the width, height, channels and color space.
  This leaves all chunks unchecked. Apply an application-specific pixel limit here before decoding.
- Call `qoi::decode_to_vec(&data)` on one complete file. Handle `InvalidHeader` and `InvalidData`. The output
  pairs the header with the interleaved pixel bytes. A run extending past the final pixel or trailing junk fails.
- Call `qoi::encode_to_vec(&pixels, width, height)` to write a complete sRGB file. Check for `InvalidImage`.
  Use tightly packed row-major RGB or RGBA. Dimensions must be positive with at most 400 million pixels.
  This API infers the channel count from the array length.

Handle errors in total functions with a match. Avoid assuming a unique byte representation for a given image.
For upstream streaming APIs, caller-owned buffers, channel overrides and detailed errors, see the
[limits](../../README.md#what-is-missing).

## Reason from the contract

Import the definitions from `Rattle.qoi.specs`. `fits w h y ≡ true` says the image fits the limits.
`Encoded w h y r` covers both returns. For `Ok x` it gives
`decode x ≡ Ok (info w h (channels w h y) 0, y)`. The other two functions return exactly `header x` and
`decode x`. Use [round_trip and unique](../../qoi/specs/Lemmas.antt) for caller proofs.

Use the [quickstart](../../README.md#quickstart) to exercise both directions against Rust. When modifying a
chunk, test a malformed and a valid case and check the mathematical definition against QOI 1.0.
