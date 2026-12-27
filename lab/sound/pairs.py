"""Sound files of a loop as it is and with a change, one after the other at one
loudness: python3 pairs.py OUT.mp3 SEED FLAGS START SECONDS [changed-first]

Needs numpy, ffmpeg and ./setup.sh. FLAGS as in lab.patch: 8 the allpasses,
17 the end of the tune, 2 the chords."""
import os, re, struct, subprocess, sys, tempfile
from pathlib import Path
import numpy as np

RENDER = Path(__file__).parent.parent / "work/balladfalls/core/target/release/examples/dlrender"; RATE = 48000
out, seed, flags, start, long = sys.argv[1], sys.argv[2], sys.argv[3], float(sys.argv[4]), float(sys.argv[5])

def render(f):
    with tempfile.TemporaryDirectory() as d:
        subprocess.run([RENDER, "--seed", seed, "--seconds", str(start + long + 1), "--stereo", "--wander", "0", "--rate", str(RATE), "--wav", d + "/a.wav"], env={**os.environ, "LAB": str(f)}, check=True, stdout=subprocess.DEVNULL)
        b = open(d + "/a.wav", "rb").read()
    i = b.index(b"data") + 8; x = np.frombuffer(b[i:i + (len(b) - i) // 8 * 8], "<f4").reshape(-1, 2)[int(start * RATE):int((start + long) * RATE)].astype(float)
    log = subprocess.run(["ffmpeg", "-v", "info", "-f", "f32le", "-ar", str(RATE), "-ac", "2", "-i", "-", "-af", "ebur128", "-f", "null", "-"], input=x.astype("<f4").tobytes(), capture_output=True).stderr.decode()
    x = x * 10 ** ((-20 - float(re.findall(r"I:\s+(-?[\d.]+) LUFS", log)[-1])) / 20)
    x[:1440] *= np.linspace(0, 1, 1440)[:, None]; x[-12000:] *= np.linspace(1, 0, 12000)[:, None]; return x

a, b = render(0), render(int(flags)); k = min(1, .89 / max(abs(a).max(), abs(b).max()))
print(f"the difference lies {10 * np.log10(((a - b) ** 2).mean() / (a ** 2).mean()):.1f} dB under the loop")
if len(sys.argv) > 6: a, b = b, a
x = np.concatenate([a, np.zeros((RATE * 9 // 10, 2)), b]) * k
subprocess.run(["ffmpeg", "-y", "-v", "error", "-f", "f32le", "-ar", str(RATE), "-ac", "2", "-i", "-", "-b:a", "256k", out], input=x.astype("<f4").tobytes(), check=True)
