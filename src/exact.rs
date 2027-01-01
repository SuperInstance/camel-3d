//! The exact stage: i128 expansion of the 4x4 orientation determinant.
//!
//! No floating point appears in this module. Every operation is checked; any
//! step that cannot fit in an i128 fails closed with [`Overflow`].

use crate::Pt3;
use std::fmt;

/// The exact i128 determinant does not fit in an i128.
///
/// This crate deliberately has no arbitrary-precision fallback; receiving this
/// error means a bigint implementation would be needed for the query.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Overflow;

impl fmt::Display for Overflow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("orient3d: exact determinant does not fit in i128")
    }
}

impl std::error::Error for Overflow {}

fn cmul(a: i128, b: i128) -> Result<i128, Overflow> {
    a.checked_mul(b).ok_or(Overflow)
}

fn cadd(a: i128, b: i128) -> Result<i128, Overflow> {
    a.checked_add(b).ok_or(Overflow)
}

fn csub(a: i128, b: i128) -> Result<i128, Overflow> {
    a.checked_sub(b).ok_or(Overflow)
}

/// Exact orientation of the tetrahedron `a b c d`, never using floating point.
///
/// Returns -1, 0, or 1, or [`Overflow`] when any intermediate or final step of
/// the i128 expansion does not fit.
pub fn orient3d_exact(a: Pt3, b: Pt3, c: Pt3, d: Pt3) -> Result<i8, Overflow> {
    // Translate every point by d. Row operations do not change the
    // determinant, and the expanded 3x3 determinant of (a-d, b-d, c-d) equals
    // the 4x4 determinant of (a 1, b 1, c 1, d 1). Subtractions of two i64s
    // cast to i128 never overflow.
    let ax = (a.x as i128) - (d.x as i128);
    let ay = (a.y as i128) - (d.y as i128);
    let az = (a.z as i128) - (d.z as i128);
    let bx = (b.x as i128) - (d.x as i128);
    let by = (b.y as i128) - (d.y as i128);
    let bz = (b.z as i128) - (d.z as i128);
    let cx = (c.x as i128) - (d.x as i128);
    let cy = (c.y as i128) - (d.y as i128);
    let cz = (c.z as i128) - (d.z as i128);

    let m1 = csub(cmul(by, cz)?, cmul(bz, cy)?)?;
    let m2 = csub(cmul(bx, cz)?, cmul(bz, cx)?)?;
    let m3 = csub(cmul(bx, cy)?, cmul(by, cx)?)?;

    let det = csub(cadd(cmul(ax, m1)?, cmul(az, m3)?)?, cmul(ay, m2)?)?;

    Ok(det.signum() as i8)
}
