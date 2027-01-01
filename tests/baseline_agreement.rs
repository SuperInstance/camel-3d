//! K3: same-language baseline versus crate `orient3d_exact` on the Stage 2
//! streams. The baseline is not CGAL.

#[path = "../baseline_adaptive.rs"]
mod baseline_adaptive;
#[path = "../bench_common.rs"]
#[allow(dead_code)]
mod bench_common;

use baseline_adaptive::{baseline_exact, baseline_orient3d, baseline_traced, BaselinePath};
use bench_common::{gen_quads, DISTRIBUTIONS, TIMING_N};
use camel_3d::{orient3d_exact, Pt3};

fn coord(p: Pt3) -> [i64; 3] {
    [p.x, p.y, p.z]
}

#[test]
fn baseline_known_signs() {
    let a = [0, 0, 0];
    let b = [1, 0, 0];
    let c = [0, 1, 0];
    let d = [0, 0, 1];
    assert_eq!(baseline_orient3d(a, b, c, d), Ok(-1));
    assert_eq!(baseline_orient3d(b, a, c, d), Ok(1));
    assert_eq!(baseline_exact(a, b, c, d), Ok(-1));
    let d0 = [1, 1, 0];
    assert_eq!(baseline_orient3d(a, b, c, d0), Ok(0));
    assert_eq!(baseline_traced(a, b, c, d).1, BaselinePath::Filter);
}

#[test]
fn k3_baseline_agreement_stage2() {
    let mut matched_all = 0u64;
    let mut total_all = 0u64;
    for (name, seed, gen) in DISTRIBUTIONS {
        let quads = gen_quads(seed, gen, TIMING_N);
        let mut matched = 0u64;
        let mut compared = 0u64;
        let mut mismatches = 0u64;
        let mut out_of_scope = 0u64;
        let mut crate_overflow = 0u64;
        let mut filter_decided = 0u64;
        let mut exact_fallthrough = 0u64;
        for q in &quads {
            let exact = orient3d_exact(q[0], q[1], q[2], q[3]);
            let (base, path) = baseline_traced(coord(q[0]), coord(q[1]), coord(q[2]), coord(q[3]));
            match path {
                BaselinePath::Filter => filter_decided += 1,
                BaselinePath::Exact => exact_fallthrough += 1,
            }
            match exact {
                Err(_) => crate_overflow += 1,
                Ok(sign) => {
                    compared += 1;
                    match base {
                        Err(_) => out_of_scope += 1,
                        Ok(b) if b == sign => matched += 1,
                        Ok(_) => mismatches += 1,
                    }
                }
            }
        }
        let n = TIMING_N as u64;
        eprintln!(
            "K3 {name}: matched={matched}/{compared} mismatches={mismatches}/{compared} out_of_scope={out_of_scope}/{n} crate_overflow={crate_overflow}/{n} baseline_filter={filter_decided}/{n} baseline_exact_fallthrough={exact_fallthrough}/{n}"
        );
        assert_eq!(crate_overflow, 0, "{name}: crate overflow");
        assert_eq!(out_of_scope, 0, "{name}: baseline out of scope");
        assert_eq!(mismatches, 0, "{name}: baseline sign mismatch");
        assert_eq!(matched, n, "{name}: matched/total");
        assert_eq!(compared, n, "{name}: compared/total");
        matched_all += matched;
        total_all += compared;
    }
    eprintln!("K3 all: matched={matched_all}/{total_all}");
    assert_eq!(matched_all, 4_000_000);
    assert_eq!(total_all, 4_000_000);
}
