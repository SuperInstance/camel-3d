//! Golden pins for the stage-2 timing harness's deterministic counts.
//!
//! The timing itself is non-deterministic and is not pinned here; the
//! filter-decided counts, exact fall-through counts, overflow counts, sign
//! histogram and staged-vs-exact disagreements are deterministic functions of
//! the fixed seeds and N, and are asserted so any change to the predicate, the
//! RNG or the distributions breaks this test.
//!
//! Note on terminology: stage 1's RESULTS.md "filter hits" column actually
//! counted exact fall-throughs (Path::Exact). Here `filter_decided` is the
//! true filter hit (Path::Filter) and `exact_fallthrough` is Path::Exact.

#[path = "../bench_common.rs"]
mod bench_common;

use bench_common::{gen_quads, stage2_counts, Counts, DISTRIBUTIONS, TIMING_N};

struct Pin {
    name: &'static str,
    filter_decided: u64,
    exact_fallthrough: u64,
    overflows: u64,
    sign_minus: u64,
    sign_zero: u64,
    sign_plus: u64,
    disagreements: u64,
}

// Measured on 2026-12-30 at N = TIMING_N (1e6) with the fixed stage-1 seeds.
// filter_decided + exact_fallthrough == N for every row; overflows == 0.
const PINS: [Pin; 4] = [
    Pin {
        name: "uniform_cube",
        filter_decided: 1_000_000,
        exact_fallthrough: 0,
        overflows: 0,
        sign_minus: 500_517,
        sign_zero: 0,
        sign_plus: 499_483,
        disagreements: 0,
    },
    Pin {
        name: "clustered",
        filter_decided: 665_941,
        exact_fallthrough: 334_059,
        overflows: 0,
        sign_minus: 333_287,
        sign_zero: 334_059,
        sign_plus: 332_654,
        disagreements: 0,
    },
    Pin {
        name: "integer_grid",
        filter_decided: 1_000_000,
        exact_fallthrough: 0,
        overflows: 0,
        sign_minus: 499_998,
        sign_zero: 0,
        sign_plus: 500_002,
        disagreements: 0,
    },
    Pin {
        name: "cad_realistic",
        filter_decided: 1_000_000,
        exact_fallthrough: 0,
        overflows: 0,
        sign_minus: 499_829,
        sign_zero: 0,
        sign_plus: 500_171,
        disagreements: 0,
    },
];

#[test]
fn golden_stage2_counts() {
    for (i, (name, seed, gen)) in DISTRIBUTIONS.iter().enumerate() {
        let pin = &PINS[i];
        assert_eq!(pin.name, *name, "pin/distribution order mismatch");
        let quads = gen_quads(*seed, *gen, TIMING_N);
        let c: Counts = stage2_counts(&quads);
        assert_eq!(
            c.filter_decided, pin.filter_decided,
            "{name}: filter-decided pin"
        );
        assert_eq!(
            c.exact_fallthrough, pin.exact_fallthrough,
            "{name}: exact-fallthrough pin"
        );
        assert_eq!(c.overflows, pin.overflows, "{name}: overflow pin");
        assert_eq!(c.sign_minus, pin.sign_minus, "{name}: sign -1 pin");
        assert_eq!(c.sign_zero, pin.sign_zero, "{name}: sign 0 pin");
        assert_eq!(c.sign_plus, pin.sign_plus, "{name}: sign +1 pin");
        assert_eq!(
            c.disagreements, pin.disagreements,
            "{name}: disagreement pin"
        );
        assert_eq!(
            c.filter_decided + c.exact_fallthrough,
            TIMING_N as u64,
            "{name}: counts must partition N"
        );
    }
}
