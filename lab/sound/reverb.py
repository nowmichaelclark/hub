"""S1, the reverb of Ballad Falls: python3 reverb.py [search]

Needs numpy, scipy and ./setup.sh. Without a word it measures the clicks that
the core itself makes (example labir): how dense the echoes are (1 is noise),
how uneven the spectrum of the tail is, the decay, and how much the level of
a held note depends on its pitch. With `search` it looks for the table and the
allpasses again (about two minutes)."""
import math, subprocess, sys, tempfile
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
import numpy as np
from scipy.signal import butter, freqz, lfilter

CORE = Path(__file__).parent.parent / "work/balladfalls/core/target/release/examples"
FULL = [.0297, .0371, .0411, .0437, .0503, .0577]
LITE = [.0297, .0411, .0503]
# What the loops set: the gain is 0.74 in most of 3,000 loops (0.713 at the
# lowest 1%), the lowpass lies between 2.1 and 3.8 kHz, 2.86 in the middle.
GAIN, LOWPASS, FS = .74, 2860, 48000

def density(h, at, fs=FS, win=1024):
    w = np.hanning(win); w /= w.sum(); a = max(0, int(at * fs) - win // 2); s = h[a:a + win]
    return (w * (abs(s) > np.sqrt((w * s * s).sum()))).sum() / math.erfc(1 / 2 ** .5)

def tail(h, a=.1, b=.5, fs=FS):
    """Deviation of the level by frequency, in dB, 100 to 400 and 400 to 1,500 Hz."""
    s = h[int(a * fs):int(b * fs)]; H = abs(np.fft.rfft(s * np.hanning(len(s)), 2 ** 17)); f = np.fft.rfftfreq(2 ** 17, 1 / fs); out = []
    for lo, hi in ((100, 400), (400, 1500)):
        k = (f >= lo) & (f < hi); d = 20 * np.log10(H[k] + 1e-15); out.append(round(float((d - np.polyval(np.polyfit(np.log(f[k]), d, 2), np.log(f[k]))).std()), 1))
    return out

def describe(h, fs=FS):
    h = h[np.argmax(abs(h) > 1e-7):]; e = np.cumsum(h[::-1] ** 2)[::-1]; L = 10 * np.log10(e / e[0] + 1e-20)
    H = abs(np.fft.rfft(h, 2 ** 18)); p = 440 * 2 ** ((np.arange(40, 90) - 69) / 12); g = 20 * np.log10(np.interp(p, np.fft.rfftfreq(2 ** 18, 1 / fs), H))
    return (f"density at 0.05, 0.1, 0.2, 0.4 s {[round(float(density(h, t, fs)), 2) for t in (.05, .1, .2, .4)]}  uneven tail {tail(h, fs=fs)} dB  "
            f"60 dB down in {2 * (np.argmax(L < -35) - np.argmax(L < -5)) / fs:.2f} s  energy {10 * np.log10(e[0]):.2f} dB  held notes spread {g.std():.2f} dB")

def lines(times): return np.round(np.array(times) * FS).astype(int) + 128  # a loop runs one block longer

def click(m, U, g, c, seconds=1.2):
    """The lines m with the table U, gains g and output signs c, a lowpass in each."""
    n = len(m); N = int(seconds * FS); off = max(m); buf = np.zeros((n, N + off + 128)); y = np.zeros(N); B, A = butter(2, LOWPASS / FS * 2); z = np.zeros((n, 2))
    for s in range(0, N, 128):
        e = min(N, s + 128); o = np.stack([buf[i, off + s - m[i]:off + e - m[i]] for i in range(n)]); y[s:e] = c @ o
        v, z = lfilter(B, A, o, axis=1, zi=z); buf[:, off + s:off + e] = (U * g) @ v; buf[:, off + s] += s == 0
    return y

def allpass(h, d, g):
    d = round(d * FS); y = np.zeros_like(h)
    for s in range(0, len(h), d):
        e = min(len(h), s + d); y[s:e] = -g * h[s:e] + (h[s - d:e - d] + g * y[s - d:e - d] if s else 0)
    return y

def turn(p, n):
    """A table that keeps energy, from n(n-1)/2 numbers."""
    W = np.zeros((n, n)); W[np.triu_indices(n, 1)] = p; w, V = np.linalg.eigh(1j * (W - W.T)); return (V * np.exp(-1j * w) @ V.conj().T).real

def search_table(a):
    times, seed = a; m = lines(times); n = len(m); r = np.random.default_rng(seed); g = GAIN ** (m / m.mean()); i = np.arange(n)
    f = np.exp(r.uniform(np.log(90), np.log(4000), 900)); lp = freqz(*butter(2, LOWPASS / FS * 2), 2 * np.pi * f / FS)[1]; z = np.exp(2j * np.pi * f[:, None] / FS * m)
    c = np.where(i % 2, -1., 1.); base = np.sqrt(1 / (1 - (g * g).mean() * abs(lp) ** 2))
    def cost(p):
        U = turn(p, n); M = (-(U * g)[None] * lp[:, None, None]).astype(complex); M[:, i, i] += z
        h = abs(np.linalg.solve(M, np.ones((len(f), n, 1), complex))[:, :, 0] @ c) / base; h /= np.sqrt((h * h).mean())
        return ((h - 1) ** 2).mean() + .15 * (abs(U).sum() - n * n ** .5) / (n * (1 - n ** .5)), U
    p = r.uniform(-1, 1, n * (n - 1) // 2); best = cost(p); s = .3
    for _ in range(1500):
        q = p + r.normal(0, s, len(p)) * (r.random(len(p)) < .35); k = cost(q)
        if k[0] < best[0]: best, p, s = k, q, s * 1.1
        else: s = max(s * .985, .01)
    return best

def search_allpasses(a):
    seed, count = a; r = np.random.default_rng(seed); best = None
    H = [click(lines(t), np.eye(len(t)), GAIN * np.ones(len(t)), np.ones(len(t))) for t in (FULL, LITE)]
    for _ in range(60):
        d = np.sort(np.exp(r.uniform(np.log(.0035), np.log(.026), count))); g = r.uniform(.45, .7, count)
        # Not close to each other, and not the side's own, or the room would sound like a panned copy.
        if min(np.diff(d) / d[:-1]) < .15 or min(abs(x - y) for x in d for y in (.0051, .0117, .0173, .0229)) < .0004: continue
        k = 0
        for h in H:
            for x, y in zip(d, g): h = allpass(h, x, y)
            k += sum(max(0, 1 - density(h, t)) for t in (.05, .075, .1, .15, .2, .3)) + .12 * sum(tail(h))
        if best is None or k < best[0]: best = (k, d.round(4).tolist(), g.round(2).tolist())
    return best

if __name__ == "__main__":
    if sys.argv[1:] == ["search"]:
        with ProcessPoolExecutor(4) as x:
            for name, t in (("full", FULL), ("lite", LITE)):
                U = min(x.map(search_table, [(t, s) for s in range(8)]), key=lambda v: v[0])[1]; print(name, np.round(U, 4).tolist(), flush=True)
            for n in (2, 3, 4): print(n, "allpasses", min(x.map(search_allpasses, [(s, n) for s in range(8)]), key=lambda v: v[0])[1:], flush=True)
        sys.exit()
    names = {0: "now", 4: "mixing table", 8: "four allpasses", 12: "both"}
    with tempfile.TemporaryDirectory() as d:
        for q in ("full", "lite"):
            for f, name in names.items():
                subprocess.run([CORE / "labir", q, str(f), "48000", d + "/h"], check=True)
                print(f"{q} {name:15s}", describe(np.fromfile(d + "/h", "<f4").astype(float)))
    r = np.random.default_rng(0); t = np.arange(2 * FS) / FS
    print("noise that decays, the ideal: uneven tail", np.mean([tail(r.normal(size=2 * FS) * 10 ** (-3 * t / .95)) for _ in range(12)], 0).round(1), "dB")
