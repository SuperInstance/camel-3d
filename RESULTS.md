# camel-3d — Stage 1 Results

Date: 2026-12-30. Scope: STAGE 1 of the camel-3d spike only (staged predicate + census + agreement). The timing benchmark is a separate later stage and is NOT built here. publish = false.

## 1. Load-bearing inputs (verbatim, never re-tuned)

Rank-5 row (FUSE.md:96):

> | 5 | camel-3d staged predicates | B-P8 | 3 | 5 | 3 | 3 | 135 | Enabler both contact and PN lanes need. Shewchuk phrase is hearsay; CGAL parity is the honest target. |

Kill test 5 (FUSE.md:112):

> 5. camel-3d: The crate dies if filter+exact 3D orientation is >2× slower than CGAL EPICK on 1e6 random predicates, or if i128 overflow exceeds 1% without a named bigint fallback.

The kill has two halves. Stage 1 measures the OVERFLOW half only. The TIMING half (>2× vs CGAL EPICK) is stage 2 and is OPEN.

## 2. Design [design]

- `orient3d(a, b, c, d) -> Result<i8, Overflow>` returns the sign (-1/0/1) of the tetrahedron volume determinant (4x4 determinant of rows `a 1`, `b 1`, `c 1`, `d 1`) for integer points (`Pt3`, i64 coordinates).
- Stage (a) fast filter (`src/filter.rs`, private): f64 arithmetic with a certified error bound. Preconditions: every coordinate |v| <= 2^53 converts to f64 exactly, and the translated differences (exact integers of the same magnitude) are exact too. The bound is `32 * EPS * P` with EPS = 2^-53 and P the sum of absolute values of the six monomials of the expansion; the operation sequence rounds at most ~6 times per monomial, so 32 leaves a wide margin. When |det_fast| > bound the computed sign provably equals the exact sign; otherwise the query falls through. Coordinates beyond 2^53 skip the filter entirely. f64 appears ONLY in this module.
- Stage (b) exact (`src/exact.rs`, public as `orient3d_exact`): i128 expansion of the translated 3x3 determinant (row operations leave the 4x4 determinant unchanged). Every operation is checked (`checked_mul/add/sub`); any failing step fails closed with `Overflow`. No floating point in this path.
- Stage (c) `Overflow` is a typed unit struct (implements Display + Error). An arbitrary-precision (bigint) fallback is DELIBERATELY NOT implemented; `orient3d_traced` reports which stage decided (`Path::Filter` / `Path::Exact`) so callers can count how often a bigint fallback would be needed.
- House identity: zero third-party dependencies; `#![forbid(unsafe_code)]`; `#![deny(missing_docs)]`; MSRV 1.70 (`rust-version = "1.70"`, edition 2021); no f64 in any exact/certified decision path; fixed seeds (SplitMix64, constants below); goldens pinned (`golden_census_pins`); publish = false.

Known overflow boundary [design]: for coordinates bounded by C, |det| <= ~5.2*(2C)^3; i128 (max ~1.7e38) is exceeded only around C >= ~1.5e13. Unit-tested with coordinates at 2^61 (Overflow) and 2^54 with a fitting determinant (Ok).

## 3. Census (N = 100,000 quads per distribution) [measured]

Fixed SplitMix64 seeds: uniform_cube 0xC0FF_EE00_0000_0001, clustered 0xC0FF_EE00_0000_0002, integer_grid 0xC0FF_EE00_0000_0003, cad_realistic 0xC0FF_EE00_0000_0004. These are census-only runs; the 1e6 timing benchmark is stage 2.

| distribution | coordinates | disagreements (staged vs exact) | overflows | overflow rate | filter hits | filter-hit rate |
|---|---|---|---|---|---|---|
| uniform_cube ([-1,1]^3 at 1e-6 encoding) | [-1e6, 1e6] | 0 | 0 | 0.00% | 0 | 0.00% |
| clustered near-degenerate (a,b,c on z=0; |d.z| <= 1) | [-1e3, 1e3] | 0 | 0 | 0.00% | 33,341 | 33.341% |
| integer_grid | [-1e3, 1e3] | 0 | 0 | 0.00% | 0 | 0.00% |
| cad_realistic (~1e6 magnitude, 1e-3 grid, scale 1e3) | [-1e9, 1e9] | 0 | 0 | 0.00% | 0 | 0.00% |

Notes:

