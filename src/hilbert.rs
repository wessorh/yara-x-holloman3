// Copyright (c) Support Intelligence, Inc. 2020-2026. All Rights Reserved.
//! Hilbert curve operations: order calculation, d2xy mapping.

/// Compute Hilbert order for `buffer_size` bytes.
/// Returns ceil(log2(n)/2), clamped [1, 15].
pub fn calculate_order(buffer_size: u64) -> u32 {
    if buffer_size == 0 { return 1; }
    let mut n = buffer_size - 1;
    let mut order = 0u32;
    while n > 0 { n >>= 1; order += 1; }
    ((order + 1) >> 1).max(1).min(15)
}

/// Side length of a Hilbert curve: 2^order.
pub fn get_dimension(order: u32) -> u32 { 1u32 << order }

/// Total points in a Hilbert curve: 4^order.
pub fn total_points(order: u32) -> u64 { 1u64 << (order * 2) }

/// Convert a distance along the Hilbert curve to (x, y) coordinates.
/// Classic Lam-Shapiro algorithm.
pub fn d2xy(order: u32, mut d: u64) -> (u32, u32) {
    let n = 1u32 << order;
    let mut x: u32 = 0;
    let mut y: u32 = 0;
    let mut s: u32 = 1;
    while s < n {
        let rx = ((d >> 1) & 1) as u32;
        let ry = ((d ^ rx as u64) & 1) as u32;
        if ry == 0 {
            if rx == 1 { x = s - 1 - x; y = s - 1 - y; }
            (x, y) = (y, x);
        }
        x += s * rx; y += s * ry;
        d >>= 2; s <<= 1;
    }
    (x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn order_calculation() {
        assert_eq!(calculate_order(1), 1);
        assert_eq!(calculate_order(16), 2);
        assert_eq!(calculate_order(256), 4);
        assert_eq!(calculate_order(1024 * 1024), 10);
    }

    #[test]
    fn d2xy_roundtrip() {
        let order = 3;
        let total = total_points(order) as usize;
        let mut seen = vec![false; total];
        for d in 0..total as u64 {
            let (x, y) = d2xy(order, d);
            let idx = y as usize * get_dimension(order) as usize + x as usize;
            assert!(!seen[idx], "duplicate at ({x},{y})");
            seen[idx] = true;
        }
    }
}
