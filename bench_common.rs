//! Shared harness for the camel-3d stage-2 timing benchmark and its golden
//! count pins. Included via `#[path]` from `benches/orient3d_timing.rs` and
//! `tests/timing_golden.rs`; it is NOT part of the library crate.
//!
//! The RNG and the four quad generators are byte-for-byte the stage-1 census
//! generators, so the stage-2 1e6 stream is the first 1e6 draws of the same
//! SplitMix64 stream the stage-1 1e5 census used (same fixed seeds).

use camel_3d::{orient3d_exact, orient3d_traced, Path, Pt3};

/// Predicates per distribution for the stage-2 timing benchmark.
pub const TIMING_N: usize = 1_000_000;

/// Fixed SplitMix64 seeds — the same constants the stage-1 census pinned.
pub const SEED_UNIFORM_CUBE: u64 = 0xC0FF_EE00_0000_0001;
pub const SEED_CLUSTERED: u64 = 0xC0FF_EE00_0000_0002;
pub const SEED_INTEGER_GRID: u64 = 0xC0FF_EE00_0000_0003;
pub const SEED_CAD_REALISTIC: u64 = 0xC0FF_EE00_0000_0004;

/// SplitMix64: fixed seeds, no dependencies, fully deterministic.
pub struct Rng(u64);

impl Rng {
    /// Seeds the stream.
    pub fn new(seed: u64) -> Self {
        Rng(seed)
    }

    /// Next u64 in the stream.
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }

    /// Uniform integer in `[lo, hi]`.
    pub fn int(&mut self, lo: i64, hi: i64) -> i64 {
        let span = (hi - lo) as u64 + 1;
        lo + (self.next() % span) as i64
    }
}

/// A generator producing one quad (four points) per call.
pub type QuadGen = fn(&mut Rng) -> [Pt3; 4];

/// Uniform cube [-1,1]^3 quantized at 1e-6: coordinates in [-1e6, 1e6].
pub fn quad_uniform_cube(r: &mut Rng) -> [Pt3; 4] {
    let pt = |r: &mut Rng| {
        Pt3::new(
            r.int(-1_000_000, 1_000_000),
            r.int(-1_000_000, 1_000_000),
            r.int(-1_000_000, 1_000_000),
        )
    };
    [pt(r), pt(r), pt(r), pt(r)]
}

/// Clustered near-degenerate: a, b, c on the plane z = 0, d within one unit
/// of that plane (|z| <= 1). Half of the queries are exactly coplanar.
pub fn quad_clustered(r: &mut Rng) -> [Pt3; 4] {
    let base = |r: &mut Rng| Pt3::new(r.int(-1_000, 1_000), r.int(-1_000, 1_000), 0);
    let d = Pt3::new(r.int(-1_000, 1_000), r.int(-1_000, 1_000), r.int(-1, 1));
    [base(r), base(r), base(r), d]
}

/// Integer grid [-1000, 1000]^3.
pub fn quad_integer_grid(r: &mut Rng) -> [Pt3; 4] {
    let pt = |r: &mut Rng| {
        Pt3::new(
            r.int(-1_000, 1_000),
            r.int(-1_000, 1_000),
            r.int(-1_000, 1_000),
        )
    };
    [pt(r), pt(r), pt(r), pt(r)]
}

/// CAD-realistic: magnitude ~1e6 at a 1e-3 grid, encoded as integers in
/// [-1e9, 1e9] (scale 1e3).
pub fn quad_cad_realistic(r: &mut Rng) -> [Pt3; 4] {
    let pt = |r: &mut Rng| {
        Pt3::new(
            r.int(-1_000_000_000, 1_000_000_000),
            r.int(-1_000_000_000, 1_000_000_000),
            r.int(-1_000_000_000, 1_000_000_000),
        )
    };
    [pt(r), pt(r), pt(r), pt(r)]
}

/// The four benchmark distributions: (name, seed, generator).
pub const DISTRIBUTIONS: [(&str, u64, QuadGen); 4] = [
    ("uniform_cube", SEED_UNIFORM_CUBE, quad_uniform_cube),
    ("clustered", SEED_CLUSTERED, quad_clustered),
    ("integer_grid", SEED_INTEGER_GRID, quad_integer_grid),
    ("cad_realistic", SEED_CAD_REALISTIC, quad_cad_realistic),
];

/// Generates `n` quads from a fixed-seed stream.
pub fn gen_quads(seed: u64, gen: QuadGen, n: usize) -> Vec<[Pt3; 4]> {
    let mut r = Rng::new(seed);
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        out.push(gen(&mut r));
    }
    out
}

/// Deterministic stage-2 counts over a quad set (the golden-pinnable half of
/// the harness; timing is measured separately and is not deterministic).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    /// Queries the f64 filter decided with its error bound (true filter hits).
    pub filter_decided: u64,
    /// Queries the filter could not decide and fell through to exact i128.
    pub exact_fallthrough: u64,
    /// Queries whose exact determinant did not fit in i128.
    pub overflows: u64,
    /// Staged sign == -1.
    pub sign_minus: u64,
    /// Staged sign == 0.
    pub sign_zero: u64,
    /// Staged sign == +1.
    pub sign_plus: u64,
    /// Staged result disagreed with the pure-exact result.
    pub disagreements: u64,
}

/// Runs the staged (filter+exact) and pure-exact predicates over `quads` and
/// collects the deterministic counts.
pub fn stage2_counts(quads: &[[Pt3; 4]]) -> Counts {
    let mut c = Counts {
        filter_decided: 0,
        exact_fallthrough: 0,
        overflows: 0,
        sign_minus: 0,
        sign_zero: 0,
        sign_plus: 0,
        disagreements: 0,
    };
    for q in quads {
        let staged = orient3d_traced(q[0], q[1], q[2], q[3]);
        let pure = orient3d_exact(q[0], q[1], q[2], q[3]);
        if staged.sign != pure {
            c.disagreements += 1;
        }
        if pure.is_err() {
            c.overflows += 1;
        }
        match staged.path {
            Path::Filter => c.filter_decided += 1,
            Path::Exact => c.exact_fallthrough += 1,
        }
        if let Ok(s) = staged.sign {
            match s {
                -1 => c.sign_minus += 1,
                0 => c.sign_zero += 1,
                _ => c.sign_plus += 1,
            }
        }
    }
    c
}
