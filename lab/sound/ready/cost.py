"""What each patch costs, against the app as it is: python3 cost.py DIR

DIR holds one program for each build, named app, faster, ending and so on: the
example `labsec` of the lab's copy, without its line on LAB. They run in turn,
seven times, and the least time counts."""
import random, subprocess, sys
from pathlib import Path
import numpy as np
D = Path(sys.argv[1]); r = random.Random(77); S = [str(r.randrange(2 ** 32)) for _ in range(60)]; names = ["app"] + sorted(p.name for p in D.iterdir() if p.name != "app")
def run(n, bars): o = subprocess.run([D / n, f"bars={bars},journey=arc", *S], capture_output=True, text=True).stdout; return np.array([[float(x) for x in l.split()] for l in o.splitlines()])
for bars in (64, 256):
    T = {}
    for _ in range(7):
        for n in names: x = run(n, bars); T[n] = np.minimum(T.get(n, x), x)
    for n in names: print(f"{bars} bars, {n:12}: a loop {T[n][:, 1].sum() / T['app'][:, 1].sum():.3f}, sections {T[n][:, 3].sum() / T['app'][:, 3].sum():.3f}")
