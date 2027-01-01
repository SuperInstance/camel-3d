//! Same-language baseline timing. Not a CGAL measurement.
//!
//! Same N, seeds, warmup, and median-of-7 discipline as
//! `benches/orient3d_timing.rs`. Reported separately. Never labeled CGAL.

use std::hint::black_box;
use std::time::Instant;

use camel_3d::{orient3d, Pt3};

#[path = "../baseline_adaptive.rs"]
mod baseline_adaptive;
#[path = "../bench_common.rs"]
#[allow(dead_code)]
mod bench_common;

use baseline_adaptive::{baseline_orient3d, baseline_traced, BaselinePath};
use bench_common::{DISTRIBUTIONS, TIMING_N};

const RUNS: usize = 7;

fn coord(p: Pt3) -> [i64; 3] {
    [p.x, p.y, p.z]
}

fn crate_op(a: Pt3, b: Pt3, c: Pt3, d: Pt3) -> i64 {
    orient3d(a, b, c, d).map(|s| s as i64).unwrap_or(0)
}

fn baseline_op(a: Pt3, b: Pt3, c: Pt3, d: Pt3) -> i64 {
    baseline_orient3d(coord(a), coord(b), coord(c), coord(d))
        .map(|s| s as i64)
        .unwrap_or(0)
}

fn measure(op: fn(Pt3, Pt3, Pt3, Pt3) -> i64, quads: &[[Pt3; 4]]) -> f64 {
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
        "camel-3d same-language baseline timing (release, N={} per distribution, {} runs, median)",
        TIMING_N, RUNS
    );
    println!("label: same-language adaptive baseline; not CGAL; not a CGAL proxy");
    println!();
    println!(
        "{:<16} {:>14} {:>16} {:>16} {:>14}",
        "distribution", "crate ns/op", "baseline ns/op", "baseline filter", "out_of_scope"
    );
    for (name, seed, gen) in DISTRIBUTIONS {
        let quads = bench_common::gen_quads(seed, gen, TIMING_N);
        let crate_ns = measure(crate_op, &quads);
        let base_ns = measure(baseline_op, &quads);
        let mut filter = 0u64;
        let mut oos = 0u64;
        for q in &quads {
            let (sign, path) = baseline_traced(coord(q[0]), coord(q[1]), coord(q[2]), coord(q[3]));
            if path == BaselinePath::Filter {
                filter += 1;
            }
            if sign.is_err() {
                oos += 1;
            }
        }
        println!(
            "{:<16} {:>14.2} {:>16.2} {:>16} {:>14}",
            name, crate_ns, base_ns, filter, oos
        );
        println!(
            "COUNTS {name} baseline_filter={filter}/{} out_of_scope={oos}/{}",
            quads.len(),
            quads.len()
        );
    }
}
