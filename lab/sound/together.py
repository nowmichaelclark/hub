"""S9, the last chord, and S10, all the winners at once: python3 together.py [seed]

Needs numpy and ./setup.sh. Flags: 128 the heard end, 256 bars that fit, 2048 the
last chord lets home in, 512 the second voice, 64 the tune that grows (only in
long pieces, see grow.py). What sounds is judged: chords, bass and textures."""
import random, sys
from chain import *
from notes import loop
from voice import judge

def under(d, at, layers=("chords", "bass", "texture")):
    """The pitches that sound at step `at`."""
    out = []
    for l in layers:
        for e in d.get(l) or []:
            if e["vel"] > 0 and e["step"] <= at < e["step"] + e["dur"]: out += e["notes"] if "notes" in e else [e["midi"]] if "midi" in e else []
    return out
def near(p, notes):
    x = [(round(p) - round(n)) % 12 for n in notes]; return 0 not in x and (1 in x or 11 in x)

def look(d):
    m = sounding(d); p = [round(e["midi"]) for e in m]; q = measure(d, p); st = [e for e in m if strong(d, e)]
    q["end rubs"] = near(p[-1], under(d, m[-1]["step"])); q["rub"] = np.mean([near(e["midi"], under(d, e["step"])) for e in st]) if st else np.nan
    q["on beat rub, chords"] = np.mean([near(e["midi"], under(d, e["step"], ("chords",))) for e in st]) if st else np.nan
    v = [e.get("under") for e in m]
    if any(x is not None for x in v) and any("harm" in e for e in m):
        t = [i for i in range(len(m)) if "harm" in m[i] and v[i] is not None]
        q["voice rubs"] = np.mean([near(v[i], under(d, m[i]["step"])) for i in t]) if t else np.nan; j = judge(d, m, v); q["voice own way"] = j.get("own way", np.nan); q["voice roughness"] = j["roughness added"]
    return q

NAMES = {0: "today", 128: "the heard end", 256: "bars that fit", 384: "end and bars", 2048: "the last chord", 2432: "chord, bars, end", 512: "second voice", 3008 - 512: "all but the voice", 3008: "all", 3008 - 128: "all but the end", 3008 - 256: "all but the bars", 3008 - 2048: "all but the chord"}
if __name__ == "__main__":
    seed = int(sys.argv[1]) if len(sys.argv) > 1 else 13; flags = [int(x) for x in sys.argv[2:]] or list(NAMES); r = random.Random(seed); S = [r.randrange(2 ** 32) for _ in range(3000)]; D = {}
    with ProcessPoolExecutor() as x:
        for k in dict.fromkeys([0] + flags): D[k] = dict(x.map(loop, [(s, k) for s in S], chunksize=20))
        S = [s for s in S if D[0][s]["melody"] and D[0][s]["plan"]["harmony"]["slots"] and len(sounding(D[0][s])) > 1 and len({e["phrase"] for e in D[0][s]["melody"]}) > 1]
        print("seeds from", seed, ";", len(S), "tunes")
        for k in flags:
            L = [D[k][s] for s in S]; Q = list(x.map(look, L, chunksize=20))
            print(f"{NAMES[k]}:", "; ".join(f"{q} {np.nanmean([y.get(q, np.nan) for y in Q]):.3f}" for q in ("home", "end rubs", "rub", "on beat rub, chords", "repeat", "late distance", "late news", "step", "voice rubs", "voice own way", "voice roughness") if any(q in y for y in Q)))
            print("   layers changed:", ", ".join(f"{l} {np.mean([d[l] != D[0][s][l] for s, d in zip(S, L)]):.3f}" for l in ("drums", "bass", "chords", "texture", "melody", "choices")))
