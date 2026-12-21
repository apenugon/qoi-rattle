// Copyright 2026 The qoi-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Exchange length-prefixed images. On a second pass Rust reads the Rattle files.
use std::{env, fs};
use std::io::{BufWriter, Write};

fn record(dst: &mut impl Write, bytes: &[u8]) {
    dst.write_all(&(bytes.len() as u32).to_le_bytes()).unwrap();
    dst.write_all(bytes).unwrap();
}

fn pop<'a>(src: &mut &'a [u8]) -> &'a [u8] {
    let n = u32::from_le_bytes(src[..4].try_into().unwrap()) as usize;
    let (x, rest) = src[4..].split_at(n);
    *src = rest;
    x
}

fn write_vectors(path: &str) {
    let mut dst = BufWriter::new(fs::File::create(path).unwrap());
    let mut seed = 0x51a3409bcd123456u64;
    let mut random = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 56) as u8
    };
    for ch in [3, 4] {
        for w in [1, 2, 3, 5, 7, 16, 31, 61, 62, 63, 124, 125, 256, 1023] {
            for h in [1, 2, 7] {
                for mode in 0..16 {
                    let mut y = Vec::new();
                    let mut p = [0, 0, 0, 255u8];
                    for i in 0..w*h {
                        let v = random();
                        match mode {
                            0 => (),
                            1 => p.fill(0),
                            2 => p.fill(255),
                            3 => p = [0, (i % 2) as u8, 0, 255],
                            4 => p = [v % 3, v % 4, v % 5, 255],
                            5 => p = [i as u8, 0, 0, 255],
                            6 => p = [v & 192, v & 128, 0, 255],
                            7 => p = [(i / 62) as u8, 0, 255, 255],
                            8 => p[..3].iter_mut().for_each(|x| *x = x.wrapping_add(random() % 4).wrapping_sub(2)),
                            9 => {
                                let g = (v % 64).wrapping_sub(32);
                                p[1] = p[1].wrapping_add(g);
                                for j in [0, 2] {
                                    p[j] = p[j].wrapping_add(g).wrapping_add(random() % 16).wrapping_sub(8);
                                }
                            }
                            _ if mode == 10 && v < 235 => (),
                            _ => p = [random(), random(), random(), random()],
                        }
                        y.extend_from_slice(&p[..ch]);
                    }
                    let mut encoded = qoi::encode_to_vec(&y, w, h).unwrap();
                    encoded[13] = (mode % 2) as u8;
                    let (header, pixels) = qoi::decode_to_vec(&encoded).unwrap();
                    assert_eq!(pixels, y);
                    assert_eq!((header.width, header.height), (w, h));
                    record(&mut dst, &encoded);
                    record(&mut dst, &pixels);
                }
            }
        }
    }
    dst.flush().unwrap();
}

fn main() {
    let args: Vec<_> = env::args().collect();
    if args.len() == 2 {
        return write_vectors(&args[1]);
    }
    let cases = fs::read(&args[1]).unwrap();
    let replies = fs::read(&args[2]).unwrap();
    let mut src = &cases[..];
    let mut back = &replies[..];
    let mut count = 0;
    while !src.is_empty() {
        let orig = pop(&mut src);
        let expected = pop(&mut src);
        let encoded = pop(&mut back);
        let (h, decoded) = qoi::decode_to_vec(encoded).unwrap();
        assert_eq!(&encoded[..13], &orig[..13]);
        assert_eq!(encoded[13], 0);
        assert_eq!(h.n_bytes(), expected.len());
        assert_eq!(decoded, expected);
        count += 1;
    }
    assert!(back.is_empty());
    assert_eq!(count, 1344);
    println!("Rust decode: {count} passed, 0 failed");
}
