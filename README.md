# Copyright (c) Support Intelligence, Inc. 2020-2026. All Rights Reserved.

# Holloman3 — Content Fingerprinting Crate

[![Crate](https://img.shields.io/badge/crate-holloman3-blue)](https://cask.io/crates/holloman3)
[![GitHub](https://img.shields.io/badge/github-wessorh/yara--x--holloman3-black)](https://github.com/wessorh/yara-x-holloman3)
[![License](https://img.shields.io/badge/license-Apache%202.0-blue)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.80%2B-orange)](https://rust-lang.org)

Content fingerprinting via Hilbert curve mapping and Lanczos-3 downsampling.
Produces compact 16-byte fingerprints suitable for file identification,
clustering, deduplication, and threat detection. AVX2-accelerated on x86\_64.
Zero dependencies.

## Installation

```toml
[dependencies]
holloman3 = "3.0.0"
```

## Quick Start

```rust
use holloman3;

let data = std::fs::read("sample.exe").unwrap();

// 16-byte raw fingerprint
let fp = holloman3::fingerprint(&data).unwrap();

// Human-readable hex string with order prefix (33 chars)
let fp_str = holloman3::fingerprint_str(&data).unwrap();
// => "k45664f7c2d1a4f9900000b0800000000"

// Cluster-ID for database matching (34 chars)
let cid = holloman3::cluster_id(&data).unwrap();
// => "k.45664f7c2d1a4f9900000b0800000000"

// Runtime capability check
println!("AVX2: {}", holloman3::is_avx2_available());
```

## How It Works

### The Fingerprint Pipeline

```
File bytes
  → Hilbert curve order calculation (file size → order 1..15)
  → AVX2 d2xy batch conversion (8 distances per SIMD instruction)
  → Hilbert buffer mapping (zero-fill + coordinate lookup)
  → Lanczos-3 two-pass separable downsampling (size×size → 4×4)
  → 90° clockwise rotation
  → 16-byte fingerprint
```

### Hilbert Curve Mapping

The Hilbert curve is a space-filling curve that maps a 1D sequence onto a
2D grid while preserving spatial locality. Adjacent bytes in the file map
to nearby positions in 2D space. The curve order $n$ produces a
$2^n \times 2^n$ grid with $4^n$ points.

The order is computed from file size:
$$order = \lceil \log_2(filesize) / 2 \rceil$$

| Order | Grid Size | Points | Max File | Fill at 479 KB |
|-------|-----------|--------|----------|----------------|
| 8 | 256×256 | 65,536 | 64 KB | — |
| 9 | 512×512 | 262,144 | 256 KB | — |
| 10 | 1024×1024 | 1,048,576 | 1 MB | 46% |
| 11 | 2048×2048 | 4,194,304 | 4 MB | — |
| 12 | 4096×4096 | 16,777,216 | 16 MB | — |

Files under 1,024 bytes (order < 5) are rejected — the Hilbert curve is
too small for the Lanczos-3 kernel to extract meaningful features.

### Lanczos-3 Downsampling

The Hilbert-mapped image is downsampled to a 4×4 grayscale grid using the
Lanczos-3 kernel, a high-quality resampling filter:

$$L(x) = \begin{cases} 1 & x = 0 \\ \frac{\sin(\pi x)}{\pi x} \cdot \frac{\sin(\pi x/3)}{\pi x/3} & 0 < |x| < 3 \\ 0 & |x| \geq 3 \end{cases}$$

The implementation uses a **separable two-pass** approach (vertical then
horizontal) with **fixed-point integer arithmetic** (BITS=14, SCALE=16384).
This matches the holloman5 C reference implementation exactly, producing
bit-identical output.

### AVX2 Acceleration

On x86\_64 CPUs with AVX2 or AVX-512F, the d2xy batch processes 8
distances per SIMD instruction using the Lam-Shapiro algorithm. The
buffer mapping uses AVX2 coordinate loads (2×64-bit loads per 4 bytes
processed). Memory zeroing uses 128-byte unrolled VMOVDQA stores.

Without AVX2, `fingerprint()` returns `None`. There is no scalar fallback.

## Partial Matching and Clustering

### How Similar Files Produce Similar Fingerprints

The Hilbert curve preserves spatial locality: bytes that are adjacent in
the file map to nearby positions in the 2D Hilbert image. The Lanczos-3
kernel averages 6×6 source pixel neighborhoods into each of the 16 output
pixels. This means:

- **Identical files** produce identical fingerprints (exact match)
- **Near-identical files** (e.g., the same malware packed with different
  timestamps or encryption salts) produce identical or very close
  fingerprints — the Lanczos kernel's low-pass filtering removes
  superficial byte differences
- **Similar files** (e.g., variants of the same malware family) produce
  fingerprints that are close in Hamming distance — the structural
  similarity survives the downsampling
- **Different files** produce distinct fingerprints — the Hilbert curve
  scatters bytes across the 2D grid differently for different content

### Hamming Distance as a Similarity Metric

For two fingerprints $A$ and $B$ of the same order (same file size
range), the Hamming distance $d_H(A, B)$ measures how many output pixels
differ. Files from the same malware family typically have $d_H < 60$
(out of 128 bits). Unrelated files have $d_H > 90$.

The order prefix in the cluster-ID enables $O(1)$ rejection of
different-sized files — files of different orders can never produce
matching fingerprints because they use different Hilbert curves.

### Clustering Applications

- **Malware family identification**: cluster samples by fingerprint
  similarity to identify variants of the same threat
- **Phishing kit detection**: fingerprint the legitimate login page, then
  match phishing clones by their structural similarity to the target
- **Firmware version tracking**: identify IoT devices running specific
  firmware builds by fingerprinting the binary
- **Document deduplication**: find duplicate or near-duplicate files
  across large storage systems

## API Reference

### `fingerprint(data: &[u8]) -> Option<[u8; 16]>`

Raw 16-byte fingerprint. Returns `None` for empty data, files under 1 KB,
or CPUs without AVX2.

### `fingerprint_str(data: &[u8]) -> Option<String>`

Human-readable fingerprint string. Format: `<order_char><32 hex chars>`
(33 characters). Example: `"k45664f7c2d1a4f9900000b0800000000"`.

### `cluster_id(data: &[u8]) -> Option<String>`

Cluster-ID for database indexing. Format: `<order_char>.<32 hex chars>`
(34 characters). Example: `"k.45664f7c2d1a4f9900000b0800000000"`.

The dot separator distinguishes cluster-IDs from fingerprints. The order
prefix enables partitioning databases by file size range.

### `is_avx2_available() -> bool`

Runtime AVX2/AVX-512F detection. Returns `true` on supported CPUs.

## Order Alphabet

The order character encodes the Hilbert curve order (1–15):

```
Order:  1  2  3  4  5  6  7  8  9 10 11 12 13 14 15
Char:      c  d  e  f  g  h  i  j  k  m  n  o  p  q
```

Orders 0–1 are degenerate (single-point curves) and unused. Characters
`a`, `b`, and `l` are reserved — `l` is skipped to avoid visual ambiguity
with the digit `1`.

## Requirements

- **CPU**: x86\_64 with AVX2 or AVX-512F instruction set
- **Memory**: O(4^order) — up to ~1 GB for order 15 (72 MB files)
- **Files**: Minimum 1,024 bytes (order ≥ 5)
- **Rust**: 1.80+ (for `std::sync::LazyLock` support)

## Integration with YARA-X

See [INTEGRATION.md](INTEGRATION.md) for a step-by-step guide to exposing
holloman3 as a YARA-X module. The four-step process:

1. Add `holloman3` dependency to `Cargo.toml`
2. Define the protobuf schema with `yara.module_options`
3. Implement the module's `main_fn` (three function calls)
4. Feature-gate and build

## License

This crate is licensed under the Apache License, Version 2.0.

Apache 2.0 includes a binding patent grant (Section 3) and defensive
termination — if you file a patent lawsuit alleging that holloman3
infringes your patents, your patent license terminates. This replaces
the previous custom patent pledge with a standard, court-tested,
OSI-approved license.

See [LICENSE](LICENSE) for the full terms. [PATENTS.md](PATENTS.md)
summarises the patent provisions.

## See Also

- [INTEGRATION.md](INTEGRATION.md) — how to integrate holloman3 as a YARA-X module
- [PATENTS.md](PATENTS.md) — patent grant summary (Apache 2.0 §3)
- [GitHub Repository](https://github.com/wessorh/yara-x-holloman3) — source code and releases
- [cask.io](https://cask.io/crates/holloman3) — crate distribution on cask.io
