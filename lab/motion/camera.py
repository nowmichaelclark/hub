"""M10, a camera that glides: python3 camera.py BENTFABLES [OUT_SCENE_DIR]

Needs numpy and a clone of Bent Fables. Reads the scenes `quiet-*`, finds the
places where the camera changes its speed in one moment, and puts one smooth
curve (a monotone cubic) through the same keys."""
import copy, glob, json, os, sys
import numpy as np
SHARE, LEAST, KEEP = .2, 10., 4.   # a jump: over a fifth, and over 10 px a second; the cure may leave 4

def track(cam):
    """[(t, ease, x, y, ln zoom)], each channel read as the app reads it."""
    T = sorted({k["t"] for k in cam}); out = {}
    def at(ch, start, t):
        ks = sorted([(k["t"], k.get("ease", "step"), np.array(k[ch] if ch == "at" else [np.log(k[ch])], float)) for k in cam if ch in k], key=lambda k: k[0]); a = None
        for i, k in enumerate(ks):
            if k[0] <= t: a = i
        t0, v0 = (0., start) if a is None else (ks[a][0], ks[a][2]); n = 0 if a is None else a + 1
        if n >= len(ks): return v0, None
        t1, e, v1 = ks[n]; p = (t - t0) / (t1 - t0) if t1 > t0 else 0
        return (v0 if e == "step" else v0 + (v1 - v0) * (p if e == "linear" else p * p * (3 - 2 * p))), e
    return T, lambda t: np.concatenate([at("at", np.array([1440., 1080.]), t)[0], at("zoom", np.zeros(1), t)[0]]), cam

def runs(cam):
    """Stretches of the camera between two cuts: (times, values, eases into each)."""
    T, f, _ = track(cam); R = []; e = {}
    for k in cam: e.setdefault(k["t"], set()).add(k.get("ease", "step"))
    cur = []
    for t in T:
        if "step" in e[t] and cur: R.append(cur); cur = []
        cur.append((t, f(t), "inout" if "inout" in e[t] else "linear"))
    R.append(cur); return R

def screen(v, a, b):
    """A change from a to b as pixels of the frame: the middle, and the edge for the zoom."""
    z = np.exp((a[2] + b[2]) / 2); return np.array([(b[0] - a[0]) * z, (b[1] - a[1]) * z, 1440 * (b[2] - a[2])]) / v

def look(R):
    """Jumps of speed and full stops at inner keys, and whether the camera moves at all."""
    jump = stop = inner = 0; moves = False; worst = 0
    for r in R:
        s = [(screen(b[0] - a[0], a[1], b[1]), b[2]) for a, b in zip(r, r[1:])]; moves |= any(np.linalg.norm(v) > 1 for v, _ in s)
        for (u, e), (w, g) in zip(s, s[1:]):
            inner += 1; ue, wg = (0 * u if e == "inout" else u), (0 * w if g == "inout" else w); d = np.linalg.norm(wg - ue); m = max(np.linalg.norm(ue), np.linalg.norm(wg))
            if d > LEAST and d > SHARE * m: jump += 1; worst = max(worst, d)
            if e == g == "inout" and min(np.linalg.norm(u), np.linalg.norm(w)) > LEAST: stop += 1
    return jump, stop, inner, moves, worst

