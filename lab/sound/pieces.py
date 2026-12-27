"""S10 on long pieces: python3 pieces.py [BARS...]. The tunes of 500 pieces
(own, answers, theme B, the grown ones) with today's code, flag 64 alone and all
the winners at once (3008)."""
import grow, random, sys, collections, numpy as np
from concurrent.futures import ProcessPoolExecutor
r = random.Random(29); seeds = [r.randrange(2 ** 32) for _ in range(500)]
def run(a):
    bars, flag, part = a; grow.seeds = part; return grow.run(bars, flag)
if __name__ == "__main__":
    with ProcessPoolExecutor() as x:
        for bars in map(int, sys.argv[1:] or ["64", "256", "1024"]):
            P = [seeds[i::4] for i in range(4)]
            for flag, name in ((0, "today"), (64, "the tune that grows"), (3008, "all")):
                D = [d for y in x.map(run, [(bars, flag, p) for p in P]) for d in y if d["own"]]
                kinds = collections.defaultdict(list)
                for d in D:
                    kinds["own"].append((d, d["own"]))
                    for t in d["tunes"]:
                        if t["notes"]: kinds["theme B" if t["kind"] == 1 else "answered" if t["kind"] == 2 else "grown"].append((d, t["notes"]))
                L = [grow.longest(d) for d in D]
                print(f"{bars} bars, {name}: {len(D)} pieces, longest time on the same bars {np.median([l[0] for l in L]):.0f} s; " + "; ".join(
                    f"{k}: rubs {np.mean([z for d, n in v for z in grow.fit(d, n)[1]]):.3f}, ends at home {np.mean([(round(n[-1][2]) - d['root']) % 12 == 0 for d, n in v]):.3f}" for k, v in sorted(kinds.items())))
