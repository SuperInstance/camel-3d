//! Same-language adaptive `orient3d` baseline.
//!
//! This module is not part of the library crate. Tests and the baseline
//! bench include it by path. It does not call `camel_3d` predicates.
//!
//! Filter: interval arithmetic on f64, enclosed by one ulp outward.
//! Exact stage: Shewchuk-style floating-point expansion. The expansion
//! is exact only when every coordinate and every translated difference
//! is exactly representable in f64. Otherwise the query is out of scope.
//! Full i64 exactness is not claimed. This baseline is not CGAL.

/// Baseline could not decide inside its bounded scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BaselineOut {
    /// A coordinate or translated difference is not an exact f64, or an
    /// expansion exceeded the fixed buffer.
    OutOfScope,
}

/// Which baseline stage decided.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BaselinePath {
    /// Interval filter certified the sign.
    Filter,
    /// Expansion exact stage decided.
    Exact,
}

/// Point as raw integer coordinates. Independent of `camel_3d::Pt3`.
pub type Coord = [i64; 3];

const F64_INT_EXACT: i64 = 1_i64 << 53;
const EXP_CAP: usize = 64;
const LIMBS: usize = 40;

fn coord_exact(v: i64) -> bool {
    (-F64_INT_EXACT..=F64_INT_EXACT).contains(&v)
}

fn diff_exact_f64(a: i64, b: i64) -> Option<f64> {
    let d = (a as i128) - (b as i128);
    let f = d as f64;
    if (f as i128) == d {
        Some(f)
    } else {
        None
    }
}

fn next_down(x: f64) -> f64 {
    if !x.is_finite() {
        return x;
    }
    if x == 0.0 {
        return -f64::from_bits(1);
    }
    let bits = x.to_bits();
    if x > 0.0 {
        f64::from_bits(bits - 1)
    } else {
        f64::from_bits(bits + 1)
    }
}

fn next_up(x: f64) -> f64 {
    if !x.is_finite() {
        return x;
    }
    if x == 0.0 {
        return f64::from_bits(1);
    }
    let bits = x.to_bits();
    if x > 0.0 {
        f64::from_bits(bits + 1)
    } else {
        f64::from_bits(bits - 1)
    }
}

#[derive(Clone, Copy)]
struct Iv {
    lo: f64,
    hi: f64,
}

impl Iv {
    fn point(x: f64) -> Self {
        Self { lo: x, hi: x }
    }

    fn finite(self) -> bool {
        self.lo.is_finite() && self.hi.is_finite()
    }
}

fn iv_add(a: Iv, b: Iv) -> Iv {
    Iv {
        lo: next_down(a.lo + b.lo),
        hi: next_up(a.hi + b.hi),
    }
}

fn iv_sub(a: Iv, b: Iv) -> Iv {
    Iv {
        lo: next_down(a.lo - b.hi),
        hi: next_up(a.hi - b.lo),
    }
}

fn iv_mul(a: Iv, b: Iv) -> Iv {
    let p0 = a.lo * b.lo;
    let p1 = a.lo * b.hi;
    let p2 = a.hi * b.lo;
    let p3 = a.hi * b.hi;
    let mut lo = p0;
    let mut hi = p0;
    for p in [p1, p2, p3] {
        if p < lo {
            lo = p;
        }
        if p > hi {
            hi = p;
        }
    }
    Iv {
        lo: next_down(lo),
        hi: next_up(hi),
    }
}

fn iv_neg(a: Iv) -> Iv {
    Iv {
        lo: -a.hi,
        hi: -a.lo,
    }
}

/// Interval filter. Returns the sign only when the enclosed determinant
/// interval is strictly positive or strictly negative.
pub fn baseline_filter(a: Coord, b: Coord, c: Coord, d: Coord) -> Option<i8> {
    if !(coord_exact(a[0])
        && coord_exact(a[1])
        && coord_exact(a[2])
        && coord_exact(b[0])
        && coord_exact(b[1])
        && coord_exact(b[2])
        && coord_exact(c[0])
        && coord_exact(c[1])
        && coord_exact(c[2])
        && coord_exact(d[0])
        && coord_exact(d[1])
        && coord_exact(d[2]))
    {
        return None;
    }

    let ax = iv_sub(Iv::point(a[0] as f64), Iv::point(d[0] as f64));
    let ay = iv_sub(Iv::point(a[1] as f64), Iv::point(d[1] as f64));
    let az = iv_sub(Iv::point(a[2] as f64), Iv::point(d[2] as f64));
    let bx = iv_sub(Iv::point(b[0] as f64), Iv::point(d[0] as f64));
    let by = iv_sub(Iv::point(b[1] as f64), Iv::point(d[1] as f64));
    let bz = iv_sub(Iv::point(b[2] as f64), Iv::point(d[2] as f64));
    let cx = iv_sub(Iv::point(c[0] as f64), Iv::point(d[0] as f64));
    let cy = iv_sub(Iv::point(c[1] as f64), Iv::point(d[1] as f64));
    let cz = iv_sub(Iv::point(c[2] as f64), Iv::point(d[2] as f64));

    let m1 = iv_sub(iv_mul(by, cz), iv_mul(bz, cy));
    let m2 = iv_sub(iv_mul(bx, cz), iv_mul(bz, cx));
    let m3 = iv_sub(iv_mul(bx, cy), iv_mul(by, cx));
    let det = iv_add(
        iv_add(iv_mul(ax, m1), iv_neg(iv_mul(ay, m2))),
        iv_mul(az, m3),
    );
    if !det.finite() {
        return None;
    }
    if det.lo > 0.0 {
        Some(1)
    } else if det.hi < 0.0 {
        Some(-1)
    } else {
        None
    }
}

