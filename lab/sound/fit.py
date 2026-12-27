"""S7, bars that move whole to where they fit the chords, in the generator itself:
python3 fit.py [seed]

Needs numpy and ./setup.sh. Flags: 128 the heard end goes home (S6), 256 each bar
moves whole along the scale to the nearest place with the fewest rubs, 384 both."""
import sys, random
from chain import *
from notes import loop
def play(d):
    """Every pass of the tune over the loop, for tunes with a length of their own."""
    s = d["spec"]; T = s["bars"] * s["stepsPerBar"]; c = (s.get("cycles") or {}).get("melody") or T
    return [rubs(d, {**e, "step": t}) for e in sounding(d) if strong(d, e) for t in np.arange(e["step"], T, c)]
if __name__ == "__main__":
    seed = int(sys.argv[1]) if len(sys.argv) > 1 else 7; r = random.Random(seed); S = [r.randrange(2 ** 32) for _ in range(3000)]; D = {}
    with ProcessPoolExecutor() as x:
        for k in (0, 128, 256, 384): D[k] = dict(x.map(loop, [(s, k) for s in S], chunksize=20))
        S = [s for s in S if D[0][s]["melody"] and D[0][s]["plan"]["harmony"]["slots"] and len(sounding(D[0][s])) > 1 and len({e["phrase"] for e in D[0][s]["melody"]}) > 1]
        print("seeds from", seed, ";", len(S), "tunes")
        for k, n in ((0, "today"), (128, "the heard end"), (256, "bars that fit"), (384, "both")):
            L = [D[k][s] for s in S]; Q = list(x.map(measure, L, [[round(e["midi"]) for e in sounding(d)] for d in L], chunksize=20)); a = [y for d in L for y in play(d)]
            print(f"{n}:", "; ".join(f"{q} {np.nanmean([y.get(q, np.nan) for y in Q]):.3f}" for q in ("home", "end rubs", "rub", "chord", "step", "leap", "repeat", "late distance", "late news")))
            up = [((round(e["midi"]) - y) % 12 == 1) for d in L for e in sounding(d) if strong(d, e) and rubs(d, e) for y in [min(slot(d, e["step"])["notes"], key=lambda y: 0 if (round(e["midi"]) - y) % 12 == 1 else 1)]]
            print(f"   of the rubs, a semitone over a chord note (not only under one) {np.mean(up):.3f}")
            ch = sum(d["melody"] != D[0][s]["melody"] for s, d in zip(S, L)); oth = sum(d[l] != D[0][s][l] for s, d in zip(S, L) for l in ("drums", "bass", "chords", "choices"))
            print(f"   rubs over every pass {np.mean(a):.3f}; tunes changed {ch / len(S):.3f}; other layers changed {oth}")
