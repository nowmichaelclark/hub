"""S11, what a loop and the sections of long pieces cost against the app as it
is: python3 sections.py BASE_LABSEC [FLAGS...]

BASE_LABSEC is the example `labsec` built in a clean copy of the app (without its
line on LAB). Each program runs in turn, five times; the least time counts."""
import os, random, subprocess, sys
from pathlib import Path
import numpy as np
OURS = Path(__file__).parent.parent / "work/balladfalls/core/target/release/examples/labsec"; r = random.Random(31); S = [str(r.randrange(2 ** 32)) for _ in range(60)]
def run(p, flag, bars):
    o = subprocess.run([p, f"bars={bars},journey=arc", *S], capture_output=True, text=True, env={**os.environ, "LAB": str(flag)}).stdout; return np.array([[float(x) for x in l.split()] for l in o.splitlines()])
for bars in (64, 256):
    W = [("the app", sys.argv[1], 0)] + [(f"flags {f}", OURS, int(f)) for f in sys.argv[2:] or ("0", "64", "3008")]; T = {}
    for _ in range(5):
        for n, p, f in W: x = run(p, f, bars); T[n] = x if n not in T else np.minimum(T[n], x)
    b = T["the app"]
    for n, _, _ in W: x = T[n]; q = x[:, 3] / b[:, 3]; print(f"{bars} bars, {n}: a loop {x[:, 1].sum() / b[:, 1].sum():.3f}; sections all together {x[:, 3].sum() / b[:, 3].sum():.3f}, the middle piece {np.median(q):.3f}, the worst {q.max():.3f}")
