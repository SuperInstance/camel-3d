//! K5: filter-certified signs on the frozen difference-rounding family.
//! Family, seed, and N are frozen in PRE-REGISTRATION.md.

use camel_3d::{orient3d_exact, orient3d_traced, Path, Pt3};

const H: i64 = 1 << 53;
const SWEEP_N: usize = 20_000;
const SWEEP_SEED: u64 = 0xD1FF_0000_0000_0001;
const FAMILY_N: u64 = 8 + SWEEP_N as u64;

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
}

fn hand_quads() -> [[Pt3; 4]; 8] {
    [
        [
            Pt3::new(H, 1, 0),
            Pt3::new(H, 0, 1),
            Pt3::new(H, 0, 0),
            Pt3::new(-H + 1, 0, 0),
        ],
        [
            Pt3::new(H, 0, 1),
            Pt3::new(H, 1, 0),
            Pt3::new(H, 0, 0),
            Pt3::new(-H + 1, 0, 0),
        ],
        [
            Pt3::new(H, 0, 0),
            Pt3::new(0, H, 0),
            Pt3::new(0, 0, 1),
            Pt3::new(0, 0, 0),
        ],
        [
            Pt3::new(H - 1, 2, 0),
            Pt3::new(H - 1, 0, 3),
            Pt3::new(H - 1, 1, 1),
            Pt3::new(-(H - 1), 0, 0),
        ],
        [
            Pt3::new(0, 0, 0),
            Pt3::new(1, 0, 0),
            Pt3::new(0, 1, 0),
            Pt3::new(0, 0, 1),
        ],
        [
            Pt3::new(0, 0, 0),
            Pt3::new(1, 0, 0),
            Pt3::new(0, 1, 0),
            Pt3::new(1, 1, 0),
        ],
        [
            Pt3::new(H, 1, 1),
            Pt3::new(H, 2, 0),
            Pt3::new(H, 0, 2),
            Pt3::new(-H + 1, 1, 0),
        ],
        [
            Pt3::new(H - 3, 4, -2),
            Pt3::new(H - 5, -1, 3),
            Pt3::new(H - 7, 2, 2),
            Pt3::new(-(H - 9), -3, 1),
        ],
    ]
}

fn sweep_point(r: &mut Rng) -> Pt3 {
    let edge = if r.next() & 1 == 0 { H } else { -H };
    let delta = (r.next() % 2048) as i64;
    let x = if edge > 0 { edge - delta } else { edge + delta };
    let y = (r.next() % 33) as i64 - 16;
    let z = (r.next() % 33) as i64 - 16;
    Pt3::new(x, y, z)
}

fn check_quad(
    q: [Pt3; 4],
    certified: &mut u64,
    certified_wrong: &mut u64,
    fallthrough: &mut u64,
    exact_overflow: &mut u64,
) {
    let traced = orient3d_traced(q[0], q[1], q[2], q[3]);
    let exact = orient3d_exact(q[0], q[1], q[2], q[3]);
    if exact.is_err() {
        *exact_overflow += 1;
    }
    match traced.path {
        Path::Exact => *fallthrough += 1,
        Path::Filter => {
            *certified += 1;
            if exact.is_ok() && traced.sign != exact {
                *certified_wrong += 1;
            }
            if exact.is_err() {
                // A certified sign with no exact ground truth is not counted
                // as certified_wrong; it is counted in exact_overflow.
            }
        }
    }
}

#[test]
fn k5_filter_certified_signs_match_exact() {
    let mut certified = 0u64;
    let mut certified_wrong = 0u64;
    let mut fallthrough = 0u64;
    let mut exact_overflow = 0u64;

    for q in hand_quads() {
        check_quad(
            q,
            &mut certified,
            &mut certified_wrong,
            &mut fallthrough,
            &mut exact_overflow,
        );
    }

    let mut r = Rng(SWEEP_SEED);
    for _ in 0..SWEEP_N {
        let q = [
            sweep_point(&mut r),
            sweep_point(&mut r),
            sweep_point(&mut r),
            sweep_point(&mut r),
        ];
        check_quad(
            q,
            &mut certified,
            &mut certified_wrong,
            &mut fallthrough,
            &mut exact_overflow,
        );
    }

    eprintln!(
        "K5 family: certified={certified}/{FAMILY_N} certified_wrong={certified_wrong}/{certified} fallthrough={fallthrough}/{FAMILY_N} exact_overflow={exact_overflow}/{FAMILY_N}"
    );
    assert_eq!(
        certified + fallthrough,
        FAMILY_N,
        "certified + fallthrough must partition the family"
    );
    assert_eq!(certified_wrong, 0, "K5 certified_wrong");
}
