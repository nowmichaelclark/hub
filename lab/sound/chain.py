"""S7, tunes drawn exactly from rules: python3 chain.py [learn]

Needs numpy and ./setup.sh. `learn` writes chain.json, the table of steps along
the scale that 3,000 tunes of the present generator take (other seeds than the
test's). Then way A (every pitch anew) and way B (only what breaks a rule) are
held against today's tunes."""
import collections, itertools, json, math, random, sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
import numpy as np
from notes import loop, home, slot
import ears

HERE = Path(__file__).parent; MOVE = 9; K = 3; SEEN = 40; NEAR = .4; RUB = .001; END = 1e-6
SCALES = json.loads((HERE / "scales.json").read_text())

def sounding(d): return sorted((e for e in d["melody"] if e["vel"] > 0), key=lambda e: e["step"])
def scale_at(d, e): return [int(x) for x in (e.get("steps") or SCALES[d["spec"]["scale"]])]
def index(d, e):
    """The note as a place along the scale in force, or None outside it."""
    s = scale_at(d, e); o, pc = divmod(round(e["midi"]) - d["spec"]["root"], 12); return o * len(s) + s.index(pc) if pc in s else None
def pitch(d, e, i):
    s = scale_at(d, e); return d["spec"]["root"] + 12 * (i // len(s)) + s[i % len(s)]
def beat(d): return 6 if d["spec"]["stepsPerBar"] == 12 else 4
def strong(d, e): return e["step"] % beat(d) == 0 or e["dur"] >= beat(d)
def rubs(d, e, midi=None):
    p = round(e["midi"] if midi is None else midi); n = [(p - x) % 12 for x in slot(d, e["step"])["notes"]]
    return 0 not in n and (1 in n or 11 in n)

# ---- the table

def learn():
    r = random.Random(8); C = collections.defaultdict(collections.Counter)
    with ProcessPoolExecutor() as x: D = [d for _, d in x.map(loop, [(r.randrange(2 ** 32), 0) for _ in range(3000)], chunksize=20)]
    for d in D:
        if not d["melody"] or not d["plan"]["harmony"]["slots"]: continue
        i = [index(d, e) for e in sounding(d)]
        m = [None if a is None or b is None or abs(b - a) > MOVE else b - a for a, b in zip(i, i[1:])]
        for t, y in enumerate(m):
            for k in range(K + 1):
                c = m[t - k:t] if t >= k else [None]
                if y is not None and None not in c: C[tuple(c)][y] += 1
    keep = sorted((c for c in C if sum(C[c].values()) >= SEEN and all(c[j:] in C for j in range(len(c)))), key=lambda c: (len(c), c))
    (HERE / "chain.json").write_text(json.dumps([[list(c), [C[c][y] for y in range(-MOVE, MOVE + 1)]] for c in keep], separators=(",", ":")).replace("]],[[", "]],\n[[") + "\n")

class Table:
    def __init__(self, k=K):
        T = [(tuple(c), n) for c, n in json.loads((HERE / "chain.json").read_text()) if len(c) <= k]
        self.id = {c: i for i, (c, _) in enumerate(T)}; N = np.array([n for _, n in T], float); self.P = N / N.sum(1, keepdims=True)
        self.next = np.array([[self.after(c, y) for y in range(-MOVE, MOVE + 1)] for c, _ in T])
    def after(self, c, y):
        w = tuple(c) + (y,)
        while w not in self.id: w = w[1:]
        return self.id[w]

def back(T, ok):
    """b[t][place, context]: all ways to finish from there that keep the rules."""
    n, W = ok.shape; C = len(T.P); b = [None] * n; b[-1] = np.ones((W, C)); rows = np.arange(C)
    for t in range(n - 2, -1, -1):
        g = ok[t + 1][:, None] * b[t + 1]; v = np.zeros((W, C))
        for m in range(2 * MOVE + 1):
            s = m - MOVE; lo, hi = max(0, -s), min(W, W - s)
            if lo < hi: v[lo:hi] += T.P[:, m] * g[lo + s:hi + s][:, T.next[:, m]]
        b[t] = v / (v.max() or 1)
    return b

def ways(T, ok, b, t, p, ctx):
    return [T.P[ctx, m] * ok[t][p + m - MOVE] * b[t][p + m - MOVE, T.next[ctx, m]] if 0 <= p + m - MOVE < ok.shape[1] else 0 for m in range(2 * MOVE + 1)]

def draw(T, ok, ctx, rng):
    """A path p[0..n) with ok[t][p[t]], each in proportion to the chain's own odds:
    a pass back over (place, context), then a walk. ok[0] weighs the start.
    Returns None if no path keeps the rules."""
    n = len(ok); b = back(T, ok)
    def pick(w):
        u = rng() * sum(w); a = 0.0
        for i, x in enumerate(w):
            a += x
            if x > 0 and u < a: return i
        return max(i for i, x in enumerate(w) if x > 0)
    w = ok[0] * b[0][:, ctx]
    if not w.sum() > 0: return None
    out = [pick(list(w))]
    for t in range(1, n):
        p = out[-1]; m = pick(ways(T, ok, b, t, p, ctx)); out.append(p + m - MOVE); ctx = T.next[ctx, m]
    return out

def mulberry(a):
    def f():
        nonlocal a
        a = (a + 0x6D2B79F5) & 0xFFFFFFFF; t = (a ^ a >> 15) * (1 | a) & 0xFFFFFFFF
        t = (t + ((t ^ t >> 7) * (61 | t) & 0xFFFFFFFF) & 0xFFFFFFFF) ^ t; return ((t ^ t >> 14) & 0xFFFFFFFF) / 4294967296
    return f

TABLES = [Table(k) for k in (3, 2, 1, 0)] if (HERE / "chain.json").exists() else []

def rules(d, m, i, lo, hi):
    """ok[t][p - lo]: may note t stand at place p?"""
    ok = np.ones((len(m), hi - lo + 1)); root = d["spec"]["root"]
    for t, e in enumerate(m):
        for p in range(lo, hi + 1):
            q = pitch(d, e, p)
            if strong(d, e) and rubs(d, e, q) or t == len(m) - 1 and (q - root) % 12: ok[t, p - lo] = 0
    return ok

def make(d, way):
    """The tune's pitches by way 'A' or 'B', and what happened."""
    m = sounding(d); i = [index(d, e) for e in m]; note = collections.Counter()
    if None in i or len(m) < 2: return [round(e["midi"]) for e in m], collections.Counter(skipped=1)
    lo, hi = min(i), max(i)
    if hi - lo < 4: lo, hi = lo - 2, hi + 2
    if not any((pitch(d, m[-1], p) - d["spec"]["root"]) % 12 == 0 for p in range(lo, hi + 1)): lo, hi = lo - 3, hi + 3
    ok = rules(d, m, i, lo, hi); rng = mulberry(d["spec"]["layerSeeds"]["melody"] ^ 0x43484149); n = len(m); out = list(i)
    if way == "A": runs = [(0, n)]; free = [True] * n
    else:
        bad = [t for t in range(n) if not ok[t, i[t] - lo]]; free = [any(abs(t - x) <= 1 for x in bad) for t in range(n)]
        runs = [(k[0][0], k[-1][0] + 1) for f, g in itertools.groupby(enumerate(free), key=lambda x: x[1]) if f for k in [list(g)]]
        note["rules broken"] = len(bad)
    for a, z in runs:
        for T in TABLES:
            # The fixed note before starts the walk; up to K notes after still weigh in.
            s = max(0, a - 1); e = min(n, z + K); path = None; ctx = T.id[()]
            if any(abs(out[t] - out[t - 1]) > MOVE for t in range(z + 1, e)): e = z + 1 if z < n else n
            for t in range(max(1, s - K + 1), s + 1):
                y = out[t] - out[t - 1]; ctx = T.next[ctx, y + MOVE] if abs(y) <= MOVE else T.id[()]
            w = ok[s:e].copy()
            for t in range(s, e):
                if not a <= t < z: w[t - s] = 0; w[t - s, out[t] - lo] = 1
            path = draw(T, w, ctx, rng)
            if path: break
            note["shorter memory"] += 1
        if path: out[s:e] = [p + lo for p in path]
        else: note["no way"] += 1
    note["notes drawn"] = sum(z - a for a, z in runs); note["notes moved"] = sum(x != y for x, y in zip(out, i))
    return [pitch(d, e, p) for e, p in zip(m, out)], note

def shift(d, near=NEAR, rub=RUB):
    """Way C, by bars: every bar keeps its figure and moves whole along the scale.
    The moves of all bars are drawn at once, in proportion to: the chain's odds of
    the step from bar to bar, near^(how far a bar moves), rub^(rubs left)."""
    m = sounding(d); i = [index(d, e) for e in m]; note = collections.Counter()
    if None in i or len(m) < 2: return [round(e["midi"]) for e in m], collections.Counter(skipped=1)
    T = TABLES[-1]; s = d["spec"]["stepsPerBar"]; root = d["spec"]["root"]; lo, hi = min(i), max(i); S = range(-4, 5)
    bars = [list(g) for _, g in itertools.groupby(range(len(m)), key=lambda t: m[t]["step"] // s)]
    def fits(k, v):
        w = near ** abs(v)
        for t in bars[k]:
            q = pitch(d, m[t], i[t] + v)
            if not lo - 1 <= i[t] + v <= hi + 1: return 0
            if strong(d, m[t]) and rubs(d, m[t], q): w *= rub
            if t == len(m) - 1 and (q - root) % 12: w *= END
        return w
    f = np.array([[fits(k, v) for v in S] for k in range(len(bars))])
    J = [np.array([[T.P[0, y + MOVE] if abs(y := i[bars[k][0]] + w - i[bars[k - 1][-1]] - v) <= MOVE else 1e-4 for w in S] for v in S]) + 1e-4 for k in range(1, len(bars))]
    b = [None] * len(bars); b[-1] = np.ones(len(S))
    for k in range(len(bars) - 2, -1, -1): b[k] = J[k] @ (f[k + 1] * b[k + 1]); b[k] = b[k] / b[k].max() if b[k].max() else b[k]
    rng = mulberry(d["spec"]["layerSeeds"]["melody"] ^ 0x43484149); out = []; w = f[0] * b[0]
    if not w.sum() > 0: return [round(e["midi"]) for e in m], collections.Counter({"no way": 1})
    for k in range(len(bars)):
        u = rng() * w.sum(); x = next((x for x in range(len(S)) if w[x] > 0 and u < w[:x + 1].sum()), int(w.argmax())); out += [i[t] + S[x] for t in bars[k]]; note["bars"] += 1; note["bars moved"] += S[x] != 0
        if k + 1 < len(bars): w = J[k][x] * f[k + 1] * b[k + 1]
    return [pitch(d, e, p) for e, p in zip(m, out)], note

# ---- the measures

def measure(d, p):
    m = sounding(d); s = d["spec"]["stepsPerBar"]; q = dict(home=(p[-1] - d["spec"]["root"]) % 12 == 0); q["end rubs"] = rubs(d, m[-1], p[-1])
    st = [rubs(d, e, x) for e, x in zip(m, p) if strong(d, e)]; q["rub"] = np.mean(st) if st else np.nan
    q["chord"] = np.mean([any((x - y) % 12 == 0 for y in slot(d, e["step"])["notes"]) for e, x in zip(m, p) if strong(d, e)]) if st else np.nan
    q["step"] = np.mean([abs(a - b) for a, b in zip(p, p[1:])]) if len(p) > 1 else np.nan; q["leap"] = np.mean([abs(a - b) > 7 for a, b in zip(p, p[1:])]) if len(p) > 1 else np.nan
    q["wide"] = any(abs(a - b) > 12 for a, b in zip(p, p[1:]))
    B = collections.defaultdict(list)
    for e, x in zip(m, p):
        j = index(d, {**e, "midi": x}); B[e["step"] // s].append((e["step"] % s, x if j is None else j))
    shape = [tuple((t, j - b[0][1]) for t, j in b) for _, b in sorted(B.items())]
    q["repeat"] = np.mean([x in shape[:k] for k, x in enumerate(shape) if k]) if len(shape) > 1 else np.nan
    c = d["spec"]; total = c["bars"] * s; cy = c.get("cycles") or {}
    if c["bars"] >= 16:
        x = dict(bars=c["bars"], spb=s, total=total, cycles={l: cy.get(l) or total for l in ("melody", "chords", "bass")}, melody=[[e["step"], e["dur"], y, e["vel"]] for e, y in zip(m, p)])
        for l, k in (("chords", "notes"), ("bass", "midi")): x[l] = [[e["step"], e["dur"], e[k], e["vel"]] for e in d[l] if e["vel"] > 0]
        q["late distance"] = ears.late_distance(x); q["late news"] = min(4, ears.late_news(x))
    return q

def greedy(d, end=99):
    """The plain way to do C: bar after bar, the nearest move with the fewest rubs."""
    m = sounding(d); i = [index(d, e) for e in m]
    if None in i: return [round(e["midi"]) for e in m]
    lo, hi = min(i), max(i); out = []
    for _, g in itertools.groupby(range(len(m)), key=lambda t: m[t]["step"] // d["spec"]["stepsPerBar"]):
        g = list(g)
        def cost(v): return (end * (g[-1] == len(m) - 1 and (pitch(d, m[g[-1]], i[g[-1]] + v) - d["spec"]["root"]) % 12 != 0) + sum(strong(d, m[t]) and rubs(d, m[t], pitch(d, m[t], i[t] + v)) for t in g) + 9 * any(not lo - 1 <= i[t] + v <= hi + 1 for t in g), abs(v), abs(i[g[0]] + v - out[-1]) if out else 0)
        v = min(range(-4, 5), key=cost); out += [i[t] + v for t in g]
    return [pitch(d, e, p) for e, p in zip(m, out)]

def heard_end(d, p, always=False):
    """S6 on the pitches p: the last note goes to the next home note, unless it rubs."""
    off = (p[-1] - d["spec"]["root"]) % 12; q = p[-1] - off if off <= 6 else p[-1] + 12 - off
    return p if not always and rubs(d, sounding(d)[-1], q) else p[:-1] + [q]

def one(a):
    d = loop(a)[1]
    if not d["melody"] or not d["plan"]["harmony"]["slots"] or len(sounding(d)) < 2 or len({e["phrase"] for e in d["melody"]}) < 2: return None
    now = [round(e["midi"]) for e in sounding(d)]; A, na = make(d, "A"); B, nb = make(d, "B"); C, nc = shift(d)
    E = heard_end(d, C)
    for e, p in zip(sounding(d), C): e["now"] = e["midi"]; e["midi"] = float(p)
    D, nd = make(d, "B")
    for e in sounding(d): e["midi"] = e["now"]
    return dict(today=measure(d, now), A=measure(d, A), B=measure(d, B), C=measure(d, C), D=measure(d, D), E=measure(d, E), G=measure(d, heard_end(d, greedy(d))), H=measure(d, heard_end(d, greedy(d, .5))), I=measure(d, heard_end(d, greedy(d, 1.5))), J=measure(d, heard_end(d, greedy(d, .5), True)), S6=measure(d, heard_end(d, now))), na, nb, nc, nd

def exact():
    """Small cases against a full count: the share of each tune that keeps the rules."""
    r = np.random.default_rng(3); T = Table(2); worst = 0; seen = 0
    for _ in range(40):
        n, W = 5, 6; ok = (r.random((n, W)) < .7).astype(float); odds = {}
        for p in itertools.product(range(W), repeat=n):
            if not all(ok[t, x] for t, x in enumerate(p)): continue
            c = T.id[()]; w = 1.0
            for a, b in zip(p, p[1:]): w *= T.P[c, b - a + MOVE]; c = T.next[c, b - a + MOVE]
            odds[p] = w
        z = sum(odds.values())
        if not z: continue
        b = back(T, ok); start = ok[0] * b[0][:, T.id[()]]
        for p, w in odds.items():
            c = T.id[()]; q = start[p[0]] / start.sum()
            for t in range(1, n):
                g = ways(T, ok, b, t, p[t - 1], c); m = p[t] - p[t - 1] + MOVE; q *= g[m] / sum(g) if sum(g) else 0; c = T.next[c, m]
            worst = max(worst, abs(q / (w / z) - 1) if w else q); seen += 1
        rng = mulberry(5); assert all(tuple(draw(T, ok, T.id[()], rng)) in odds for _ in range(50))
    print(f"small cases: the walk's odds against a full count of {seen} tunes in 40 cases: at most {worst:.1e} apart, as a share")

if __name__ == "__main__":
    if "learn" in sys.argv: learn(); print("contexts", len(json.loads((HERE / "chain.json").read_text()))); sys.exit()
    print("contexts by memory", [len(T.P) for T in TABLES]); exact()
    seed = int(sys.argv[1]) if len(sys.argv) > 1 else 7; r = random.Random(seed); print("seeds from", seed)
    with ProcessPoolExecutor() as x: R = [y for y in x.map(one, [(r.randrange(2 ** 32), 0) for _ in range(3000)], chunksize=10) if y]
    print(len(R), "tunes")
    for w in ("today", "A", "B", "C", "D", "E", "G", "H", "I", "J", "S6"): print(f"{w:6s}", "; ".join(f"{k} {np.nanmean([y[0][w].get(k, np.nan) for y in R]):.3f}" for k in ("home", "end rubs", "rub", "chord", "step", "leap", "repeat", "late distance", "late news")))
    for w in ("today", "E", "G", "H", "I"): print(w, "spread of late distance", np.nanpercentile([y[0][w].get("late distance", np.nan) for y in R], [10, 50, 90]).round(2), "; bars that jump more than an octave in", round(np.mean([y[0][w]["wide"] for y in R]), 3))
    for w, k in ((1, "A"), (2, "B"), (3, "C"), (4, "D")): print(k, dict(sum((y[w] for y in R), collections.Counter())))
