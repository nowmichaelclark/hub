"""S12, what the sound of a step can and cannot do: python3 steps.py [--files DIR]

Asks if a simple judge can name the ground, if steps repeat, how much louder a
run is, and if a step clicks. `lab/sound/steps/target/release/steps` makes them."""
import subprocess, sys, wave
from pathlib import Path
import numpy as np
P = Path(__file__).parent / "steps/target/release/steps"; NAMES = ["rock", "sand", "gravel", "salt", "snow", "water"]; FS = 48000
def steps(g, v, w, seed, n):
    b = subprocess.run([P, "raw", str(g), str(v), str(w), str(seed), str(n)], capture_output=True).stdout; out = []; i = 0
    while i < len(b): m = int(np.frombuffer(b, "<u4", 1, i)[0]); out.append(np.frombuffer(b, "<f4", m, i + 4).astype(float)); i += 4 + 4 * m
    return out
EDGE = np.geomspace(60, 14000, 21)
def features(x):
    # loudness in 20 bands and in 8 slices of time, each against the whole, in dB, and how peaky it is
    p = np.abs(np.fft.rfft(x, 65536)) ** 2; f = np.fft.rfftfreq(65536, 1 / FS); e = x ** 2; whole = e.sum()
    bands = [p[(f >= a) & (f < b)].sum() / p.sum() for a, b in zip(EDGE, EDGE[1:])]; t = np.cumsum(e) / whole
    cuts = [0, .005, .015, .03, .06, .1, .16, .25, 9]; at = lambda s: t[min(int(s * FS), len(t) - 1)]
    slices = [at(b) - at(a) for a, b in zip(cuts, cuts[1:])]
    return np.array([10 * np.log10(v + 1e-5) for v in bands + slices] + [20 * np.log10(np.abs(x).max() / np.sqrt(e.mean()))])
loud = lambda x: 10 * np.log10(np.max(np.convolve(x ** 2, np.ones(int(.05 * FS)) / (.05 * FS), "valid")))
if __name__ == "__main__":
    if "--files" in sys.argv:
        d = Path(sys.argv[sys.argv.index("--files") + 1]); d.mkdir(parents=True, exist_ok=True)
        for g, name in enumerate(NAMES):
            y = np.zeros(int(9.5 * FS)); t = .2; k = 0
            for v, gap, n in ((1.4, .42, 8), (5.0, .26, 12)):
                for x in steps(g, v, 1, 1000, n): i = int(t * FS); y[i:i + len(x)] += x; t += gap; k += 1
                t += .5
            y = y[:int((t + .3) * FS)] * .7
            with wave.open(str(d / f"{name}.wav"), "wb") as w: w.setnchannels(1); w.setsampwidth(2); w.setframerate(FS); w.writeframes((np.clip(y, -1, 1) * 32767).astype("<i2").tobytes())
        sys.exit()
    r = np.random.default_rng(3); speeds = [.7, 1.4, 3.0, 5.0]
    know = {g: [features(x) for v in speeds for x in steps(g, v, 1, int(r.integers(1e9)), 13)][:50] for g in range(6)}
    new = {g: [features(x) for v in speeds for x in steps(g, v, 1, int(r.integers(1e9)), 50)] for g in range(6)}
    mean = {g: np.mean(k, 0) for g, k in know.items()}; sd = np.sqrt(np.mean([np.var(k, 0) for k in know.values()], 0)) + 1e-3
    far = lambda a, b: np.sqrt((((a - b) / sd) ** 2).mean())
    table = np.zeros((6, 6), int)
    for g in new:
        for x in new[g]: table[g, min(mean, key=lambda h: far(x, mean[h]))] += 1
    print(f"the judge names {np.trace(table) / table.sum():.3f} of {table.sum()} new steps; rows are the true ground"); print("          " + " ".join(f"{n:>6}" for n in NAMES)); [print(f"{n:>8}  " + " ".join(f"{v:6d}" for v in row)) for n, row in zip(NAMES, table)]
    for g in range(6):
        f = [features(x) for x in steps(g, 1.4, 1, int(r.integers(1e9)), 200)]; pair = [far(a, b) for a, b in zip(f, f[1:])]; near = min(far(mean[g], mean[h]) for h in range(6) if h != g)
        walk, run = (np.array([loud(x) for x in steps(g, v, 1, 7, 100)]) for v in (1.4, 5.0)); X = steps(g, 1.4, 1, 77, 100) + steps(g, 5.0, 1, 77, 100)
        edge = max(20 * np.log10(max(abs(x[0]), abs(x[-1])) / np.abs(x).max() + 1e-9) for x in X); peak = max(np.abs(x).max() for x in X)
        print(f"{NAMES[g]:7} two steps on it differ by {np.median(pair) / near:.2f} of the way to the nearest ground (5% differ by less than {np.percentile(pair, 5) / near:.2f}); a run is {np.median(run) - np.median(walk):.1f} dB louder; steps vary by {walk.std():.1f} dB; first and last sample {edge:.0f} dB under the peak; highest peak {peak:.2f}")
