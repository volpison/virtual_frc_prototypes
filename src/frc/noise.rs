//! Blue noise: a tile of thresholds in which neighbouring pixels differ a lot, made once by the
//! void-and-cluster method (Ulichney, 1993).
//!
//! Compared with the 4 by 4 Bayer pattern it has no visible grid, so the flipping looks like fine
//! grain instead of a net. The tile is built when first used, takes a few milliseconds, and is
//! always the same: the random start comes from a fixed seed.

use std::sync::OnceLock;

/// The tile is `SIDE` by `SIDE` pixels and wraps around at its edges.
pub const SIDE: usize = 32;
/// The number of pixels in the tile, and of different thresholds (ranks 0 to `COUNT - 1`).
pub const COUNT: usize = SIDE * SIDE;
/// How far one pixel's energy reaches, in pixels (the width of the Gaussian).
const SIGMA: f64 = 1.5;
/// The seed of the random start: a fixed number, so the tile never changes.
const SEED: u64 = 0x5EED_B10E;

/// The tile, built on first use: for each pixel (row by row) its rank from 0 to `COUNT - 1`.
pub fn table() -> &'static [u16] {
    static TABLE: OnceLock<Vec<u16>> = OnceLock::new();
    TABLE.get_or_init(|| build(SEED))
}

/// The rank of the pixel (`x`, `y`): the tile repeats over the screen.
pub fn rank(table: &[u16], x: u32, y: u32) -> u16 {
    table[(y as usize % SIDE) * SIDE + x as usize % SIDE]
}

/// A small, fixed random generator (an LCG): all the tile needs, with no crate.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }
}

/// How much each pixel is crowded by the ones around it, kept up to date as ones come and go.
struct Energy {
    /// The crowding of each pixel, by the ones of the pattern.
    e: Vec<f64>,
    /// The crowding a one adds at offset (dx, dy) on the wrapped tile.
    kernel: Vec<f64>,
}

impl Energy {
    fn new() -> Self {
        let mut kernel = vec![0.0; COUNT];
        for dy in 0..SIDE {
            for dx in 0..SIDE {
                // distance on the wrapped tile: the short way round
                let wx = dx.min(SIDE - dx) as f64;
                let wy = dy.min(SIDE - dy) as f64;
                kernel[dy * SIDE + dx] = (-(wx * wx + wy * wy) / (2.0 * SIGMA * SIGMA)).exp();
            }
        }
        Energy {
            e: vec![0.0; COUNT],
            kernel,
        }
    }

    /// Add (`sign` = 1.0) or take away (`sign` = -1.0) a one at pixel `p`.
    fn update(&mut self, p: usize, sign: f64) {
        let (px, py) = (p % SIDE, p / SIDE);
        for y in 0..SIDE {
            let dy = (y + SIDE - py) % SIDE;
            for x in 0..SIDE {
                let dx = (x + SIDE - px) % SIDE;
                self.e[y * SIDE + x] += sign * self.kernel[dy * SIDE + dx];
            }
        }
    }
}

/// The pixel with the highest crowding among the ones: the tightest cluster.
fn tightest_cluster(energy: &Energy, ones: &[bool]) -> usize {
    let mut best = usize::MAX;
    for (p, _) in ones.iter().enumerate().filter(|(_, &one)| one) {
        if best == usize::MAX || energy.e[p] > energy.e[best] {
            best = p;
        }
    }
    best
}

/// The pixel with the lowest crowding among the zeros: the largest void.
fn largest_void(energy: &Energy, ones: &[bool]) -> usize {
    let mut best = usize::MAX;
    for (p, _) in ones.iter().enumerate().filter(|(_, &one)| !one) {
        if best == usize::MAX || energy.e[p] < energy.e[best] {
            best = p;
        }
    }
    best
}

