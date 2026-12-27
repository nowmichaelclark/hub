"""S4, a measure that agrees with Mikey's ears: python3 ears.py [today]

Reads ears/answers.json: 14 loops that he called "goes somewhere", "partly" or
"loops", and 17 blind pairs that differ in their chords. Any new measure of a
loop can sit this exam: add it to GOING or SITS. With `today`, needs
./setup.sh and measures 3,000 loops of the present generator."""
import collections, functools, itertools, json, math, random, sys
from pathlib import Path
import numpy as np

A = json.loads((Path(__file__).parent / "ears/answers.json").read_text())

def tile(d, l):
    c = d["cycles"][l]
    return sorted(([e[0] + k * c] + e[1:] for k in range(max(1, math.ceil(d["total"] / c))) for e in d[l] if e[0] + k * c < d["total"]), key=lambda e: e[0])

# ---- goes somewhere

def news(d):
    """The bits of each step of the tune, to a listener who learns it on the way
    (contexts of 3, 2, 1 and 0 steps, escape method C), and its time."""
    m = tile(d, "melody"); tok = [(round(b[2] - a[2]), round(b[0] - a[0])) for a, b in zip(m, m[1:])]
    seen = collections.defaultdict(collections.Counter); out = []
    for i, t in enumerate(tok):
        p = 1.0; done = None; gone = set()
        for o in (3, 2, 1, 0):
            if i < o: continue
            c = {k: v for k, v in seen[tuple(tok[i - o:i])].items() if k not in gone}
            if not c: continue
            n = sum(c.values()) + len(c)
            if t in c: done = p * c[t] / n; break
            p *= len(c) / n; gone |= set(c)
        out.append(-math.log2(done or p / 400))
        for o in range(4):
            if i >= o: seen[tuple(tok[i - o:i])][t] += 1
    return np.array(out), np.array([b[0] for b in m[1:]])

def late_news(d):
    b, at = news(d); a, z = b[at < d["total"] / 2], b[at >= d["total"] / 2]
    return (z.mean() if len(z) else 0) / (a.mean() if len(a) else 1)

