"""S2 and S3, the end of a tune and the way from chord to chord: python3 notes.py

Needs numpy and ./setup.sh. Makes 3,000 loops four times with the patched
generator (flags 0 today, 1 the whole last bar moves home, 17 only its last
note does, 2 the nearest inversions) and compares their notes."""
import collections, functools, itertools, json, os, random, re, struct, subprocess
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
import numpy as np

GEN = Path(__file__).parent.parent / "work/balladfalls/core/target/release/examples/dlgen"

def loop(a):
    seed, flags = a; text = subprocess.run([GEN, "--show", str(seed)], capture_output=True, text=True, env={**os.environ, "LAB": str(flags)}).stdout; d = {}
    for m in re.finditer(r"^(spec|plan|drums|bass|chords|melody|texture|choices) [0-9a-f]{16}\n(.*)$", text, re.M):
        t = re.sub(r":(-?)x([0-9a-f]{16})", lambda k: ":" + k[1] + repr(struct.unpack(">d", bytes.fromhex(k[2]))[0]), m[2])
        d[m[1]] = json.loads(re.sub(r"([{,])([A-Za-z_][A-Za-z0-9_]*):", r'\1"\2":', t))
    return seed, d

def home(d, e): return round(e["midi"]) % 12 == d["spec"]["root"] % 12
def slot(d, step):
    h = d["plan"]["harmony"]; q = step % h["cycleSteps"]; return [s for s in h["slots"] if q >= s["startStep"]][-1]
def clash(d, e): return any((round(e["midi"]) - n) % 12 in (1, 11) for n in slot(d, e["step"])["notes"])

def endings(D):
    for k, name in ((0, "today"), (1, "the bar moves home"), (17, "the last note moves home")):
        written = []; heard = []; new = []; chords = 0; lost = collections.Counter(); leap = []
        for s, d in D[k].items():
            m = d["melody"]; o = D[0][s]
            if not m or len({e["phrase"] for e in m}) < 2: continue
            end = max(m, key=lambda e: e["step"]); snd = [e for e in m if e["vel"] > 0]
            if not snd: continue
            last = max(snd, key=lambda e: e["step"]); heard.append(home(d, last))
            if not end.get("steps"): written.append(home(d, end))
            if not heard[-1]: lost["the tune's layer has left before its end" if last is not end else "a borrowed chord bends the note" if last.get("steps") else "the closing bar rests"] += 1
            if m != o["melody"]:
                chords += d["chords"] != o["chords"]
                if home(d, last): new.append(clash(d, last))
                i = [j for j in range(len(m)) if m[j]["midi"] != o["melody"][j]["midi"]][0]
                if i: leap.append(abs(m[i]["midi"] - m[i - 1]["midi"]))
        print(f"{name}: {len(heard)} tunes; written end at home {np.mean(written):.3f}, last sounding note at home {np.mean(heard):.3f}; not at home because {dict(lost)}")
        if new: print(f"   {len(leap)} tunes changed; new ends that rub on the chord {np.mean(new):.3f}; leap into the change {np.mean(leap):.1f} semitones; the chords' octave changed too in {chords}")
    old = [clash(d, e) for d in D[0].values() if d["melody"] and len({x["phrase"] for x in d["melody"]}) > 1 for e in [max((x for x in d["melody"] if x["vel"] > 0), key=lambda x: x["step"], default=None)] if e and home(d, e)]
    print(f"   today's ends at home that rub on the chord {np.mean(old):.3f}")

@functools.lru_cache(None)
def moves(a, b):
    if len(a) == len(b): return sum(abs(x - y) for x, y in zip(a, b))
    D = {}
    for i, j in itertools.product(range(len(a)), range(len(b))):
        D[i, j] = abs(a[i] - b[j]) + (0 if i == j == 0 else min(D.get(p, 1e9) for p in ((i - 1, j), (i, j - 1), (i - 1, j - 1))))
    return D[len(a) - 1, len(b) - 1]

def row(d):
    out = []
    for x in d["plan"]["harmony"]["slots"]:
        n = {int(y) for e in d["chords"] if x["startStep"] <= e["step"] < x["startStep"] + x["lengthSteps"] for y in e["notes"]}
        if n: out.append(tuple(sorted(n)))
    return [a for i, a in enumerate(out) if a != out[i - 1]] if len(set(out)) > 1 else []

def chords(D):
    kinds = collections.defaultdict(list)
    for s, d in D[0].items():
        if d["chords"] and len(row(d)) > 1 and len(row(D[2][s])) > 1:
            kinds["opened in fifths" if d["choices"]["openFifths"] == "on" else "borrowed or sliding chords" if any(x.get("steps") for x in d["plan"]["harmony"]["slots"]) else "plain"].append(s)
    for kind, S in kinds.items():
        print(f"{kind}: {len(S)} loops")
        for k, name in ((0, "today"), (2, "nearest")):
            Q = [row(D[k][s]) for s in S]; way = [np.mean([moves(q[i - 1], q[i]) for i in range(len(q))]) / np.mean([len(c) for c in q]) for q in Q]
            top = [max(abs(q[i][-1] - q[i - 1][-1]) for i in range(len(q))) for q in Q]; low = [any(b - a < 3 and b < 52 for c in q for a, b in zip(c, c[1:])) for q in Q]
            print(f"   {name:8s} {np.mean(way):.2f} semitones a note a change; a jump of the top note of 5 or more in {np.mean(np.array(top) >= 5):.3f}; middle {np.mean([np.mean(sum(map(list, q), [])) for q in Q]):.1f}; seconds below 52 in {np.mean(low):.3f}")
    print("other layers changed:", sum(D[0][s][l] != D[2][s][l] for s in D[0] for l in ("drums", "bass", "melody", "choices")))

if __name__ == "__main__":
    r = random.Random(7); seeds = [r.randrange(2 ** 32) for _ in range(3000)]; D = {}
    with ProcessPoolExecutor() as x:
        for k in (0, 1, 17, 2): D[k] = dict(x.map(loop, [(s, k) for s in seeds], chunksize=20))
    endings(D); chords(D)
