"""S8, a second voice under a finished tune, chosen for the whole tune at once:
python3 voice.py [seed]

Needs numpy and ./setup.sh. Against the fixed third and the fixed sixth of the
player (`harmony_of`), under every note of the tune."""
import collections, itertools, random, sys
from concurrent.futures import ProcessPoolExecutor
import numpy as np
from chain import sounding, scale_at, strong, rubs, SCALES
from notes import loop, slot
from ears import rough

LOW = 48
# What the interval to the tune costs, by semitones within the octave.
APART = [3, 9, 5, 0, 0, 2, 4, 1.5, 0, 0, 3, 6]

def below(d, e):
    s = scale_at(d, e); root = d["spec"]["root"]; m = round(e["midi"]); return [p for p in range(m - 1, m - 17, -1) if (p - root) % 12 in s]
def fixed(d, e, count, lo, hi):
    b = below(d, e); p = b[count - 1] if len(b) >= count else None; return p if p is not None and lo <= round(e["midi"]) - p <= hi else None
def places(d, e): return [p for p in below(d, e) if round(e["midi"]) - p >= 3 and p >= LOW] or below(d, e)[2:3] or below(d, e)[:1]
def alone(d, e, p):
    n = slot(d, e["step"])["notes"]; k = 2 if strong(d, e) else 1; inside = any((p - x) % 12 == 0 for x in n); c = APART[(round(e["midi"]) - p) % 12]
    return c + (0 if inside else 1.5 * k) + (3 * k if rubs(d, e, p) else 0) + 0.3 * max(0, round(e["midi"]) - p - 5)
def step(a, b, x, y):
    """From tune a over voice x to tune b over voice y."""
    t, v = b - a, y - x; c = 0.35 * max(0, abs(v) - 2) + (0.8 if v == 0 and t == 0 else 0.5 if v == 0 else 0)
    if t * v > 0: c += 0.7 + (6 if (b - y) % 12 in (0, 7) else 0)
    return c

def search(d, m):
    P = [places(d, e) for e in m]; T = [round(e["midi"]) for e in m]; best = [alone(d, m[0], p) for p in P[0]]; back = []
    for t in range(1, len(m)):
        row = []; now = []
        for y in P[t]:
            c, k = min((best[k] + step(T[t - 1], T[t], x, y), k) for k, x in enumerate(P[t - 1])); now.append(c + alone(d, m[t], y)); row.append(k)
        best = now; back.append(row)
    k = min(range(len(best)), key=lambda k: best[k]); total = best[k]; out = [k]
    for row in reversed(back): out.append(row[out[-1]])
    return [P[t][k] for t, k in enumerate(reversed(out))], total

def nearest(d, m):
    """The plain way: under each note, the best place seen alone."""
    return [min(places(d, e), key=lambda p: alone(d, e, p)) for e in m]

def judge(d, m, v):
    """Outside judges: roughness of all that sounds, chord notes on the beat, motion."""
    q = {}; T = [round(e["midi"]) for e in m]; on = [t for t, p in enumerate(v) if p is not None]
    if not on: return None
    q["given"] = len(on) / len(m); r = []; s = []
    for t in on:
        e = m[t]; x = [(n, .5) for c in d["chords"] if c["vel"] > 0 and c["step"] <= e["step"] < c["step"] + c["dur"] for n in c["notes"]]
        x += [(b["midi"], .7) for b in d["bass"] if b["vel"] > 0 and b["step"] <= e["step"] < b["step"] + b["dur"]]
        a = rough(x + [(T[t], 1)]); r.append(rough(x + [(T[t], 1), (v[t], .6)]) - a)
    q["roughness added"] = np.mean(r)
    st = [t for t in on if strong(d, m[t])]
    if st: q["rubs"] = np.mean([rubs(d, m[t], v[t]) for t in st]); q["off the chord"] = np.mean([all((v[t] - n) % 12 for n in slot(d, m[t]["step"])["notes"]) for t in st])
    pairs = [(a, b) for a, b in zip(on, on[1:]) if b == a + 1 and T[a] != T[b]]
    if pairs:
        w = [(T[b] - T[a]) * (v[b] - v[a]) for a, b in pairs]; q["own way"] = np.mean([x <= 0 for x in w]); q["against"] = np.mean([x < 0 for x in w])
    al = [abs(v[b] - v[a]) for a, b in zip(on, on[1:]) if b == a + 1]
    if al: q["leap"] = np.mean(al); q["stands"] = np.mean([x == 0 for x in al])
    q["gap"] = np.mean([T[t] - v[t] for t in on])
    return q

WAYS = ("third", "sixth", "best alone", "search")
def one(seed):
    d = loop((seed, 0))[1]
    if not d["melody"] or not d["plan"]["harmony"]["slots"]: return None
    m = sounding(d)
    if len(m) < 3 or any((round(e["midi"]) - d["spec"]["root"]) % 12 not in scale_at(d, e) for e in m): return None
    V = dict(zip(WAYS, ([fixed(d, e, 2, 3, 4) for e in m], [fixed(d, e, 5, 8, 9) for e in m], nearest(d, m), search(d, m)[0])))
    whole = {w: judge(d, m, v) for w, v in V.items()}
    # The same notes for all: those where the third (the sixth) sounds.
    pair = {k: {w: judge(d, m, [x if V[k][t] is not None else None for t, x in enumerate(V[w])]) for w in (k, "search")} for k in ("third", "sixth")}
    return whole, pair

def count():
    """The search against a count of every voice, in 60 small cases."""
    r = random.Random(3); n = 0; worst = 0
    while n < 60:
        d = loop((r.randrange(2 ** 32), 0))[1]
        if not d["melody"] or not d["plan"]["harmony"]["slots"]: continue
        m = sounding(d)[:4]
        if len(m) < 4: continue
        T = [round(e["midi"]) for e in m]; all_ = min(sum(alone(d, e, p) for e, p in zip(m, v)) + sum(step(T[t], T[t + 1], v[t], v[t + 1]) for t in range(3)) for v in itertools.product(*(places(d, e) for e in m)))
        worst = max(worst, abs(search(d, m)[1] - all_)); n += 1
    print(f"the search against every voice in 60 cases of four notes: at most {worst:.1e} apart")

def show(name, L):
    L = [y for y in L if y]; print(f"{name:22s}", len(L), "; ".join(f"{k} {np.mean([y[k] for y in L if k in y]):.3f}" for k in ("given", "roughness added", "rubs", "off the chord", "own way", "against", "leap", "stands", "gap")))

if __name__ == "__main__":
    count(); seed = int(sys.argv[1]) if len(sys.argv) > 1 else 7; r = random.Random(seed)
    with ProcessPoolExecutor() as x: R = [y for y in x.map(one, [r.randrange(2 ** 32) for _ in range(3000)], chunksize=10) if y]
    print("seeds from", seed, ";", len(R), "tunes"); print("under every note")
    for w in WAYS: show(w, [y[0][w] for y in R])
    for k in ("third", "sixth"):
        print(f"under the notes that can have a fixed {k}")
        for w in (k, "search"): show(w, [y[1][k][w] for y in R])