def late_distance(d, bars=2, parts=("melody", "chords", "bass")):
    """How far each two bars of the second half are from the nearest earlier
    two bars: 0 the same notes, 1 no note in common."""
    L = bars * d["spb"]; n = round(d["total"] / L); W = [collections.Counter() for _ in range(n)]
    for l in parts:
        for e in tile(d, l):
            P = e[2] if l == "chords" else [e[2]]
            if e[0] // L < n:
                for p in P: W[int(e[0] // L)][l, e[0] % L, round(p)] += 1 / len(P)
    def alike(a, b):
        s = sum(a.values()) + sum(b.values()); return 2 * sum(min(v, b[k]) for k, v in a.items()) / s if s else 1
    return np.mean([1 - max(alike(W[i], W[j]) for j in range(i)) for i in range(max(1, n // 2), n)]) if n > 1 else 0

def tune_bars(d):
    B = collections.defaultdict(list)
    for e in tile(d, "melody"): B[e[0] // d["spb"]].append((e[0] % d["spb"], round(e[2])))
    return len(set(map(tuple, B.values())))

GOING = {"bars in the loop (baseline)": lambda d: d["bars"], "different bars in the tune (baseline)": tune_bars,
         "bits of the pass": lambda d: news(d)[0].sum(), "late news": late_news, "late distance": late_distance}

def order(x, g):
    P = [(x[i] - x[j]) * (g[i] - g[j]) for i, j in itertools.combinations(range(len(g)), 2) if g[i] != g[j]]
    return np.mean([1 if s > 0 else .5 if s == 0 else 0 for s in P])

def going():
    L = A["goes_somewhere"]; g = [["loops", "partly", "goes"].index(d["answer"]) for d in L]; r = random.Random(1)
    print("loop, bars, answer | " + " | ".join(GOING)); V = {k: [f(d) for d in L] for k, f in GOING.items()}
    for i in sorted(range(len(L)), key=lambda i: -g[i]): print(L[i]["name"], L[i]["bars"], L[i]["answer"], *(round(float(v[i]), 2) for v in V.values()))
    for k, x in V.items():
        c = order(x, g); p = np.mean([order(x, r.sample(g, len(g))) >= c for _ in range(20000)])
        print(f"{k}: right order {c:.2f}, by chance {p:.4f}; first album {order(x[:8], g[:8]):.2f}, second {order(x[8:], g[8:]):.2f}")

def steady():
    """Looked at after the exam: do the winners hang on a choice?"""
    L = A["goes_somewhere"]; g = [["loops", "partly", "goes"].index(d["answer"]) for d in L]; s = [i for i, d in enumerate(L) if d["bars"] == 16]
    for b in (1, 2, 4): print(f"late distance over windows of {b} bars: {order([late_distance(d, b) for d in L], g):.2f}")
    for p in (("melody",), ("chords",), ("bass",)): print(f"late distance, {p[0]} alone: {order([late_distance(d, 2, p) for d in L], g):.2f}")
    for k, f in GOING.items(): print(f"16 bars only, {k}: {order([f(L[i]) for i in s], [g[i] for i in s]):.2f}")
    rank = lambda f: np.argsort(np.argsort([f(d) for d in L])); print(f"both winners, by rank: {order(rank(late_news) + rank(late_distance), g):.2f}")

# ---- how the chords sit

def rough(on):
    """Plomp and Levelt's roughness of notes (pitch, loudness), six partials each."""
    k = np.arange(1, 7); f = np.concatenate([440 * 2 ** ((n - 69) / 12) * k for n, _ in on]); a = np.concatenate([v / k for _, v in on])
    s = 0.24 / (0.021 * np.minimum.outer(f, f) + 19) * abs(np.subtract.outer(f, f))
    return (np.minimum.outer(a, a) * (np.exp(-3.5 * s) - np.exp(-5.75 * s))).sum() / 2

def smooth(d):
    ev = [(e[0], e[0] + e[1], round(p), e[3]) for l in ("melody", "chords", "bass") for e in tile(d, l) for p in (e[2] if l == "chords" else [e[2]])]
    on = [[(p, v) for a, b, p, v in ev if a <= s < b] for s in range(1, d["total"], 2)]
    return -np.mean([rough(o) for o in on if o] or [0])

def height(d): return np.mean([p for e in d["chords"] for p in e[2]])
def near(d): return -abs(np.mean([e[2] for e in d["melody"]]) - height(d)) if d["melody"] else float("nan")
def still(d):
    c = [sorted(e[2]) for e in tile(d, "chords")]; c = [x for i, x in enumerate(c) if i == 0 or x != c[i - 1]]
    return -np.mean([np.mean([min(abs(p - q) for q in a) for p in b]) for a, b in zip(c, c[1:])] or [0])

SITS = {"chords near the tune": near, "chords high": height, "little roughness": smooth, "chords move little": still}

def sits():
    print("\npair, his pick | new less old: " + " | ".join(SITS)); T = {k: [f(p["new"]) - f(p["old"]) for p in A["chord_pairs"]] for k, f in SITS.items()}
    for i, p in enumerate(A["chord_pairs"]): print(p["name"], p["picked"], *(round(float(t[i]), 3) for t in T.values()))
    for k, t in T.items():
        told = [(x, p["picked"]) for x, p in zip(t, A["chord_pairs"]) if p["picked"] != "same" and x == x]; same = [abs(x) for x, p in zip(t, A["chord_pairs"]) if p["picked"] == "same"]
        print(f"{k}: his side in {sum(x != 0 and (x > 0) == (h == 'new') for x, h in told)} of {len(told)}; size {np.mean([abs(x) for x, _ in told]):.3f} where he heard a difference, {np.mean(same):.3f} where not")

def today():
    from concurrent.futures import ProcessPoolExecutor
    from notes import loop
    r = random.Random(7)
    with ProcessPoolExecutor() as x: D = list(x.map(loop, [(r.randrange(2 ** 32), 0) for _ in range(3000)], chunksize=20))
    rows = []
    for s, d in D:
        c = d["spec"]; total = c["bars"] * c["stepsPerBar"]; cy = c.get("cycles") or {}
        x = dict(bars=c["bars"], spb=c["stepsPerBar"], total=total, cycles={l: cy.get(l) or total for l in ("melody", "chords", "bass")})
        for l, k in (("melody", "midi"), ("chords", "notes"), ("bass", "midi")): x[l] = [[e["step"], e["dur"], e[k], e["vel"]] for e in d[l] if e["vel"] > 0]
        if x["melody"]: rows.append((c["bars"], d["plan"]["development"] is not None, late_news(x), late_distance(x)))
    print("\ntoday's loops with a tune")
    for lo, hi in ((1, 4), (8, 8), (12, 16), (20, 24), (32, 32)):
        for dev in (False, True):
            q = [x for x in rows if lo <= x[0] <= hi and x[1] == dev]
            if len(q) > 9: print(f"{lo} to {hi} bars, {'developing' if dev else 'simple'}: {len(q)}; late news {np.median([x[2] for x in q]):.2f}, late distance {np.median([x[3] for x in q]):.2f}; at 0.36 or under {np.mean([x[3] <= .36 for x in q]):.2f}")

if __name__ == "__main__":
    going(); steady(); sits()
    if "today" in sys.argv: today()
