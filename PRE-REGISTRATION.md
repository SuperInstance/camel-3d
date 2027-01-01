# PRE-REGISTRATION — camel-3d 0.1.0 publish candidate

Frozen before the first `cargo test` of this candidate. Kill text below is
not retuned after measuring. No `target/` directory existed at freeze.
`src/` was still the Stage-2 tree.

Base: tracked spike `breakthroughs/rnd/camel-3d-spike` at worktree commit
`7d0a7fe80a7ed3be2a8380860e05878a506de99b` (main). The untracked
`.research-cache/rnd` duplicate is not the source.

Crate name `camel-3d` on crates.io: HTTP 404, crate does not exist
[verified-by-fetch, 2027-01-01T03:48Z].

Two-number law: every rate printed from this battery carries its
denominator.

## Scope of this candidate

Package the staged i64 `orient3d` as a publish candidate: LICENSE-MIT,
LICENSE-APACHE, README outsider doctest, RESULTS with denominators,
`exclude = ["target"]`, v3 lock for the local `--locked` gate.
`publish` stays `false`. This lane does not publish.

The literal C++ CGAL EPICK timing leg stays OPEN. On this host, CGAL
6.2.1 is callable only through Python bindings. `pkg-config CGAL` fails.
`/usr/include/CGAL`, `/usr/include/boost`, and `/usr/include/gmp.h` are
absent [measured, 2027-01-01T03:48Z]. A homemade C++ `orient3d` is not
CGAL. Linking the Python extension and calling it CGAL EPICK is
forbidden. Python CGAL timings, if re-measured, stay labeled binding
overhead.

This candidate ships a same-language adaptive-predicate baseline with
honest bounded scope. The baseline is not CGAL, not a CGAL proxy, and
not a stand-in that closes the >2× CGAL kill.

camel-exact 0.2.0 is live on crates.io (checksum
`1f8e3ff77b21d751b4833a1ae4822b7e8612292c73ae9120989322fff6a9dd93`,
rust-version 1.70) [verified-by-fetch]. This crate does not compose
camel-exact: the 3D predicate is not a 2D exact-kernel call. No unused
dependency is added. MSRV stays 1.70.

## Same-language baseline [design, frozen before implementation]

The baseline lives outside the library (`baseline_adaptive.rs`, included
by path from tests and a bench). It must not call `orient3d`,
`orient3d_exact`, `orient3d_traced`, or the private filter.

- Filter paradigm: interval arithmetic on f64, with enclosure by one
  ulp outward (`to_bits` step; `next_up` is newer than MSRV 1.70). This
  is not the crate bound `32 * EPS * P`.
- Exact stage: Shewchuk-style floating-point expansion (two-sum,
  two-product, expansion arithmetic). Not the crate's checked i128
  translated 3×3.
- Bounded scope: the expansion is exact only when every coordinate and
  every translated difference is exactly representable in f64. Otherwise
  the baseline returns a typed out-of-scope result and does not guess.
  Full i64 exactness is not claimed. There is still no bigint fallback
  in the crate or the baseline.
- Same four distributions, same four SplitMix64 seeds, same N as Stage 2
  (1_000_000 per distribution). Timing, if measured, uses the same
  release harness discipline (pre-generated stream, one warmup, median
  of 7, `black_box`) and is reported separately. Timing versus the
  baseline is a measurement, not a kill, and is never labeled CGAL.

## Original kill wording (verbatim, never re-tuned)

FUSE.md:112:

> 5. camel-3d: The crate dies if filter+exact 3D orientation is >2× slower than CGAL EPICK on 1e6 random predicates, or if i128 overflow exceeds 1% without a named bigint fallback.

The timing half names CGAL EPICK. It is not rewritten onto the
same-language baseline.

## Stage 1 and Stage 2 pins (from existing RESULTS, not re-tuned)

Fixed seeds: uniform_cube `0xC0FF_EE00_0000_0001`, clustered
`0xC0FF_EE00_0000_0002`, integer_grid `0xC0FF_EE00_0000_0003`,
cad_realistic `0xC0FF_EE00_0000_0004`.

Stage 1, N = 100_000 per distribution. Stage 1 `filter_hits` counts
`Path::Exact` fall-throughs:

| distribution | disagreements | overflows | filter_hits (Path::Exact) |
|---|---|---|---|
| uniform_cube | 0 | 0 | 0 |
| clustered | 0 | 0 | 33_341 |
| integer_grid | 0 | 0 | 0 |
| cad_realistic | 0 | 0 | 0 |

Stage 2, N = 1_000_000 per distribution:

| distribution | filter_decided | exact_fallthrough | overflows | sign -1 | sign 0 | sign +1 | disagreements |
|---|---|---|---|---|---|---|---|
| uniform_cube | 1_000_000 | 0 | 0 | 500_517 | 0 | 499_483 | 0 |
| clustered | 665_941 | 334_059 | 0 | 333_287 | 334_059 | 332_654 | 0 |
| integer_grid | 1_000_000 | 0 | 0 | 499_998 | 0 | 500_002 | 0 |
| cad_realistic | 1_000_000 | 0 | 0 | 499_829 | 0 | 500_171 | 0 |

Historical Stage 2 timings (2026-12-30, not a pin): staged about
16.9–24.7 ns/op, exact about 21.1 ns/op. Re-measured timings are
reported with the run; they are not retuned into a pass.

## Kills

A kill holds only when the observed comparison matches the expected
row. A mismatch is not repaired by relaxing semantics, changing a
golden, dropping a case, or rewriting the CGAL kill onto another
baseline.

