// Copyright (c) Support Intelligence, Inc. 2020-2026. All Rights Reserved.
//! AVX2-accelerated Hilbert operations.
//! Uses std::arch::x86_64 intrinsics, matching holloman5 assembly.

#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

/// Shared zero vector.
#[cfg(target_arch = "x86_64")]
unsafe fn ymm_zero() -> __m256i { _mm256_setzero_si256() }

/// Shared ones vector (all lanes = 1).
#[cfg(target_arch = "x86_64")]
unsafe fn ymm_one() -> __m256i { _mm256_set1_epi32(1) }

/// Hilbert d2xy batch: 8 distances per AVX2 iteration.
/// Matches holloman5 hilbert_avx2.s exactly.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
pub unsafe fn d2xy_batch_avx2(distances: &[u32], packed: &mut [u64], order: u32) {
    let one = unsafe { ymm_one() };
    let zero = unsafe { ymm_zero() };
    let mut i = 0usize;
    let chunk_count = distances.len() / 8;

    for _ in 0..chunk_count {
        let d_lo = unsafe { _mm_loadu_si128(distances.as_ptr().add(i) as *const __m128i) };
        let d_hi = unsafe { _mm_loadu_si128(distances.as_ptr().add(i + 4) as *const __m128i) };
        let mut ymm0 = unsafe { _mm256_inserti128_si256(_mm256_castsi128_si256(d_lo), d_hi, 1) };
        let mut ymm1 = zero;
        let mut ymm2 = zero;
        let mut ymm3 = one;

        for _ in 0..order {
            // ymm4 = rx = (d>>1) & 1
            let ymm4 = unsafe { _mm256_and_si256(_mm256_srli_epi32(ymm0, 1), one) };
            // ymm5 = ry = (d ^ rx) & 1
            let ymm5 = unsafe { _mm256_and_si256(_mm256_xor_si256(ymm0, ymm4), one) };
            // ymm6 = ry==0, ymm7 = rx==1, ymm8 = reflect_mask
            let ymm6 = unsafe { _mm256_cmpeq_epi32(ymm5, zero) };
            let ymm7 = unsafe { _mm256_cmpeq_epi32(ymm4, one) };
            let ymm8 = unsafe { _mm256_and_si256(ymm6, ymm7) };
            // ymm9 = s - 1
            let ymm9 = unsafe { _mm256_sub_epi32(ymm3, one) };
            // REFLECT before swap (matches assembly order)
            let ymm10 = unsafe { _mm256_sub_epi32(ymm9, ymm1) };
            ymm1 = unsafe { _mm256_blendv_epi8(ymm1, ymm10, ymm8) };
            let ymm10 = unsafe { _mm256_sub_epi32(ymm9, ymm2) };
            ymm2 = unsafe { _mm256_blendv_epi8(ymm2, ymm10, ymm8) };
            // SWAP when ry==0
            let ymm10 = unsafe { _mm256_blendv_epi8(ymm1, ymm2, ymm6) };
            ymm2 = unsafe { _mm256_blendv_epi8(ymm2, ymm1, ymm6) };
            ymm1 = ymm10;
            // x += s*rx, y += s*ry
            ymm1 = unsafe { _mm256_add_epi32(ymm1, _mm256_mullo_epi32(ymm3, ymm4)) };
            ymm2 = unsafe { _mm256_add_epi32(ymm2, _mm256_mullo_epi32(ymm3, ymm5)) };
            // d >>= 2, s <<= 1
            ymm0 = unsafe { _mm256_srli_epi32(ymm0, 2) };
            ymm3 = unsafe { _mm256_slli_epi32(ymm3, 1) };
        }
        // Pack x,y into u64
        let x_lo = unsafe { _mm256_slli_epi64(_mm256_cvtepi32_epi64(_mm256_castsi256_si128(ymm1)), 32) };
        let x_hi = unsafe { _mm256_slli_epi64(_mm256_cvtepi32_epi64(_mm256_extracti128_si256(ymm1, 1)), 32) };
        let y_lo = unsafe { _mm256_cvtepu32_epi64(_mm256_castsi256_si128(ymm2)) };
        let y_hi = unsafe { _mm256_cvtepu32_epi64(_mm256_extracti128_si256(ymm2, 1)) };
        unsafe {
            _mm256_storeu_si256(packed.as_mut_ptr().add(i) as *mut __m256i, _mm256_or_si256(x_lo, y_lo));
            _mm256_storeu_si256(packed.as_mut_ptr().add(i + 4) as *mut __m256i, _mm256_or_si256(x_hi, y_hi));
        }
        i += 8;
    }
    // Scalar remainder
    for j in i..distances.len() {
        let (x, y) = super::hilbert::d2xy(order, distances[j] as u64);
        packed[j] = ((x as u64) << 32) | (y as u64);
    }
}

/// Map source bytes to Hilbert-ordered destination using AVX2 coordinate loads.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
pub unsafe fn map_buffer_avx2(src: &[u8], dst: &mut [u8], curve: &[u64], dimension: u32) -> usize {
    let total = curve.len();
    zero_buffer_avx2(dst.as_mut_ptr(), total);
    let dim = dimension as usize;
    let count = src.len().min(total);

    let mut i = 0usize;
    let chunk_count = count / 4;
    for _ in 0..chunk_count {
        let coords_lo = unsafe { _mm256_loadu_si256(curve.as_ptr().add(i) as *const __m256i) };
        let coords_hi = unsafe { _mm256_loadu_si256(curve.as_ptr().add(i + 2) as *const __m256i) };
        let c = [
            unsafe { _mm256_extract_epi64(coords_lo, 0) } as u64,
            unsafe { _mm256_extract_epi64(coords_lo, 1) } as u64,
            unsafe { _mm256_extract_epi64(coords_hi, 0) } as u64,
            unsafe { _mm256_extract_epi64(coords_hi, 1) } as u64,
        ];
        for k in 0..4 {
            let idx = (c[k] >> 32) as usize;
            let idy = (c[k] & 0xFFFFFFFF) as usize;
            *dst.get_unchecked_mut(idy * dim + idx) = *src.get_unchecked(i + k);
        }
        i += 4;
    }
    for j in i..count {
        let (x, y) = super::hilbert::d2xy(super::hilbert::calculate_order(total as u64), j as u64);
        *dst.get_unchecked_mut(y as usize * dim + x as usize) = *src.get_unchecked(j);
    }
    total
}

/// Fast zero-fill via AVX2 256-bit stores. 128 bytes per unrolled iteration.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
pub unsafe fn zero_buffer_avx2(buf: *mut u8, len: usize) {
    let zero = unsafe { ymm_zero() };
    let mut ptr = buf;
    let end = unsafe { buf.add(len) };
    let end_aligned = unsafe { buf.add(len & !31) };
    while ptr < end_aligned.wrapping_sub(127) {
        unsafe {
            _mm256_storeu_si256(ptr as *mut __m256i, zero);
            _mm256_storeu_si256(ptr.add(32) as *mut __m256i, zero);
            _mm256_storeu_si256(ptr.add(64) as *mut __m256i, zero);
            _mm256_storeu_si256(ptr.add(96) as *mut __m256i, zero);
        }
        ptr = unsafe { ptr.add(128) };
    }
    while ptr < end_aligned {
        unsafe { _mm256_storeu_si256(ptr as *mut __m256i, zero); }
        ptr = unsafe { ptr.add(32) };
    }
    while ptr < end {
        unsafe { *ptr = 0; }
        ptr = unsafe { ptr.add(1) };
    }
}