fn two_sum(a: f64, b: f64) -> (f64, f64) {
    let x = a + b;
    let bvirt = x - a;
    let avirt = x - bvirt;
    let bround = b - bvirt;
    let around = a - avirt;
    (x, around + bround)
}

fn split(a: f64) -> (f64, f64) {
    const SPLITTER: f64 = 134_217_729.0;
    let c = SPLITTER * a;
    let abig = c - a;
    let hi = c - abig;
    let lo = a - hi;
    (hi, lo)
}

fn two_product(a: f64, b: f64) -> (f64, f64) {
    let x = a * b;
    let (ahi, alo) = split(a);
    let (bhi, blo) = split(b);
    let err1 = x - (ahi * bhi);
    let err2 = err1 - (alo * bhi);
    let err3 = err2 - (ahi * blo);
    let lo = (alo * blo) - err3;
    (x, lo)
}

#[derive(Clone, Copy)]
struct Exp {
    v: [f64; EXP_CAP],
    n: usize,
}

impl Exp {
    fn empty() -> Self {
        Self {
            v: [0.0; EXP_CAP],
            n: 0,
        }
    }

    fn from_pair(hi: f64, lo: f64) -> Result<Self, BaselineOut> {
        let mut e = Self::empty();
        e.push_pair(hi, lo)?;
        Ok(e)
    }

    fn push_pair(&mut self, hi: f64, lo: f64) -> Result<(), BaselineOut> {
        if lo != 0.0 {
            self.push(lo)?;
        }
        if hi != 0.0 || self.n == 0 {
            self.push(hi)?;
        }
        Ok(())
    }

    fn push(&mut self, x: f64) -> Result<(), BaselineOut> {
        if !x.is_finite() {
            return Err(BaselineOut::OutOfScope);
        }
        if self.n >= EXP_CAP {
            return Err(BaselineOut::OutOfScope);
        }
        self.v[self.n] = x;
        self.n += 1;
        Ok(())
    }

    fn slice(&self) -> &[f64] {
        &self.v[..self.n]
    }
}

fn grow_expansion(e: &Exp, b: f64) -> Result<Exp, BaselineOut> {
    let mut h = Exp::empty();
    let mut q = b;
    for &ei in e.slice() {
        let (s, err) = two_sum(q, ei);
        if err != 0.0 {
            h.push(err)?;
        }
        q = s;
    }
    if q != 0.0 || h.n == 0 {
        h.push(q)?;
    }
    Ok(h)
}

fn expansion_sum(e: &Exp, f: &Exp) -> Result<Exp, BaselineOut> {
    let mut h = *e;
    if h.n == 0 {
        return Ok(*f);
    }
    for &fi in f.slice() {
        h = grow_expansion(&h, fi)?;
    }
    Ok(h)
}

fn expansion_negate(e: &Exp) -> Exp {
    let mut h = *e;
    for x in &mut h.v[..h.n] {
        *x = -*x;
    }
    h
}

fn scale_expansion(e: &Exp, b: f64) -> Result<Exp, BaselineOut> {
    let mut h = Exp::empty();
    for &ei in e.slice() {
        let (hi, lo) = two_product(ei, b);
        let term = Exp::from_pair(hi, lo)?;
        h = expansion_sum(&h, &term)?;
    }
    Ok(h)
}

fn minor_expansion(a: f64, b: f64, c: f64, d: f64) -> Result<Exp, BaselineOut> {
    // a*b - c*d
    let (p_hi, p_lo) = two_product(a, b);
    let (q_hi, q_lo) = two_product(c, d);
    let p = Exp::from_pair(p_hi, p_lo)?;
    let q = Exp::from_pair(q_hi, q_lo)?;
    expansion_sum(&p, &expansion_negate(&q))
}