| ID | Procedure | Expected |
| --- | --- | --- |
| K1 | Re-run Stage 1 census and Stage 2 golden counts. Existing assertions in `tests/pred_tests.rs` and `tests/timing_golden.rs` stay the Stage 1+2 pins. | Stage 1 disagreements `0/400_000`. Stage 2 disagreements `0/4_000_000`. Stage 1 pins and Stage 2 pins re-fire exactly. |
| K2 | Overflow half of the original kill, on the four RESULTS distributions. No named bigint fallback exists. | Stage 1 overflows `0/100_000` on each distribution, and each rate `<= 1%`. Stage 2 overflows `0/1_000_000` on each distribution, and each rate `<= 1%`. Print `overflows/N` per distribution. If any distribution exceeds 1%, K2 fires. |
| K3 | Same-language baseline versus crate `orient3d_exact` on the Stage 2 streams. | On each distribution, matched signs `1_000_000/1_000_000` wherever the crate exact stage returns `Ok`. Baseline out-of-scope `0/1_000_000` on these distributions (coordinates at most `1e9`). Print `matched/total` and `out_of_scope/N`. Any sign mismatch fires K3. |
| K4 | Literal C++ CGAL EPICK timing half. | OPEN / [unverified]. Not evaluated. A claim that the >2× CGAL kill passed, or that CGAL parity holds in either direction, is forbidden. |
| K5 | Filter-certified signs on the frozen difference-rounding family below. Ground truth is crate `orient3d_exact` when it returns `Ok`. | `certified_wrong/certified = 0/certified`. Print `certified`, `certified_wrong`, `fallthrough`, `exact_overflow`, each over the family denominator. Any certified sign that disagrees with exact fires K5. |

ANY failure of K1, K2, K3, or K5 stops the release. K4 stays OPEN
whether or not the other kills hold. An OPEN K4 is a disclosed
remainder, not a silent pass.

If K5 fires on the unmodified Stage-2 filter, a disclosed precondition
repair is allowed: the filter may refuse to certify when a translated
difference is not exactly representable in f64. The K5 family, seed, N,
and expected `0` wrong certified signs stay frozen. Golden pins are not
edited to hide a K5 repair. If a repair changes a Stage 1 or Stage 2
pin, K1 fires and the candidate is NOT-READY unless the pin change is
itself a disclosed consequence and root accepts a new freeze — this
lane does not retune pins.

## K5 family (frozen)

Hand quads, `H = 1 << 53`:

1. `a=(H,1,0) b=(H,0,1) c=(H,0,0) d=(-H+1,0,0)`
2. swap `a` and `b` of quad 1
3. `a=(H,0,0) b=(0,H,0) c=(0,0,1) d=(0,0,0)`
4. `a=(H-1,2,0) b=(H-1,0,3) c=(H-1,1,1) d=(-(H-1),0,0)`
5. unit tetrahedron `a=(0,0,0) b=(1,0,0) c=(0,1,0) d=(0,0,1)`
6. coplanar `a=(0,0,0) b=(1,0,0) c=(0,1,0) d=(1,1,0)`
7. `a=(H,1,1) b=(H,2,0) c=(H,0,2) d=(-H+1,1,0)`
8. `a=(H-3,4,-2) b=(H-5,-1,3) c=(H-7,2,2) d=(-(H-9),-3,1)`

Sweep: seed `0xD1FF_0000_0000_0001`, N = 20_000, same SplitMix64 as the
census. Each coordinate:

- `edge = 1<<53` if the next draw is even, else `-(1<<53)`
- `delta = next % 2048` (0 through 2047)
- `x = edge - delta` if `edge > 0`, else `edge + delta`
- `y = (next % 33) - 16`
- `z = (next % 33) - 16`

Family denominator = 8 + 20_000 = 20_008.

## Forbidden claims

- CGAL EPICK parity, or relative speed versus C++ CGAL EPICK.
- That the original >2× CGAL kill was tested or passed.
- That Python CGAL nanoseconds are predicate cost.
- That beating or trailing the same-language baseline generalizes to
  CGAL.
- Exact orientation for the full i64 domain. Overflow remains typed.
  No bigint fallback is named.
- That the same-language baseline is exact outside its f64-representable
  difference scope.

## Published suite inventory at freeze (source count, not yet run)

- library unit tests: 0
- `tests/pred_tests.rs`: 5
- `tests/timing_golden.rs`: 1
- library doctest: 0
- README doctest: 0

K3, K5, and the README doctest are added after this freeze. Their
expected rows above are already frozen.

## MSRV lock procedure

The crate declares rust-version 1.70. The repository ignores
`**/Cargo.lock`. The local gate still uses `--locked`. Generate the
lock with `cargo +1.70.0 generate-lockfile` so the lock stays version 3.
If a version-4 lock appears, move it aside, resolve fresh with MSRV
cargo, and keep version 3. If `cargo +1.70.0 test --locked` cannot read
the lockfile, move `Cargo.lock` aside, run the MSRV tests, then restore
the lockfile byte-identical and record both sha256 values. The lockfile
is not edited to make the MSRV leg pass.

## Gates (after the freeze)

- `cargo test --locked` on stable
- `cargo +1.70.0 test --locked`
- `cargo +1.101.0 clippy --all-targets -- -D warnings`
- `cargo fmt --check`

`src/` stays the Stage-2 predicate unless K5 requires the disclosed
precondition repair. fmt or clippy repairs are behavior-preserving and
disclosed. Existing golden pins are not rewritten to make a gate pass.