def glide(r):
    """The keys of one run on a monotone cubic (Fritsch and Carlson; harmonic slopes)."""
    if len(r) < 3: return None
    t = np.array([k[0] for k in r]); y = np.array([k[1] for k in r]); h = np.diff(t); d = np.diff(y, axis=0) / h[:, None]; m = np.zeros_like(y)
    for i in range(1, len(t) - 1):
        a, b = 2 * h[i] + h[i - 1], h[i] + 2 * h[i - 1]; ok = d[i - 1] * d[i] > 0
        m[i][ok] = (a + b) / (a / d[i - 1][ok] + b / d[i][ok])
    m[0] = 0 if r[1][2] == "inout" else d[0]; m[-1] = 0 if r[-1][2] == "inout" else d[-1]
    def f(x):
        i = min(max(np.searchsorted(t, x, "right") - 1, 0), len(h) - 1); u = (x - t[i]) / h[i]
        return y[i] * (1 + 2 * u) * (1 - u) ** 2 + h[i] * m[i] * u * (1 - u) ** 2 + y[i + 1] * u * u * (3 - 2 * u) + h[i] * m[i + 1] * u * u * (u - 1)
    # As few linear keys as keep each change of speed under KEEP px a second.
    out = [t[0]]; fine = np.arange(t[0], t[-1], 1 / 60); s = np.array([screen(1 / 60, f(a), f(a + 1 / 60)) for a in fine]) if len(fine) else []; last = 0
    for i in range(1, len(fine)):
        if np.linalg.norm(s[i] - s[last]) > KEEP and fine[i] - out[-1] >= 1 / 30: out.append(round(float(fine[i]), 3)); last = i
    out.append(t[-1]); return out, f

def rewrite(cam):
    new = []
    for r in runs(cam):
        g = glide(r); first = True
        for x, v in ([(k[0], k[1]) for k in r] if not g else [(x, g[1](x)) for x in g[0]]):
            e = "step" if first else r[-1][2] if not g else "linear"
            new.append({"t": round(float(x), 3), "at": [round(float(v[0]), 1), round(float(v[1]), 1)], "zoom": round(float(np.exp(v[2])), 5), "ease": e}); first = False
    return new

if __name__ == "__main__":
    F = sorted(glob.glob(sys.argv[1] + "/scenes/quiet-*.scene.json")); rows = []
    for p in F:
        d = json.load(open(p)); cam = d.get("camera") or []; R = runs(cam) if cam else []
        j, s, n, mv, worst = look(R) if R else (0, 0, 0, False, 0)
        if not mv: rows.append((p, False)); continue
        new = rewrite(cam); J = look(runs(new)); _, f, _ = track(cam); _, g, _ = track(new)
        off = 0
        for x in np.arange(0, d["length"], 1 / 30):
            a, b = f(x), g(x); off = max(off, np.linalg.norm((a[:2] - b[:2]) * np.exp(a[2])), 1440 * abs(a[2] - b[2]))
        size = os.path.getsize(p); grow = (len(json.dumps(new)) - len(json.dumps(cam))) / size
        cuts = [round(r[0][0], 3) for r in R] == [round(r[0][0], 3) for r in runs(new)]
        rows.append((p, True, j, s, n, worst, J[0], J[1], J[4], off, grow, cuts, len(cam), len(new)))
        if len(sys.argv) > 2 and (j or s): e = copy.deepcopy(d); e["camera"] = new; json.dump(e, open(os.path.join(sys.argv[2], os.path.basename(p)), "w"))
    M = [r for r in rows if r[1]]; J = [r for r in M if r[2]]; S = [r for r in M if r[3]]
    print(f"{len(F)} scenes, {len(M)} with a camera that moves; {len(J)} ({len(J) / len(M):.0%}) have a jump of speed, {len(S)} a full stop between two moves, {len([r for r in M if r[2] or r[3]])} one of the two")
    print(f"jumps {sum(r[2] for r in M)} of {sum(r[4] for r in M)} inner keys, left {sum(r[6] for r in M)}; stops {sum(r[3] for r in M)}, left {sum(r[7] for r in M)}; cuts kept in {sum(r[11] for r in M)}")
    print(f"off the old camera, px of 2880: middle {np.median([r[9] for r in M]):.1f}, worst {max(r[9] for r in M):.1f}; the scene file grows by {np.median([r[10] for r in M]):.2%} in the middle, {max(r[10] for r in M):.1%} at worst")
    print("full stops between two moves:", ", ".join(f"{os.path.basename(r[0])[6:-11]} {r[3]}" for r in S))
    for r in sorted(J, key=lambda r: -r[5])[:25]: print(f"  {os.path.basename(r[0])[6:-11]:18s} jumps {r[2]:3d}, worst {r[5]:5.0f} px/s; left {r[6]}, worst {r[8]:.0f}; off {r[9]:.1f} px; keys {r[12]} to {r[13]}; file {r[10]:+.1%}")
