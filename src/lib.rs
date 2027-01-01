#![forbid(unsafe_code)]
#![deny(missing_docs)]
#![doc = include_str!("../README.md")]

mod exact;
mod filter;

pub use exact::{orient3d_exact, Overflow};

/// A point with integer coordinates.
///
/// Coordinates are plain integers; any fixed-point scaling of real-world
/// coordinates is the caller's choice and is invisible to this crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Pt3 {
    /// X coordinate.
    pub x: i64,
    /// Y coordinate.
    pub y: i64,
    /// Z coordinate.
    pub z: i64,
}

impl Pt3 {
    /// Builds a point from three integer coordinates.
    pub fn new(x: i64, y: i64, z: i64) -> Self {
        Self { x, y, z }
    }
}

/// Which stage decided the query.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Path {
    /// The floating-point filter decided with its error bound.
    Filter,
    /// The exact i128 expansion decided.
    Exact,
}

/// The outcome of a staged query, including which stage decided it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Traced {
    /// The sign of the determinant: -1, 0, or 1, or [`Overflow`].
    pub sign: Result<i8, Overflow>,
    /// The stage that decided.
    pub path: Path,
}

/// Staged orientation of the tetrahedron `a b c d`.
///
/// Returns -1, 0, or 1 according to the sign of the signed volume determinant
/// (the 4x4 determinant of the rows `a 1`, `b 1`, `c 1`, `d 1`), or
/// [`Overflow`] when the exact determinant does not fit in an i128.
pub fn orient3d(a: Pt3, b: Pt3, c: Pt3, d: Pt3) -> Result<i8, Overflow> {
    orient3d_traced(a, b, c, d).sign
}

/// Staged orientation that also reports which stage decided.
///
/// Identical decision to [`orient3d`]; the trace exists for measurement and
/// diagnostics.
pub fn orient3d_traced(a: Pt3, b: Pt3, c: Pt3, d: Pt3) -> Traced {
    match filter::orient3d_filter(a, b, c, d) {
        Some(sign) => Traced {
            sign: Ok(sign),
            path: Path::Filter,
        },
        None => Traced {
            sign: exact::orient3d_exact(a, b, c, d),
            path: Path::Exact,
        },
    }
}