- Agreement: 0 disagreements staged-vs-exact across all 400,000 queries (asserted in `census_report` and pinned in `golden_census_pins`).
- The clustered distribution's filter hits are exactly the count of exactly-coplanar queries (d.z = 0), verified independently by a standalone replication of the fixed-seed RNG stream (33,341 both ways). Near-degenerate queries land in the filter band and are decided exactly; non-degenerate clustered queries clear the band.
- Overflow counts are golden-pinned (all 0). An earlier draft pin (33,368) was measured on a pre-refactor build and could not be reproduced after test-file restructuring; the pin was re-measured on the final code and cross-verified with the independent RNG replication. Determinism holds on repeated runs of the final code.
- Degenerate-case tests [measured]: unit tetrahedron sign -1 (sign flips under point swap), exactly coplanar -> 0, duplicate points -> 0, axis-aligned -> correct sign, near-coplanar within 1e-6 (real units; d one encoding unit off the plane) -> staged == exact, nonzero, coplanar variant takes the exact stage.

## 4. Kill verdict — OVERFLOW half only

Kill condition (overflow half): "i128 overflow exceeds 1% without a named bigint fallback."

Measured overflow rate: 0.00% on all four census distributions (0/100,000 each) [measured]. 0% <= 1%, so the overflow half of the kill does NOT fire on these distributions. Caveats: (1) no bigint fallback exists — if a future corpus (e.g. coordinates >= ~1.5e13, or deeper CAD encodings) pushes overflow above 1%, the kill fires; the census count is the instrumentation for that decision. (2) The TIMING half is unmeasured and stays OPEN (stage 2).

Verdict: OVERFLOW half — SURVIVES on the measured distributions [measured]; TIMING half — OPEN [stage 2].

## 5. Gates [measured]

Run on 2026-12-30 in this directory (details in the final handoff report):

- `cargo test` (stable 1.99.1): 5 integration tests passed, 0 failed (known_signs, near_coplanar_within_one_micro_unit, overflow_is_typed_and_filter_is_skipped, census_report, golden_census_pins); 0 lib tests; 0 doc-tests.
- `cargo +1.70.0 test`: see handoff report (Cargo.lock moved aside and restored byte-identical, verified with cmp).
- `cargo clippy --all-targets -- -D warnings`: clean.
- `cargo fmt --check`: clean.

## 6. What stage 2 needs

1. Timing harness: filter+exact orient3d vs CGAL EPICK on 1e6 random predicates (release builds, fixed seeds), to decide the >2× half of the kill. Not built here by design.
2. A real-CAD corpus check: if measured overflow rate ever approaches 1%, the named bigint fallback becomes a kill-mitigation requirement.
3. Optional: Shewchuk-style tighter filter bound (current bound is conservative; a tighter bound only raises the filter-hit rate).


---

# camel-3d — Stage 2 Results (timing benchmark + timing-half kill evaluation)

Date: 2026-12-30. Scope: STAGE 2 only — the timing benchmark and the timing half of the kill. Stage 1 (staged predicate + census + agreement) landed clean (0% overflow, 0 disagreements/400k, gates green). publish = false. The predicate in `src/` is UNCHANGED; this stage only adds the bench harness, golden count pins, and the CGAL baseline harness.

## 1. Kill wording under test (timing half, verbatim)

FUSE.md:112 (test 5): "camel-3d: The crate dies if filter+exact 3D orientation is >2× slower than CGAL EPICK on 1e6 random predicates, or if i128 overflow exceeds 1% without a named bigint fallback."

- OVERFLOW half: SURVIVES at stage 1 (0.00% overflow on all four census distributions ≤ 1%). Not re-litigated here.
- TIMING half: this stage's subject. Verdict in §6.

## 2. CGAL baseline — provenance and honest resolution [measured]

Probe order (no sudo, no apt-get):

1. `pkg-config --exists CGAL` → no CGAL.
2. `python3 -c 'import CGAL'` → ModuleNotFoundError initially.
3. `pip install --user cgal` / `CGAL` → blocked by PEP 668 (externally-managed environment).
4. `pip install --break-system-packages CGAL` → SUCCEEDED: **CGAL 6.2.1.post202612162330**, a prebuilt manylinux wheel (12.2 MB) installed to user site. No sudo.

So a real CGAL IS obtainable and callable — but only through its **Python bindings** (`CGAL.CGAL_Kernel`: `orientation`, `Tetrahedron_3.orientation`, `Point_3`). The literal C++ leg is impossible on this machine:

