//! The fast stage: floating-point arithmetic with a certified error bound.
//!
//! This module is the only place floating point appears in the crate, and it
//! never produces a certified answer on its own without the bound below. The
//! bound is sound for the operation sequence used here (see RESULTS.md):
//!
//! * every integer coordinate with `|v| <= 2^53` converts to f64 exactly, and
//!   the differences against `d` are exact too (the exact differences are
//!   integers of the same magnitude, hence representable);
//! * each of the six monomials of the expansion picks up at most a small
//!   constant number of relative roundings of size EPS = 2^-53;
//! * the total absolute error is bounded by `BOUND_FACTOR * EPS * P`, where P
//!   is the sum of the absolute values of the six monomials.
//!
//! When `|det|` exceeds that bound, the computed sign equals the exact sign;
//! otherwise the query falls through to the exact stage.

use crate::Pt3;

/// f64 represents every integer with `|v| <= 2^53` exactly. Coordinates
/// outside this range skip the filter entirely.
const F64_INT_EXACT_LIMIT: i64 = 1_i64 << 53;

/// Relative rounding error of f64 multiplication (2^-53).
const EPS: f64 = f64::EPSILON / 2.0;

/// Safety factor on the error bound. The operation sequence rounds at most
/// about 6 times per monomial; 32 leaves a wide margin. A larger factor only
/// widens the filter band (more exact fall-throughs), never harms correctness.
const BOUND_FACTOR: f64 = 32.0;

fn convertible(v: i64) -> bool {
    (-F64_INT_EXACT_LIMIT..=F64_INT_EXACT_LIMIT).contains(&v)
}

/// Runs the fast filter. Returns the sign when the error bound certifies it,
/// or `None` when the query must fall through to the exact stage.
pub(crate) fn orient3d_filter(a: Pt3, b: Pt3, c: Pt3, d: Pt3) -> Option<i8> {
    if !convertible(a.x)
        || !convertible(a.y)
        || !convertible(a.z)
        || !convertible(b.x)
        || !convertible(b.y)
        || !convertible(b.z)
        || !convertible(c.x)
        || !convertible(c.y)
        || !convertible(c.z)
        || !convertible(d.x)
        || !convertible(d.y)
        || !convertible(d.z)
    {
        return None;
    }

    // Exact in f64: integer differences within the 2^53 limit.
    let ax = (a.x as f64) - (d.x as f64);
    let ay = (a.y as f64) - (d.y as f64);
    let az = (a.z as f64) - (d.z as f64);
    let bx = (b.x as f64) - (d.x as f64);
    let by = (b.y as f64) - (d.y as f64);
    let bz = (b.z as f64) - (d.z as f64);
    let cx = (c.x as f64) - (d.x as f64);
    let cy = (c.y as f64) - (d.y as f64);
    let cz = (c.z as f64) - (d.z as f64);

    let t1 = by * cz;
    let t2 = bz * cy;
    let t3 = bx * cz;
    let t4 = bz * cx;
    let t5 = bx * cy;
    let t6 = by * cx;

    let m1 = t1 - t2;
    let m2 = t3 - t4;
    let m3 = t5 - t6;

    let det = (ax * m1 - ay * m2) + az * m3;

    let p = (ax * t1).abs()
        + (ax * t2).abs()
        + (ay * t3).abs()
        + (ay * t4).abs()
        + (az * t5).abs()
        + (az * t6).abs();
    let bound = BOUND_FACTOR * EPS * p;

    if det.abs() > bound {
        if det > 0.0 {
            Some(1)
        } else if det < 0.0 {
            Some(-1)
        } else {
            // det == 0 can never satisfy det.abs() > bound for bound >= 0.
            Some(0)
        }
    } else {
        None
    }
}
