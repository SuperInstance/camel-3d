//! K1/K2 denominator print for the Stage 1 and Stage 2 pins.
//! Assertions match the frozen pins. This file does not retune them.

#[path = "../bench_common.rs"]
mod bench_common;

use bench_common::{gen_quads, stage2_counts, DISTRIBUTIONS, TIMING_N};
use camel_3d::{orient3d_exact, orient3d_traced, Path};

const STAGE1_N: usize = 100_000;

#[test]
fn k1_k2_stage1_denominators() {
    let mut disagreements_all = 0u64;
    let mut queries_all = 0u64;
    for (name, seed, gen) in DISTRIBUTIONS {
        let quads = gen_quads(seed, gen, STAGE1_N);
        let mut disagreements = 0u64;
        let mut overflows = 0u64;
        let mut exact_fallthrough = 0u64;
        for q in &quads {
            let staged = orient3d_traced(q[0], q[1], q[2], q[3]);
            let pure = orient3d_exact(q[0], q[1], q[2], q[3]);
            if staged.sign != pure {
                disagreements += 1;
            }
            if pure.is_err() {
                overflows += 1;
            }
            if staged.path == Path::Exact {
                exact_fallthrough += 1;
            }
        }
        let n = STAGE1_N as u64;
        eprintln!(
            "K1/K2 stage1 {name}: disagreements={disagreements}/{n} overflows={overflows}/{n} path_exact={exact_fallthrough}/{n}"
        );
        assert_eq!(disagreements, 0, "{name}: stage1 disagreements");
        assert_eq!(overflows, 0, "{name}: stage1 overflows");
        disagreements_all += disagreements;
        queries_all += n;
    }
    eprintln!("K1 stage1 all: disagreements={disagreements_all}/{queries_all}");
    assert_eq!(queries_all, 400_000);
    assert_eq!(disagreements_all, 0);
}

#[test]
fn k1_k2_stage2_denominators() {
    let mut disagreements_all = 0u64;
    let mut queries_all = 0u64;
    for (name, seed, gen) in DISTRIBUTIONS {
        let quads = gen_quads(seed, gen, TIMING_N);
        let c = stage2_counts(&quads);
        let n = TIMING_N as u64;
        eprintln!(
            "K1/K2 stage2 {name}: disagreements={}/{n} overflows={}/{n} filter_decided={}/{n} exact_fallthrough={}/{n} sign_minus={} sign_zero={} sign_plus={}",
            c.disagreements,
            c.overflows,
            c.filter_decided,
            c.exact_fallthrough,
            c.sign_minus,
            c.sign_zero,
            c.sign_plus
        );
        assert_eq!(c.disagreements, 0, "{name}: stage2 disagreements");
        assert_eq!(c.overflows, 0, "{name}: stage2 overflows");
        disagreements_all += c.disagreements;
        queries_all += n;
    }
    eprintln!("K1 stage2 all: disagreements={disagreements_all}/{queries_all}");
    assert_eq!(queries_all, 4_000_000);
    assert_eq!(disagreements_all, 0);
}
