"""The short listening pack of December 28, 2026: python3 pack.py OUT_DIR

Five files, one question each. Needs numpy, ffmpeg and ./setup.sh. Which side is
the changed one comes from a throw of the dice (seed below) and is written in
"Which is which.txt"."""
import os, random, re, subprocess, sys, tempfile
from pathlib import Path
import numpy as np
RENDER = Path(__file__).parent.parent / "work/balladfalls/core/target/release/examples/dlrender"; R = 48000; OUT = Path(sys.argv[1]); OUT.mkdir(parents=True, exist_ok=True)

def wav(seed, flags, secs, request=""):
    with tempfile.TemporaryDirectory() as t:
        subprocess.run([RENDER, "--seed", str(seed), *(["--request", request] if request else []), "--seconds", f"{secs:.2f}", "--stereo", "--wander", "0", "--rate", str(R), "--wav", t + "/a.wav"], env={**os.environ, "LAB": str(flags)}, check=True, stdout=subprocess.DEVNULL)
        b = open(t + "/a.wav", "rb").read()
    i = b.index(b"data") + 8; return np.frombuffer(b[i:i + (len(b) - i) // 8 * 8], "<f4").reshape(-1, 2).astype(float)
def level(x):
    log = subprocess.run(["ffmpeg", "-v", "info", "-f", "f32le", "-ar", str(R), "-ac", "2", "-i", "-", "-af", "ebur128", "-f", "null", "-"], input=x.astype("<f4").tobytes(), capture_output=True).stderr.decode()
    return x * 10 ** ((-20 - float(re.findall(r"I:\s+(-?[\d.]+) LUFS", log)[-1])) / 20)
def cut(x, a, long, fade=.25):
    y = x[int(a * R):int((a + long) * R)].copy(); n = int(fade * R); y[:n // 4] *= np.linspace(0, 1, n // 4)[:, None]; y[-n:] *= np.linspace(1, 0, n)[:, None]; return y
def put(name, a, b, gap=1.2):
    a, b = level(a), level(b); k = min(1, .89 / max(abs(a).max(), abs(b).max())); x = np.concatenate([a, np.zeros((int(gap * R), 2)), b]) * k
    subprocess.run(["ffmpeg", "-y", "-v", "error", "-f", "f32le", "-ar", str(R), "-ac", "2", "-i", "-", "-b:a", "224k", str(OUT / name)], input=x.astype("<f4").tobytes(), check=True); return len(x) / R

dice = random.Random(28); key = {}; total = 0
def pair(name, now, new):
    global total
    first = dice.random() < .5; key[name] = "changed first, today second" if first else "today first, changed second"; total += put(name, *((new, now) if first else (now, new)))
pair("1 Clean notes.mp3", *(cut(wav(1781835565, f, 40), 15.8, 18) for f in (0, 128 | 256 | 2048)))
at = (19.2, 38.4, 57.6, 163.2)
pair("2 A tune that grows.mp3", *(np.concatenate([cut(x, t, 9.6) for t in at]) for x in (wav(4231256587, f, 176, "bars=256,journey=arc") for f in (0, 64))))
total += put("3 Two loops.mp3", cut(wav(1509538681, 0, 32, "bars=16"), 0, 29.3, 1), cut(wav(4178729828, 0, 34, "bars=16"), 0, 29.8, 1)); key["3 Two loops.mp3"] = "the program says: the first goes somewhere, the second loops"
pair("4 Second voice.mp3", *(cut(wav(2183651356, f, 34), 15.5, 15.5) for f in (0, 512)))
pair("5 Smoother chords.mp3", *(cut(wav(405238536, f, 34), 0, 15.5) for f in (0, 2)))
print(f"{total:.0f} seconds"); [print(k, "|", v) for k, v in key.items()]