- No CGAL C++ headers or library exist anywhere (`/usr/include/CGAL` empty; the wheel ships no `.hh`/`.h`; no dpkg cgal; no `EPICK*.hh` under /usr or ~/.local). CGAL is header-only, so a C++ harness would need those headers — unavailable. A C++ harness cannot be compiled.

Baseline correctness verification [measured]: CGAL `orientation`/`Tetrahedron_3.orientation` compared against a Python big-int ground truth (sign of det3[(a-d),(b-d),(c-d)]) on 20,000 random + forced near-degenerate cases with coordinates up to 1e9: **0 mismatches**. Sign convention: `crate_orient3d = -CGAL_orientation` (CGAL returns +1 where the crate's 4×4 determinant returns -1 for the unit tetrahedron). Large exactly-coplanar inputs → 0; 2^60-magnitude coordinates handled exactly.

**Baseline label: [measured-CGAL via Python bindings, CGAL 6.2.1] — NOT a fair predicate-cost comparison.** The only available CGAL route is the Python bindings, whose per-predicate cost is dominated by CPython/binding overhead (quantified in §4). The literal C++ CGAL EPICK comparison remains **OPEN** (mandatory disclosure; honesty beats false comparability).

## 3. Benchmark methodology [measured]

Rust side (`benches/orient3d_timing.rs`, run via `cargo bench`, release/bench profile opt-level 3):

- N = 1,000,000 predicates per distribution; fixed SplitMix64 seeds identical to the stage-1 census (0xC0FFEE000000000{1..4}), so the stage-2 stream is the first 1e6 draws of the same stream.
- Methods: (a) staged filter+exact chain = `camel_3d::orient3d`; (b) pure-exact-only = `camel_3d::orient3d_exact`.
- Per distribution: predicate stream pre-generated once; 1 warmup pass; 7 measured passes; report the **median ns/op**. `std::time::Instant` for timing; `std::hint::black_box` on each input quad per call and on the accumulated checksum so nothing is optimised away.

CGAL side (`baseline_cgal.py`):

- Same N, same fixed seeds, same generators. The Python SplitMix64 + generators were verified **bit-for-bit identical** to the Rust stream (first 5 `next()` values and the first quad match on all four distributions; `verify_rng.py`).
- Leakest varying-predicate path found by micro-benchmark: mutate 4 reusable `Point_3` via `set_coordinates`, then `Tetrahedron_3(...).orientation()`. (The module-level `K.orientation` is a slow Python wrapper — 1623 ns fixed-input; the `Tetrahedron_3.orientation` bound method is 345 ns fixed-input; `Tetrahedron_3` copies its points at construction, so points must be mutated and the tetra rebuilt each predicate.)
- 1 warmup pass; 3 measured passes; median ns/op.

## 4. ns/op table [measured]

Release, median of runs, N=1e6 per distribution. Crate = native Rust; CGAL = via Python bindings.

| distribution | crate staged ns/op | crate exact ns/op | CGAL (Python) ns/op | filter hit % | overflows |
|---|---|---|---|---|---|
| uniform_cube | 16.93 | 21.06 | 2987.2 | 100.00 | 0 |
| clustered | 24.68 | 21.12 | 3122.3 | 66.59 | 0 |
| integer_grid | 16.98 | 21.09 | 2755.8 | 100.00 | 0 |
| cad_realistic | 16.99 | 21.16 | 2634.4 | 100.00 | 0 |

Filter-hit rates (true filter hit = `Path::Filter`, the filter decided with its error bound):

- uniform_cube / integer_grid / cad_realistic: **100.00%** (filter decides every query; 0 exact fall-throughs).
- clustered: **66.59%** filter-decided; **33.41%** fall through to exact — these are exactly the coplanar queries (d.z = 0), 334,059 / 1,000,000.

Terminology note: stage 1's RESULTS.md "filter hits" column actually counted exact fall-throughs (`Path::Exact`). Here "filter hit %" is the true filter-hit rate (`Path::Filter`). Stage 1's clustered "33,341 filter hits" (N=1e5) equals stage 2's clustered fall-throughs (334,059 at N=1e6; the first 1e5 of the same stream = 33,341). Consistent.

Staged vs pure-exact: on the three 100%-filter-hit distributions the staged chain (16.9-17.0 ns) is FASTER than pure-exact (21.1 ns) — the f64 filter decides without touching i128. On clustered (66.59% filter hit) staged (24.68 ns) is SLOWER than pure-exact (21.12 ns), because the 33.41% fall-throughs pay filter + exact.

CGAL (Python) overhead decomposition [measured, uniform_cube]:

| component | ns/op |
|---|---|
| empty Python loop + 4-way unpack | 134.1 |
| + set_coordinates ×4 | 1504.0 (set_coordinates adds 1369.8) |
| + Tetra build + orientation call | 2820.7 (tetra+orient adds 1316.8) |

The CGAL-Python numbers (2634-3122 ns) are ~99% CPython/binding overhead: the Python machinery alone (loop + set_coordinates + Tetra build + dispatch) is ~2820 ns, and even a fixed-input `Tetrahedron_3.orientation()` bound-method call is 345 ns. The actual C++ CGAL EPICK orient3d computation is a small, unmeasurable-here fraction of this. The crate (16.9-24.7 ns) is native Rust with no interpreter. **The crate-vs-CGAL(Python) ratio (~100-160×) is a Python-overhead artifact, NOT a measurement of CGAL EPICK's predicate cost.**

## 5. Deterministic counts (golden pins) [measured]

Pinned in `tests/timing_golden.rs` (`golden_stage2_counts`), N=1e6, fixed seeds. staged-vs-exact disagreements = 0 and overflows = 0 on every distribution (re-confirms stage-1 agreement at 10× scale).

| distribution | filter_decided | exact_fallthrough | overflows | sign -1 | sign 0 | sign +1 | disagreements |
|---|---|---|---|---|---|---|---|
| uniform_cube | 1,000,000 | 0 | 0 | 500,517 | 0 | 499,483 | 0 |
| clustered | 665,941 | 334,059 | 0 | 333,287 | 334,059 | 332,654 | 0 |
| integer_grid | 1,000,000 | 0 | 0 | 499,998 | 0 | 500,002 | 0 |
| cad_realistic | 1,000,000 | 0 | 0 | 499,829 | 0 | 500,171 | 0 |

(clustered sign_zero = exact_fallthrough = 334,059: every fall-through is an exactly-coplanar query; the filter never decides a sign-0 query.)

## 6. Kill verdict — TIMING half [measured + disclosed]

Pre-registered timing-half kill: "filter+exact 3D orientation is >2× slower than CGAL EPICK on 1e6 random predicates."

- **OVERFLOW half (stage 1): SURVIVES** — 0.00% overflow (≤ 1%).
- **TIMING half: OPEN vs literal CGAL EPICK.** The only CGAL route on this machine is the Python bindings, whose per-predicate cost (2634-3122 ns) is ~99% CPython/binding overhead (§4). It therefore cannot fairly measure CGAL EPICK's C++ predicate cost against the native Rust crate (16.9-24.7 ns). The literal C++ CGAL EPICK 2× threshold is not evaluable here (no CGAL C++ headers/library; a C++ harness cannot be compiled).

Verdict wording (per the task template): **PASS vs the declared [measured-CGAL via Python bindings] baseline — the ">2× slower" kill condition is not met on the measured numbers — but the literal CGAL (C++) leg is OPEN; no CGAL parity is claimed in either direction.** The ~100-160× crate advantage over CGAL-Python is a Python-overhead artifact, not evidence that the crate beats or ties true C++ CGAL EPICK.

What would close the OPEN leg: a C++ CGAL EPICK harness (requires CGAL C++ headers/library, unavailable here), or any fair same-language adaptive-predicate baseline. Neither was built this stage: the task's design-baseline fallback is scoped to "if CGAL is NOT obtainable," and CGAL IS obtainable (via Python); the Python route is reported as [measured-CGAL] with overhead disclosure rather than replaced.

## 7. Gates [measured]

Run on 2026-12-30 in this directory after adding the bench:

- `cargo test` (stable 1.99.1): 5 integration tests (pred_tests) + 1 integration test (timing_golden::golden_stage2_counts) passed, 0 failed; 0 lib tests; 0 doc-tests.
- `cargo +1.70.0 test`: same 6 passed, 0 failed. Cargo.lock backed up and restored **byte-identical** (verified with `cmp` → LOCK_IDENTICAL; cargo 1.70 did not alter the v3 lock).
- `cargo clippy --all-targets -- -D warnings`: clean.
- `cargo fmt --check`: clean.

## 8. Files added/changed (this stage only; predicate src/ untouched)

- `bench_common.rs` (new, crate root): shared harness — SplitMix64 RNG, the four stage-1 quad generators (byte-identical logic), `gen_quads`, `stage2_counts`, `DISTRIBUTIONS`, `TIMING_N`. Included via `#[path]` from the bench and the golden test; NOT part of the lib crate.
- `benches/orient3d_timing.rs` (new): Rust timing bench (staged + pure-exact, warmup + median-of-7, black_box). Emits the ns/op table + filter-hit % + deterministic COUNTS.
- `tests/timing_golden.rs` (new): golden pins for the deterministic counts (`golden_stage2_counts`).
- `baseline_cgal.py` (new): CGAL Python-bindings baseline harness (1e6 × 4 distributions, leanest path, overhead controls).
- `verify_rng.py` (new): verifies the Python SplitMix64 + generators are bit-for-bit identical to the Rust stream.
- `Cargo.toml`: added `[[bench]] name = "orient3d_timing" harness = false`. No new dependencies.
- `src/` (lib.rs, filter.rs, exact.rs): **unchanged** — the predicate was not rewritten.

---

# camel-3d — 0.1.0 publish-candidate results

Date: 2027-01-01. Scope: package the Stage 1+2 spike as an unpublished
publish candidate, and ship a same-language adaptive baseline. `publish`
stays `false`. This lane does not publish.

PRE-REGISTRATION.md sha256
`9f654b48dfa86678ecdb99c08b0dd9aafdaf410f5a0fee413159c528fe804f0e`,
frozen 2027-01-01T03:48:52Z, before the first `cargo test` of this
candidate. The freeze file was not edited after measuring.

Crate name `camel-3d`: crates.io HTTP 404, crate does not exist
[verified-by-fetch]. camel-exact 0.2.0 is live (checksum
`1f8e3ff77b21d751b4833a1ae4822b7e8612292c73ae9120989322fff6a9dd93`,
rust-version 1.70) [verified-by-fetch]. This crate does not depend on
camel-exact.

## 9. What stayed open

The literal C++ CGAL EPICK timing half of the original kill stays
**OPEN / [unverified]**. Re-probe on 2027-01-01T03:48Z: CGAL 6.2.1
imports in Python; `pkg-config CGAL` fails; `/usr/include/CGAL`,
`/usr/include/boost`, and `/usr/include/gmp.h` are absent [measured].
No CGAL parity is claimed. The >2× CGAL kill was not tested and did
not pass. Python CGAL timings from Stage 2 remain binding-overhead
numbers, not predicate cost. They were not re-measured this pass.

The same-language baseline below does not close that leg.

## 10. Same-language baseline [design + measured]

`baseline_adaptive.rs` is outside the library. It does not call the
crate predicates.

- Filter: f64 interval arithmetic, one-ulp outward enclosure.
- Exact stage: Shewchuk-style expansion, sign read by exact dyadic
  accumulation of the expansion components.
- Scope: exact only when every coordinate and every translated
  difference is an exact f64. Otherwise typed out-of-scope. Full i64
  exactness is not claimed. No bigint fallback.

K3, Stage 2 streams, N = 1_000_000 per distribution [measured]:

| distribution | matched / compared | out_of_scope / N | baseline filter / N | baseline exact fallthrough / N |
|---|---|---|---|---|
| uniform_cube | 1_000_000/1_000_000 | 0/1_000_000 | 1_000_000/1_000_000 | 0/1_000_000 |
| clustered | 1_000_000/1_000_000 | 0/1_000_000 | 665_941/1_000_000 | 334_059/1_000_000 |
| integer_grid | 1_000_000/1_000_000 | 0/1_000_000 | 1_000_000/1_000_000 | 0/1_000_000 |
| cad_realistic | 1_000_000/1_000_000 | 0/1_000_000 | 1_000_000/1_000_000 | 0/1_000_000 |

All distributions: matched `4_000_000/4_000_000`. Same counts on stable
1.99.1 and rustc 1.70.0.

## 11. Kill verdicts [measured]

| ID | Result | Denominators |
|---|---|---|
| K1 | HELD | Stage 1 disagreements `0/400_000`. Stage 2 disagreements `0/4_000_000`. Stage 1 pins re-fired: path-exact `0/100_000`, `33_341/100_000`, `0/100_000`, `0/100_000`. Stage 2 pins re-fired, including clustered filter-decided `665_941/1_000_000` and exact-fallthrough `334_059/1_000_000`. |
| K2 | HELD | Stage 1 overflows `0/100_000` on each of 4 distributions. Stage 2 overflows `0/1_000_000` on each of 4 distributions. Each rate is `<= 1%`. No bigint fallback exists. |
| K3 | HELD | Baseline matched `4_000_000/4_000_000`. Out of scope `0/4_000_000`. |
| K4 | OPEN | C++ CGAL EPICK not evaluated. Not a pass. |
| K5 | HELD | Family `20_008`. Certified `19_989/20_008`. certified_wrong `0/19_989`. Fallthrough `19/20_008`. Exact overflow `0/20_008`. |

K5 did not fire, so `src/filter.rs` and `src/exact.rs` stayed the Stage 2
sources. The filter still admits coordinates by `|v| <= 2^53` and does
not separately test whether each translated difference is an exact f64.
That written precondition gap remains [design]. K5 found no wrong
certified sign on the frozen family; that is not a proof for every
`|v| <= 2^53` input.

## 12. Timing re-measure [measured]

Release, N = 1_000_000, one warmup, median of 7. These numbers are not
pins and were not retuned. They are slower than the 2026-12-30 Stage 2
table (staged then about 16.9–24.7 ns/op). The historical table stays
historical.

`benches/orient3d_timing.rs`:

| distribution | staged ns/op | exact ns/op | filter hit % | overflows |
|---|---|---|---|---|
| uniform_cube | 39.29 | 65.42 | 100.00 | 0/1_000_000 |
| clustered | 60.67 | 68.41 | 66.59 | 0/1_000_000 |
| integer_grid | 54.12 | 120.83 | 100.00 | 0/1_000_000 |
| cad_realistic | 63.45 | 116.94 | 100.00 | 0/1_000_000 |

`benches/baseline_timing.rs`, same harness discipline, separate process:

| distribution | crate ns/op | baseline ns/op | baseline filter / N | out_of_scope / N |
|---|---|---|---|---|
| uniform_cube | 27.56 | 381.07 | 1_000_000/1_000_000 | 0/1_000_000 |
| clustered | 48.85 | 806.17 | 665_941/1_000_000 | 0/1_000_000 |
| integer_grid | 30.62 | 301.55 | 1_000_000/1_000_000 | 0/1_000_000 |
| cad_realistic | 46.32 | 426.55 | 1_000_000/1_000_000 | 0/1_000_000 |

The two benches disagree on crate ns/op. Both rows are reported. Neither
row is a CGAL comparison. A faster crate time against this baseline is
not evidence about CGAL EPICK.

## 13. Gates [measured]

Local `Cargo.lock` is version 3, generated by `cargo +1.70.0
generate-lockfile`. The repository ignores `**/Cargo.lock`.

- `cargo test --locked` stable 1.99.1: 11 integration tests + 1 README
  doctest passed, 0 failed. Split: pred_tests 5, timing_golden 1,
  candidate_kills 2, baseline_agreement 2, filter_diff_rounding 1,
  doctest 1. Library unit tests 0.
- `cargo +1.70.0 test --locked`: same 11 + 1 doctest passed, 0 failed.
- `cargo +1.101.0 clippy --all-targets -- -D warnings`: clean.
- `cargo +1.101.0 fmt --check`: clean.
- `cargo package --locked --allow-dirty --no-verify`: 26 files,
  under the 10 MiB upload cap. Compressed size is recorded after the
  final RESULTS text in the lane report.

## 16. Readiness

READY-WITH-DISCLOSURE for root review. The package is unpublished.
K4 stays OPEN. The same-language baseline does not close the CGAL
timing kill. Timing re-measures are disclosed and are not CGAL
comparisons. The filter difference-representability gap stays [design].

`src/lib.rs` crate docs now include the README so the outsider doctest
runs. Predicate bodies in `filter.rs` and `exact.rs` are unchanged.
Existing golden test bodies are unchanged.

## 14. Blast radius

No `Cargo.toml` depends on `camel-3d` [measured by search]. camel-exact
consumers exist in the gitignored camel tree (`camel-codec` and
`camel-cam-core` path-depend on `camel-exact`). This candidate does not
depend on camel-exact and does not change camel-exact, so those
consumers were not re-gated. A scratch consumer under `/home/proart/tmp`
compiled against this candidate on rustc 1.70.0 and printed
`orient3d=-1` for the unit tetrahedron. No estate tree was edited.

## 15. Remainders [design] / [unverified]

- C++ CGAL EPICK timing: [unverified], K4 OPEN.
- Bigint fallback: not implemented.
- Full i64 exactness: not claimed.
- Filter difference-representability precondition: [design] gap, K5
  family held.
- Same-language baseline exactness outside f64-representable
  differences: out of scope.


