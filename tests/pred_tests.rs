use camel_3d::{orient3d, orient3d_exact, orient3d_traced, Overflow, Path, Pt3};

/// Census size per distribution. Deliberately small: the large-scale timing
/// benchmark is a separate stage and is not built here.
const N: i64 = 100_000;

/// SplitMix64: fixed seeds, no dependencies, fully deterministic.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }

    fn int(&mut self, lo: i64, hi: i64) -> i64 {
        let span = (hi - lo) as u64 + 1;
        lo + (self.next() % span) as i64
    }
}

/// Uniform cube [-1,1]^3 quantized at 1e-6: coordinates in [-1e6, 1e6].
fn quad_uniform_cube(r: &mut Rng) -> [Pt3; 4] {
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
fn quad_clustered(r: &mut Rng) -> [Pt3; 4] {
    let base = |r: &mut Rng| Pt3::new(r.int(-1_000, 1_000), r.int(-1_000, 1_000), 0);
    let d = Pt3::new(r.int(-1_000, 1_000), r.int(-1_000, 1_000), r.int(-1, 1));
    [base(r), base(r), base(r), d]
}

/// Integer grid [-1000, 1000]^3.
fn quad_integer_grid(r: &mut Rng) -> [Pt3; 4] {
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
fn quad_cad(r: &mut Rng) -> [Pt3; 4] {
    let pt = |r: &mut Rng| {
        Pt3::new(
            r.int(-1_000_000_000, 1_000_000_000),
            r.int(-1_000_000_000, 1_000_000_000),
            r.int(-1_000_000_000, 1_000_000_000),
        )
    };
    [pt(r), pt(r), pt(r), pt(r)]
}

type QuadGen = fn(&mut Rng) -> [Pt3; 4];

struct Census {
    disagreements: i64,
    overflows: i64,
    filter_hits: i64,
}

fn census(seed: u64, gen: QuadGen) -> Census {
    let mut r = Rng(seed);
    let mut c = Census {
        disagreements: 0,
        overflows: 0,
        filter_hits: 0,
    };
    for _ in 0..N {
        let q = gen(&mut r);
        let staged = orient3d_traced(q[0], q[1], q[2], q[3]);
        let pure = orient3d_exact(q[0], q[1], q[2], q[3]);
        if staged.sign != pure {
            c.disagreements += 1;
        }
        if pure.is_err() {
            c.overflows += 1;
        }
        if staged.path == Path::Exact {
            c.filter_hits += 1;
        }
    }
    c
}

#[test]
fn census_report() {
    let cases: [(&str, u64, QuadGen); 4] = [
        ("uniform_cube", 0xC0FF_EE00_0000_0001, quad_uniform_cube),
        ("clustered", 0xC0FF_EE00_0000_0002, quad_clustered),
        ("integer_grid", 0xC0FF_EE00_0000_0003, quad_integer_grid),
        ("cad_realistic", 0xC0FF_EE00_0000_0004, quad_cad),
    ];
    for (name, seed, gen) in cases {
        let c = census(seed, gen);
        eprintln!(
            "CENSUS {name}: N={N} disagreements={} overflows={} filter_hits={}",
            c.disagreements, c.overflows, c.filter_hits
        );
        assert_eq!(c.disagreements, 0, "staged-vs-exact disagreement in {name}");
    }
}

#[test]
fn known_signs() {
    // Unit tetrahedron: det(a-d, b-d, c-d) = -1.
    let a = Pt3::new(0, 0, 0);
    let b = Pt3::new(1, 0, 0);
    let c = Pt3::new(0, 1, 0);
    let d = Pt3::new(0, 0, 1);
    assert_eq!(orient3d(a, b, c, d), Ok(-1));
    // Swapping two points flips the sign.
    assert_eq!(orient3d(b, a, c, d), Ok(1));
    // Coplanar.
    let d0 = Pt3::new(1, 1, 0);
    assert_eq!(orient3d(a, b, c, d0), Ok(0));
    // Duplicate points.
    assert_eq!(orient3d(a, b, a, d), Ok(0));
    assert_eq!(orient3d(a, a, c, d), Ok(0));
    // Axis-aligned: (0,0,0),(1,0,0),(0,1,0),(0,0,2) -> -2.
    let d2 = Pt3::new(0, 0, 2);
    assert_eq!(orient3d(a, b, c, d2), Ok(-1));
    // The filter decides the unit tetrahedron.
    assert_eq!(orient3d_traced(a, b, c, d).path, Path::Filter);
}

#[test]
fn near_coplanar_within_one_micro_unit() {
    // Real coordinates quantized at 1e-6: a, b, c on the plane z = 0 with a
    // ~1e6 triangle, d one unit (1e-6 real) off the plane and inside the
    // triangle's footprint: near-coplanar but not coplanar.
    let a = Pt3::new(0, 0, 0);
    let b = Pt3::new(1_000_000, 0, 0);
    let c = Pt3::new(0, 1_000_000, 0);
    let d = Pt3::new(300_000, 300_000, 1);
    let staged = orient3d(a, b, c, d);
    let exact = orient3d_exact(a, b, c, d);
    assert_eq!(staged, exact);
    assert_ne!(staged, Ok(0));
    // Exactly coplanar variant: same footprint, d on the plane.
    let d0 = Pt3::new(300_000, 300_000, 0);
    assert_eq!(orient3d(a, b, c, d0), Ok(0));
    // Staged agrees with exact on the coplanar variant too (filter band).
    assert_eq!(orient3d_traced(a, b, c, d0).path, Path::Exact);
}

#[test]
fn overflow_is_typed_and_filter_is_skipped() {
    // Coordinates beyond 2^53 skip the filter; the exact stage then overflows.
    let big = 1_i64 << 61;
    let a = Pt3::new(big, big, big);
    let b = Pt3::new(-big, -big, -big);
    let c = Pt3::new(big, -big, big);
    let d = Pt3::new(-big, big, -big);
    assert_eq!(orient3d_exact(a, b, c, d), Err(Overflow));
    let traced = orient3d_traced(a, b, c, d);
    assert_eq!(traced.sign, Err(Overflow));
    assert_eq!(traced.path, Path::Exact);
    // Coordinates above 2^53 but with a determinant that still fits i128
    // (v^2 = 2^108): the filter is skipped, the exact stage decides.
    let v = 1_i64 << 54;
    let a2 = Pt3::new(v, 0, 0);
    let b2 = Pt3::new(0, v, 0);
    let c2 = Pt3::new(0, 0, 1);
    let d2 = Pt3::new(0, 0, 0);
    let t2 = orient3d_traced(a2, b2, c2, d2);
    assert_eq!(t2.path, Path::Exact);
    assert_eq!(t2.sign, Ok(1));
    assert_eq!(orient3d_exact(a2, b2, c2, d2), Ok(1));
}

// Golden pins measured on 2026-12-30 with the fixed seeds below (N = 100_000
// per distribution). Re-running must reproduce these counts exactly.
#[test]
fn golden_census_pins() {
    struct Pin {
        name: &'static str,
        seed: u64,
        gen: QuadGen,
        disagreements: i64,
        overflows: i64,
        filter_hits: i64,
    }
    let pins: [Pin; 4] = [
        Pin {
            name: "uniform_cube",
            seed: 0xC0FF_EE00_0000_0001,
            gen: quad_uniform_cube,
            disagreements: 0,
            overflows: 0,
            filter_hits: 0,
        },
        Pin {
            name: "clustered",
            seed: 0xC0FF_EE00_0000_0002,
            gen: quad_clustered,
            disagreements: 0,
            overflows: 0,
            filter_hits: 33_341,
        },
        Pin {
            name: "integer_grid",
            seed: 0xC0FF_EE00_0000_0003,
            gen: quad_integer_grid,
            disagreements: 0,
            overflows: 0,
            filter_hits: 0,
        },
        Pin {
            name: "cad_realistic",
            seed: 0xC0FF_EE00_0000_0004,
            gen: quad_cad,
            disagreements: 0,
            overflows: 0,
            filter_hits: 0,
        },
    ];
    for p in pins {
        let c = census(p.seed, p.gen);
        assert_eq!(
            c.disagreements, p.disagreements,
            "{}: disagreements pin",
            p.name
        );
        assert_eq!(c.overflows, p.overflows, "{}: overflow-count pin", p.name);
        assert_eq!(c.filter_hits, p.filter_hits, "{}: filter-hit pin", p.name);
    }
}
