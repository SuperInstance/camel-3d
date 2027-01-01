#!/usr/bin/env python3
"""Stage-2 CGAL baseline harness for camel-3d.

Measures CGAL EPICK orient3d throughput through the ONLY available route on
this machine: the prebuilt CGAL Python bindings (pip user-site, no sudo). The
per-predicate cost is dominated by CPython/binding overhead, which is measured
here with explicit controls so the comparison to the native Rust crate is not
misread. The literal C++ CGAL comparison remains OPEN (no CGAL C++ headers or
library are installed, so a C++ harness cannot be compiled).

Predicate stream: SplitMix64 with the same fixed seeds and generators as the
Rust bench (verified bit-for-bit identical), so both harnesses see the same
1e6 predicates per distribution.

Leakest varying-predicate CGAL path found by micro-benchmark:
  mutate 4 reusable Point_3 via set_coordinates, then Tetrahedron_3(...).orientation()
(the module-level K.orientation is a slow Python wrapper; Tetrahedron_3.orientation
is a bound method; Tetrahedron_3 copies its points at construction, so points must
be mutated then the tetra rebuilt each predicate).
"""
import gc
import time

import CGAL
import CGAL.CGAL_Kernel as K

M = (1 << 64) - 1


class Rng:
    __slots__ = ("s",)

    def __init__(self, s):
        self.s = s & M

    def next(self):
        self.s = (self.s + 0x9E3779B97F4A7C15) & M
        z = self.s
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & M
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & M
        return z ^ (z >> 31)

    def int(self, lo, hi):
        return lo + (self.next() % ((hi - lo) + 1))


def quad_uniform_cube(r):
    def pt():
        return (r.int(-1_000_000, 1_000_000), r.int(-1_000_000, 1_000_000), r.int(-1_000_000, 1_000_000))
    return (pt(), pt(), pt(), pt())


def quad_clustered(r):
    def base():
        return (r.int(-1000, 1000), r.int(-1000, 1000), 0)
    d = (r.int(-1000, 1000), r.int(-1000, 1000), r.int(-1, 1))
    return (base(), base(), base(), d)


def quad_integer_grid(r):
    def pt():
        return (r.int(-1000, 1000), r.int(-1000, 1000), r.int(-1000, 1000))
    return (pt(), pt(), pt(), pt())


def quad_cad_realistic(r):
    def pt():
        return (r.int(-1_000_000_000, 1_000_000_000), r.int(-1_000_000_000, 1_000_000_000), r.int(-1_000_000_000, 1_000_000_000))
    return (pt(), pt(), pt(), pt())


DISTRIBUTIONS = [
    ("uniform_cube", 0xC0FF_EE00_0000_0001, quad_uniform_cube),
    ("clustered", 0xC0FF_EE00_0000_0002, quad_clustered),
    ("integer_grid", 0xC0FF_EE00_0000_0003, quad_integer_grid),
    ("cad_realistic", 0xC0FF_EE00_0000_0004, quad_cad_realistic),
]

N = 1_000_000
RUNS = 3

P = K.Point_3
Tetra = K.Tetrahedron_3


def gen_quads(seed, gen, n):
    r = Rng(seed)
    return [gen(r) for _ in range(n)]


def median_ns(fn, n, runs):
    fn()  # warmup: one full pass
    ts = []
    for _ in range(runs):
        t0 = time.perf_counter_ns()
        fn()
        ts.append(time.perf_counter_ns() - t0)
    ts.sort()
    return ts[len(ts) // 2] / n


def main():
    print("camel-3d stage-2 CGAL baseline (measured via Python bindings)")
    print("CGAL version:", getattr(CGAL, "__version__", "?"))
    print("N per distribution:", N, "| runs:", RUNS, "| median after 1 warmup pass")
    print()

    # Overhead controls (distribution-independent; measured on uniform_cube).
    preds = gen_quads(DISTRIBUTIONS[0][1], DISTRIBUTIONS[0][2], 100_000)
    p1 = P(0, 0, 0); p2 = P(0, 0, 0); p3 = P(0, 0, 0); p4 = P(0, 0, 0)
    sc1 = p1.set_coordinates; sc2 = p2.set_coordinates; sc3 = p3.set_coordinates; sc4 = p4.set_coordinates

    def ctrl_empty():
        s = 0
        for (ax, ay, az), (bx, by, bz), (cx, cy, cz), (dx, dy, dz) in preds:
            s += ax
        return s

    def ctrl_setcoords():
        s = 0
        for (ax, ay, az), (bx, by, bz), (cx, cy, cz), (dx, dy, dz) in preds:
            sc1(ax, ay, az); sc2(bx, by, bz); sc3(cx, cy, cz); sc4(dx, dy, dz)
            s += ax
        return s

    def cgal_lean():
        s = 0
        for (ax, ay, az), (bx, by, bz), (cx, cy, cz), (dx, dy, dz) in preds:
            sc1(ax, ay, az); sc2(bx, by, bz); sc3(cx, cy, cz); sc4(dx, dy, dz)
            s += Tetra(p1, p2, p3, p4).orientation()
        return s

    n_ctrl_empty = median_ns(ctrl_empty, len(preds), RUNS)
    n_ctrl_set = median_ns(ctrl_setcoords, len(preds), RUNS)
    n_cgal_lean = median_ns(cgal_lean, len(preds), RUNS)
    print("OVERHEAD CONTROLS (uniform_cube, 100k, ns/op):")
    print("  empty python loop + unpack      : %8.1f" % n_ctrl_empty)
    print("  + set_coordinates x4            : %8.1f  (set_coordinates adds %8.1f)" % (n_ctrl_set, n_ctrl_set - n_ctrl_empty))
    print("  + Tetra build + orientation call: %8.1f  (tetra+orient adds %8.1f)" % (n_cgal_lean, n_cgal_lean - n_ctrl_set))
    print()

    print("%-16s %14s" % ("distribution", "cgal ns/op"))
    for name, seed, gen in DISTRIBUTIONS:
        quads = gen_quads(seed, gen, N)
        # bind locals for speed
        _Tetra = Tetra
        _p1, _p2, _p3, _p4 = p1, p2, p3, p4

        def run():
            s = 0
            for (ax, ay, az), (bx, by, bz), (cx, cy, cz), (dx, dy, dz) in quads:
                sc1(ax, ay, az); sc2(bx, by, bz); sc3(cx, cy, cz); sc4(dx, dy, dz)
                s += _Tetra(_p1, _p2, _p3, _p4).orientation()
            return s

        ns = median_ns(run, N, RUNS)
        print("%-16s %14.1f" % (name, ns))
        del quads
        gc.collect()


if __name__ == "__main__":
    main()
