// Copyright (c) Support Intelligence, Inc. 2020-2026. All Rights Reserved.
//! Fixed-point Lanczos-3 two-pass downsampling and 90° rotation.
//! Ported from holloman5 C implementation (lanczos_avx2_optimized.c).
//! Matches yara-g fingerprint output exactly.

const BITS: i32 = 14;
const SCALE_FACTOR: f64 = (1i64 << BITS) as f64;
const ROUND_OFFSET: i32 = 1 << (BITS - 1);

fn lanczos3(x: f64) -> f64 {
    if x > 3.0 { return 0.0; }
    if x == 0.0 { return 1.0; }
    let b = x * std::f64::consts::PI;
    let c = b / 3.0;
    (b.sin() * c.sin()) / (b * c)
}

fn clip(v: i32, min: i32, max: i32) -> i32 {
    if v < min { min } else if v > max { max } else { v }
}

fn u8_clamp(x: i32) -> u8 {
    if x < 0 { 0 } else if x > 255 { 255 } else { x as u8 }
}

#[derive(Clone, Copy)]
struct Weight { weight: f64, offset: i32 }

/// Build Lanczos kernel weights for downsampling input_size → output_size.
fn make_double_kernel(input_size: i32, output_size: i32) -> (Vec<f64>, Vec<f64>, Vec<i16>, i32) {
    let scale = output_size as f64 / input_size as f64;
    let step = if scale < 1.0 { scale } else { 1.0 };
    let support = 3.0 / step;
    let mut taps = (support.ceil() as i32) * 2;
    if taps > input_size { taps = input_size & !1; }

    let xstep = 1.0 / scale;
    let mut xmid = (input_size - output_size) as f64 / (output_size * 2) as f64;
    let mut weights = vec![0.0f64; (output_size as usize) * (taps as usize)];
    let mut sums = vec![0.0f64; output_size as usize];
    let mut offsets = vec![0i16; output_size as usize];

    for i in 0..output_size {
        let left = (xmid.ceil() as i32) - taps / 2;
        let x = clip(left, 0, if input_size - taps > 0 { input_size - taps } else { 0 });
        offsets[i as usize] = x as i16;
        let mut sum = 0.0;
        let w = &mut weights[(i as usize) * (taps as usize)..];
        for j in 0..taps as usize { w[j] = 0.0; }
        for j in 0..taps {
            let src = left + j;
            let weight = lanczos3(((xmid - src as f64).abs()) * step);
            let src_clamped = (clip(src, x, input_size - 1) - x) as usize;
            w[src_clamped] += weight;
            sum += weight;
        }
        sums[i as usize] = sum;
        xmid += xstep;
    }
    (weights, sums, offsets, taps)
}

/// Convert floating-point weights to fixed-point i16 coefficients.
fn make_integer_kernel(taps: i32, size: i32, w: &[f64], sums: &[f64]) -> Vec<i16> {
    let t = taps as usize;
    let mut coeffs = vec![0i16; (size as usize) * t];
    let mut sorted: Vec<Weight> = vec![Weight{weight:0.0, offset:0}; t];
    for i in 0..size as usize {
        for j in 0..t { sorted[j].weight = w[i*t+j]; sorted[j].offset = j as i32; }
        sorted.sort_by(|a, b| b.weight.abs().partial_cmp(&a.weight.abs()).unwrap());
        let mut diff = 0.0f64;
        let scale = SCALE_FACTOR / sums[i];
        for j in 0..t {
            let wv = sorted[j].weight * scale + diff;
            let iw = (wv + 0.5).floor();
            coeffs[i * t + sorted[j].offset as usize] = iw as i16;
            diff = wv - iw;
        }
    }
    coeffs
}

/// Vertical pass: downsamples columns from input_size → 4.
fn v_scale(dst: &mut [u8], src: &[u8], coeffs: &[i16], offsets: &[i16], taps: i32,
           src_width: i32, out_height: i32, _dst_pitch: i32, src_pitch: i32) {
    let t = taps as usize;
    let pitch = src_pitch as usize;
    let sw = src_width as usize;
    for x in 0..sw {
        let col: Vec<u8> = (0..pitch).map(|r| src.get(r * pitch + x).copied().unwrap_or(0)).collect();
        for out_y in 0..out_height as usize {
            let off = offsets[out_y] as usize;
            let c = &coeffs[out_y * t..(out_y+1)*t];
            let mut sum = ROUND_OFFSET;
            for j in 0..t {
                let sy = off + j;
                if sy < col.len() { sum += c[j] as i32 * col[sy] as i32; }
            }
            dst[out_y * sw + x] = u8_clamp(sum >> BITS);
        }
    }
}

/// Horizontal pass: downsamples rows from input_size → 4.
fn h_scale(dst: &mut [u8], src: &[u8], coeffs: &[i16], offsets: &[i16], taps: i32,
           width: i32, height: i32, _dst_pitch: i32, src_pitch: i32) {
    let t = taps as usize;
    for y in 0..height as usize {
        let src_row = &src[y * src_pitch as usize..];
        for out_x in 0..width as usize {
            let off = offsets[out_x] as usize;
            let c = &coeffs[out_x * t..(out_x+1)*t];
            let mut sum = ROUND_OFFSET;
            for j in 0..t {
                let sx = off + j;
                if sx < src_row.len() { sum += c[j] as i32 * src_row[sx] as i32; }
            }
            dst[y * width as usize + out_x] = u8_clamp(sum >> BITS);
        }
    }
}

/// Two-pass Lanczos-3: size×size → 4×4 (16 bytes).
pub fn downsample(input: &[u8], size: i32) -> [u8; 16] {
    let (v_weights, v_sums, v_offsets, v_taps) = make_double_kernel(size, 4);
    let v_coeffs = make_integer_kernel(v_taps, 4, &v_weights, &v_sums);
    let mut intermediate = vec![0u8; (size * 4) as usize];
    v_scale(&mut intermediate, input, &v_coeffs, &v_offsets, v_taps, size, 4, 4, size);

    let (h_weights, h_sums, h_offsets, h_taps) = make_double_kernel(size, 4);
    let h_coeffs = make_integer_kernel(h_taps, 4, &h_weights, &h_sums);
    let mut result = [0u8; 16];
    h_scale(&mut result, &intermediate, &h_coeffs, &h_offsets, h_taps, 4, 4, 4, size);
    result
}

/// Rotate 4×4 matrix 90° clockwise. Matches holloman5 C implementation.
pub fn rotate_90_cw(fp: &mut [u8; 16]) {
    let m: [usize; 16] = [12, 8, 4, 0, 13, 9, 5, 1, 14, 10, 6, 2, 15, 11, 7, 3];
    let orig = *fp;
    for i in 0..16 { fp[i] = orig[m[i]]; }
}