/// Exact expansion sign. In scope only when every coordinate and every
/// translated difference is an exact f64.
pub fn baseline_exact(a: Coord, b: Coord, c: Coord, d: Coord) -> Result<i8, BaselineOut> {
    if !(coord_exact(a[0])
        && coord_exact(a[1])
        && coord_exact(a[2])
        && coord_exact(b[0])
        && coord_exact(b[1])
        && coord_exact(b[2])
        && coord_exact(c[0])
        && coord_exact(c[1])
        && coord_exact(c[2])
        && coord_exact(d[0])
        && coord_exact(d[1])
        && coord_exact(d[2]))
    {
        return Err(BaselineOut::OutOfScope);
    }
    let ax = diff_exact_f64(a[0], d[0]).ok_or(BaselineOut::OutOfScope)?;
    let ay = diff_exact_f64(a[1], d[1]).ok_or(BaselineOut::OutOfScope)?;
    let az = diff_exact_f64(a[2], d[2]).ok_or(BaselineOut::OutOfScope)?;
    let bx = diff_exact_f64(b[0], d[0]).ok_or(BaselineOut::OutOfScope)?;
    let by = diff_exact_f64(b[1], d[1]).ok_or(BaselineOut::OutOfScope)?;
    let bz = diff_exact_f64(b[2], d[2]).ok_or(BaselineOut::OutOfScope)?;
    let cx = diff_exact_f64(c[0], d[0]).ok_or(BaselineOut::OutOfScope)?;
    let cy = diff_exact_f64(c[1], d[1]).ok_or(BaselineOut::OutOfScope)?;
    let cz = diff_exact_f64(c[2], d[2]).ok_or(BaselineOut::OutOfScope)?;

    let m1 = minor_expansion(by, cz, bz, cy)?;
    let m2 = minor_expansion(bx, cz, bz, cx)?;
    let m3 = minor_expansion(bx, cy, by, cx)?;
    let t1 = scale_expansion(&m1, ax)?;
    let t2 = scale_expansion(&m2, ay)?;
    let t3 = scale_expansion(&m3, az)?;
    let det = expansion_sum(&expansion_sum(&t1, &expansion_negate(&t2))?, &t3)?;
    expansion_sign(&det)
}

fn expansion_sign(e: &Exp) -> Result<i8, BaselineOut> {
    let mut acc = [0u64; LIMBS];
    for &x in e.slice() {
        add_f64(&mut acc, x)?;
    }
    Ok(bigint_sign(&acc))
}

fn add_f64(acc: &mut [u64; LIMBS], x: f64) -> Result<(), BaselineOut> {
    if x == 0.0 {
        return Ok(());
    }
    if !x.is_finite() {
        return Err(BaselineOut::OutOfScope);
    }
    let bits = x.to_bits();
    let negative = (bits >> 63) != 0;
    let exp_biased = ((bits >> 52) & 0x7ff) as i32;
    let frac = bits & ((1u64 << 52) - 1);
    let (mant, exp2) = if exp_biased == 0 {
        (frac, -1074)
    } else {
        (frac | (1u64 << 52), exp_biased - 1023 - 52)
    };
    // Align to 2^-1074.
    let shift = exp2 + 1074;
    if shift < 0 {
        return Err(BaselineOut::OutOfScope);
    }
    add_shifted(acc, mant, shift as u32, negative)
}

fn add_shifted(
    acc: &mut [u64; LIMBS],
    mant: u64,
    shift: u32,
    negative: bool,
) -> Result<(), BaselineOut> {
    let limb = (shift / 64) as usize;
    let bit = shift % 64;
    if limb >= LIMBS {
        return Err(BaselineOut::OutOfScope);
    }
    let mut add = [0u64; LIMBS];
    add[limb] = mant << bit;
    if bit != 0 {
        let hi = mant >> (64 - bit);
        if hi != 0 {
            if limb + 1 >= LIMBS {
                return Err(BaselineOut::OutOfScope);
            }
            add[limb + 1] = hi;
        }
    }
    if negative {
        // two's complement negate `add`, then add
        let mut carry = 1u64;
        for limb_val in &mut add {
            let (v, c1) = (!*limb_val).overflowing_add(carry);
            *limb_val = v;
            carry = u64::from(c1);
        }
    }
    let mut carry = 0u64;
    for i in 0..LIMBS {
        let (s1, c1) = acc[i].overflowing_add(add[i]);
        let (s2, c2) = s1.overflowing_add(carry);
        acc[i] = s2;
        carry = u64::from(c1) + u64::from(c2);
    }
    Ok(())
}

fn bigint_sign(acc: &[u64; LIMBS]) -> i8 {
    let negative = (acc[LIMBS - 1] >> 63) != 0;
    if negative {
        return -1;
    }
    if acc.iter().all(|&x| x == 0) {
        0
    } else {
        1
    }
}

/// Adaptive baseline: interval filter, then expansion exact.
pub fn baseline_orient3d(a: Coord, b: Coord, c: Coord, d: Coord) -> Result<i8, BaselineOut> {
    baseline_traced(a, b, c, d).0
}

/// Adaptive baseline with the deciding stage.
pub fn baseline_traced(
    a: Coord,
    b: Coord,
    c: Coord,
    d: Coord,
) -> (Result<i8, BaselineOut>, BaselinePath) {
    if let Some(sign) = baseline_filter(a, b, c, d) {
        (Ok(sign), BaselinePath::Filter)
    } else {
        (baseline_exact(a, b, c, d), BaselinePath::Exact)
    }
}