/// Make the tile: every pixel gets a different rank, and low ranks are spread evenly, so that
/// the pixels under any threshold are spread evenly too.
fn build(seed: u64) -> Vec<u16> {
    // 1. A random start with about one pixel in ten set, then evened out: move the tightest
    //    cluster into the largest void until the move would put it back where it was.
    let mut rng = Lcg(seed);
    let mut ones = vec![false; COUNT];
    let start = COUNT / 10;
    let mut set = 0;
    while set < start {
        let p = rng.next() as usize % COUNT;
        if !ones[p] {
            ones[p] = true;
            set += 1;
        }
    }
    let mut energy = Energy::new();
    for (p, _) in ones.iter().enumerate().filter(|(_, &one)| one) {
        energy.update(p, 1.0);
    }
    for _ in 0..COUNT * 4 {
        let cluster = tightest_cluster(&energy, &ones);
        ones[cluster] = false;
        energy.update(cluster, -1.0);
        let void = largest_void(&energy, &ones);
        ones[void] = true;
        energy.update(void, 1.0);
        if void == cluster {
            break;
        }
    }

    let mut ranks = vec![0u16; COUNT];

    // 2. Take the ones away one at a time, tightest cluster first: the last one left gets rank 0.
    let mut left = ones.clone();
    let mut left_energy = Energy::new();
    left_energy.e.copy_from_slice(&energy.e);
    for rank in (0..start).rev() {
        let p = tightest_cluster(&left_energy, &left);
        left[p] = false;
        left_energy.update(p, -1.0);
        ranks[p] = rank as u16;
    }

    // 3. From the start pattern, fill the largest void each time until every pixel has a rank.
    for rank in start..COUNT {
        let p = largest_void(&energy, &ones);
        ones[p] = true;
        energy.update(p, 1.0);
        ranks[p] = rank as u16;
    }
    ranks
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shortest distance between two of the pixels with a rank under `limit`, squared, on the
    /// wrapped tile.
    fn closest_pair_squared(table: &[u16], limit: u16) -> usize {
        let pts: Vec<(usize, usize)> = (0..COUNT)
            .filter(|&p| table[p] < limit)
            .map(|p| (p % SIDE, p / SIDE))
            .collect();
        let mut best = usize::MAX;
        for (i, a) in pts.iter().enumerate() {
            for b in &pts[i + 1..] {
                let dx = a.0.abs_diff(b.0);
                let dy = a.1.abs_diff(b.1);
                let (dx, dy) = (dx.min(SIDE - dx), dy.min(SIDE - dy));
                best = best.min(dx * dx + dy * dy);
            }
        }
        best
    }

    /// How uneven the number of pixels under `limit` is over every 8 by 8 window of the wrapped
    /// tile: the variance of the counts. Even spreading gives a small number.
    fn window_variance(table: &[u16], limit: u16) -> f64 {
        let mut counts = vec![];
        for wy in 0..SIDE {
            for wx in 0..SIDE {
                let mut n = 0;
                for y in 0..8 {
                    for x in 0..8 {
                        if table[((wy + y) % SIDE) * SIDE + (wx + x) % SIDE] < limit {
                            n += 1;
                        }
                    }
                }
                counts.push(f64::from(n));
            }
        }
        let mean = counts.iter().sum::<f64>() / counts.len() as f64;
        counts.iter().map(|c| (c - mean) * (c - mean)).sum::<f64>() / counts.len() as f64
    }

    /// White noise for comparison: the same ranks in a random order.
    fn shuffled(seed: u64) -> Vec<u16> {
        let mut rng = Lcg(seed);
        let mut v: Vec<u16> = (0..COUNT as u16).collect();
        for i in (1..COUNT).rev() {
            v.swap(i, rng.next() as usize % (i + 1));
        }
        v
    }

    #[test]
    fn every_rank_is_used_exactly_once() {
        let mut seen = vec![false; COUNT];
        for &r in table() {
            assert!(!seen[usize::from(r)], "rank {r} twice");
            seen[usize::from(r)] = true;
        }
        assert!(seen.iter().all(|&s| s));
        assert_eq!(table().len(), COUNT);
    }

    #[test]
    fn the_tile_is_always_the_same() {
        assert_eq!(build(SEED), table());
        assert_ne!(
            build(SEED),
            build(SEED + 1),
            "another seed gives another tile"
        );
    }

    #[test]
    fn the_tile_repeats_over_the_screen() {
        let t = table();
        assert_eq!(rank(t, 3, 5), rank(t, 3 + 32, 5 + 64));
        assert_eq!(rank(t, 0, 0), t[0]);
    }

    #[test]
    fn low_ranks_are_far_apart() {
        let t = table();
        // 102 points in 1024 pixels: an ideal grid would be about 3.2 pixels apart; the method
        // keeps every pair at least 2 pixels apart, where white noise puts some side by side
        let blue = closest_pair_squared(t, 102);
        let white = closest_pair_squared(&shuffled(7), 102);
        assert!(blue >= 4, "closest pair squared: {blue}");
        assert!(blue > white, "{blue} against white noise {white}");
    }

    #[test]
    fn every_threshold_spreads_the_pixels_evenly() {
        let t = table();
        let white = shuffled(7);
        for limit in [64, 256, 512, 768] {
            let blue_var = window_variance(t, limit);
            let white_var = window_variance(&white, limit);
            assert!(
                blue_var < white_var / 3.0,
                "limit {limit}: blue {blue_var}, white {white_var}"
            );
        }
    }
}
