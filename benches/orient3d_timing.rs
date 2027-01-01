//! Stage-2 timing benchmark for camel-3d: the staged filter+exact chain and
//! the pure-exact path, measured in release mode over 1e6 fixed-seed
//! predicates per distribution. The CGAL baseline is measured by a separate
//! Python harness (baseline_cgal.py) because CGAL is only reachable through
//! its Python bindings on this machine.
//!
//! Methodology: pre-generate the predicate stream once per distribution, one
//! warmup pass, then RUNS measured passes; report the median ns/op. Inputs
//! pass through std::hint::black_box each call and the accumulated checksum is
//! black-boxed at the end so nothing is optimised away. The deterministic
//! counts are emitted too and pinned by tests/timing_golden.rs.

use std::hint::black_box;
use std::time::Instant;

use camel_3d::{orient3d, orient3d_exact, Pt3};

#[path = "../bench_common.rs"]
mod bench_common;

use bench_common::{stage2_counts, Counts, DISTRIBUTIONS, TIMING_N};

/// Number of measured passes per method; the median is reported.
const RUNS: usize = 7;

fn staged_op(a: Pt3, b: Pt3, c: Pt3, d: Pt3) -> i64 {
    orient3d(a, b, c, d).map(|s| s as i64).unwrap_or(0)
}

fn exact_op(a: Pt3, b: Pt3, c: Pt3, d: Pt3) -> i64 {
    orient3d_exact(a, b, c, d).map(|s| s as i64).unwrap_or(0)
}

/// Returns the median ns/op of `op` over the whole quad set, after one warmup
/// pass and RUNS measured passes.
fn measure(op: fn(Pt3, Pt3, Pt3, Pt3) -> i64, quads: &[[Pt3; 4]]) -> f64 {
    // Warmup: touch the whole stream once so caches/branch predictors settle.
    let mut warm = 0i64;
    for q in quads.iter() {
        let q = black_box(*q);
        warm = warm.wrapping_add(op(q[0], q[1], q[2], q[3]));
    }
    black_box(warm);

    let mut samples = Vec::with_capacity(RUNS);
    for _ in 0..RUNS {
        let start = Instant::now();
        let mut checksum = 0i64;
        for q in quads.iter() {
            let q = black_box(*q);
            checksum = checksum.wrapping_add(op(q[0], q[1], q[2], q[3]));
        }
        let elapsed_ns = start.elapsed().as_nanos() as f64;
        black_box(checksum);
        samples.push(elapsed_ns / quads.len() as f64);
    }
    samples.sort_by(|a, b| a.partial_cmp(b).expect("finite timings"));
    samples[samples.len() / 2]
}

fn main() {
    println!(
        "camel-3d stage-2 timing benchmark (release, N={} per distribution, {} runs, median)",
        TIMING_N, RUNS
    );
    println!();
    println!(
        "{:<16} {:>14} {:>14} {:>14} {:>12}",
        "distribution", "staged ns/op", "exact ns/op", "filter hit %", "overflows"
    );
    let mut count_lines = Vec::new();
    for (name, seed, gen) in DISTRIBUTIONS {
        let quads = bench_common::gen_quads(seed, gen, TIMING_N);
        let staged = measure(staged_op, &quads);
        let exact = measure(exact_op, &quads);
        let counts: Counts = stage2_counts(&quads);
        let filter_pct = 100.0 * counts.filter_decided as f64 / quads.len() as f64;
        println!(
            "{:<16} {:>14.2} {:>14.2} {:>14.2} {:>12}",
            name, staged, exact, filter_pct, counts.overflows
        );
        count_lines.push(format!(
            "COUNTS {name} filter_decided={} exact_fallthrough={} overflows={} sign_minus={} sign_zero={} sign_plus={} disagreements={}",
            counts.filter_decided,
            counts.exact_fallthrough,
            counts.overflows,
            counts.sign_minus,
            counts.sign_zero,
            counts.sign_plus,
            counts.disagreements
        ));
    }
    println!();
    for line in count_lines {
        println!("{line}");
    }
}
