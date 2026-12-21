// Copyright 2026 The qoi-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The Rattle and Rust benchmarks compile this same file.
use std::hint::black_box;
use std::time::Instant;

fn image(mode: u8) -> Vec<u8> {
    let mut data = Vec::new();
    let mut seed = 20261221u64;
    for i in 0..262144 {
        let v = (i + 1) as u8;
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pixel = if mode == 0 {
            [17, 53, 111, 255]
        } else if mode == 1 {
            [v, v, v, 255]
        } else {
            ((seed >> 32) as u32).to_le_bytes()
        };
        data.extend_from_slice(&pixel);
    }
    data
}

fn bench(mode: u8, name: &str, encode: bool) {
    let data = image(mode);
    let file = qoi::encode_to_vec(&data, 512, 512).unwrap();
    let mut best = u64::MAX;
    let rounds = 32;
    for _ in 0..7 {
        let start = Instant::now();
        for _ in 0..rounds {
            if encode {
                black_box(qoi::encode_to_vec(black_box(&data), 512, 512).unwrap());
            } else {
                black_box(qoi::decode_to_vec(black_box(&file)).unwrap());
            }
        }
        let ns = start.elapsed().as_nanos() as u64;
        if ns < best {
            best = ns;
        }
    }
    let rate = 262144 * rounds * 10000 / best;
    let action = if encode { "encode" } else { "decode" };
    println!("{} {} | {} bytes | {}.{} MP/s", name, action, file.len(), rate / 10, rate % 10);
}

pub fn all() {
    for encode in [true, false] {
        bench(0, "flat", encode);
        bench(1, "ramp", encode);
        bench(2, "noise", encode);
    }
}
