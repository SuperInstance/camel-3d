M = (1 << 64) - 1
class Rng:
    def __init__(self, s): self.s = s & M
    def next(self):
        self.s = (self.s + 0x9E3779B97F4A7C15) & M
        z = self.s
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & M
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & M
        return z ^ (z >> 31)
    def int(self, lo, hi):
        span = (hi - lo) + 1
        return lo + (self.next() % span)

def quad_uniform_cube(r):
    def pt(): return (r.int(-1_000_000,1_000_000), r.int(-1_000_000,1_000_000), r.int(-1_000_000,1_000_000))
    return [pt(), pt(), pt(), pt()]

def quad_clustered(r):
    def base(): return (r.int(-1000,1000), r.int(-1000,1000), 0)
    d = (r.int(-1000,1000), r.int(-1000,1000), r.int(-1,1))
    return [base(), base(), base(), d]

def quad_integer_grid(r):
    def pt(): return (r.int(-1000,1000), r.int(-1000,1000), r.int(-1000,1000))
    return [pt(), pt(), pt(), pt()]

def quad_cad(r):
    def pt(): return (r.int(-1_000_000_000,1_000_000_000), r.int(-1_000_000_000,1_000_000_000), r.int(-1_000_000_000,1_000_000_000))
    return [pt(), pt(), pt(), pt()]

REF = {
 "uniform_cube": (0xC0FFEE0000000001, quad_uniform_cube,
   [16621309616980366969, 2457311969490146680, 6237756053025861421, 8462489485225965660, 6523867767973071505],
   [713805, -223737, 394347, 338669, -181515, 752295, -848768, -452745, -378338, -147674, 796061, -724025]),
 "clustered": (0xC0FFEE0000000002, quad_clustered,
   [16563596927948427945, 2916533585008393044, 5401539358035139645, 5770929288309320156, 12570511334264360067],
   [916, -199, 0, 498, -829, 0, 970, 524, 0, -190, -406, 0]),
 "integer_grid": (0xC0FFEE0000000003, quad_integer_grid,
   [3272203790520306545, 12945335902624737592, 7407063510731449370, 7418579326971763989, 13906492948656033671],
   [-41, -429, 100, -136, 922, -744, 11, 795, -249, -456, -29, 215]),
 "cad_realistic": (0xC0FFEE0000000004, quad_cad,
   [8168381489043003597, 2383760980711582264, 5673303136580205104, 1927574962664504094, 13850592211259633823],
   [-41187145, 519701775, 743553538, 700716614, -665662279, 486651968, 691028803, -748621778, -921050761, -214332492, -838809501, 994158697]),
}
ok = True
for name,(seed,gen,ref_next5,ref_quad0) in REF.items():
    r = Rng(seed); got_next5 = [r.next() for _ in range(5)]
    r2 = Rng(seed); q = gen(r2)
    got_quad0 = [c for p in q for c in p]
    n_ok = got_next5 == ref_next5
    q_ok = got_quad0 == ref_quad0
    ok = ok and n_ok and q_ok
    print(f"{name}: next5={'MATCH' if n_ok else 'DIFF'} quad0={'MATCH' if q_ok else 'DIFF'}")
    if not n_ok: print("  got ", got_next5, "ref", ref_next5)
    if not q_ok: print("  got ", got_quad0, "ref", ref_quad0)
print("ALL MATCH" if ok else "MISMATCH FOUND")
