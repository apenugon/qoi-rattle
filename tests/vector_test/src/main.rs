// Copyright 2026 The qoi-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Read the Rust oracle's records and emit Rattle's encodings for the Rust decoder.
use qoi::{decode_header, decode_to_vec, encode_to_vec, Error};

fn field(data: &[u8], off: usize) -> u32 {
    u32::from_be_bytes([data[off], data[off+1], data[off+2], data[off+3]])
}

fn record<'a>(src: &'a [u8], at: &mut usize) -> &'a [u8] {
    let n = field(src, *at).swap_bytes() as usize;
    *at += 4;
    let data = &src[*at..*at+n];
    *at += n;
    data
}

fn malformed() {
    let file = [113u8,111,105,102,0,0,0,1,0,0,0,1,4,0,255,1,2,3,4,0,0,0,0,0,0,0,1];
    assert!(decode_to_vec(&file).unwrap().1.as_slice() == &[1,2,3,4]);
    for len in 0..file.len() {
        assert!(decode_to_vec(&file[..len]).is_err());
        assert!(decode_header(&file[..len]).is_ok() == (len >= 14));
    }
    for i in 19..27 {
        let mut bad = file;
        bad[i] ^= 1;
        assert!(decode_to_vec(&bad) == Err(Error::InvalidData));
    }
    let mut long = file.to_vec();
    long.push(1);
    assert!(decode_to_vec(&long).is_err());
    for i in [0usize,1,2,3,4,7,8,11,12,13] {
        let mut bad = file;
        bad[i] = if i == 7 || i == 11 { 0 } else { 255 };
        assert!(decode_to_vec(&bad) == Err(Error::InvalidHeader));
    }
    let mut run = [113u8,111,105,102,0,0,0,1,0,0,0,1,4,1,192,0,0,0,0,0,0,0,1];
    for t in 0..256 {
        run[14] = t as u8;
        assert!(decode_to_vec(&run).is_ok() == (t < 128 || t == 192));
    }
    assert!(encode_to_vec(&[], 0, 8).is_err());
    assert!(encode_to_vec(&[0; 2], 1, 1).is_err());
    assert!(encode_to_vec(&[0; 5], 1, 1).is_err());
    assert!(encode_to_vec(&[], u32::MAX, u32::MAX).is_err());
}

fn main() {
    malformed();
    let src = std::fs::read(&std::env::args().nth(1).unwrap()).unwrap();
    let mut answers = Vec::new();
    let mut at = 0;
    let mut count = 0;
    while at < src.len() {
        let encoded = record(&src, &mut at);
        let pixels = record(&src, &mut at);
        let (h, y) = decode_to_vec(encoded).unwrap();
        assert!(decode_header(encoded) == Ok(h));
        assert!(h.width == field(encoded, 4) && h.height == field(encoded, 8));
        assert!(h.channels == encoded[12] && h.colorspace == encoded[13]);
        assert!(y.as_slice() == pixels);
        let out = encode_to_vec(pixels, h.width, h.height).unwrap();
        let (again, roundtrip) = decode_to_vec(&out).unwrap();
        assert!(again.width == h.width && again.height == h.height);
        assert!(again.channels == h.channels && again.colorspace == 0);
        assert!(roundtrip.as_slice() == pixels);
        answers.extend_from_slice(&(out.len() as u32).to_le_bytes());
        answers.extend_from_slice(&out);
        count += 1;
    }
    assert!(count == 1344);
    std::fs::write(&std::env::args().nth(2).unwrap(), &answers).unwrap();
    println!("Rattle decode: {} passed, 0 failed", count);
}
