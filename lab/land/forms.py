#!/usr/bin/env python3
"""E32: reads what `forms` wrote. forms.py CLEAN.f32 FAULTS.f32

1. Do the shares tell the kinds of land apart? Each world is judged by its
   nearest five worlds. 2. Are planted faults seen? A tile is odd if the nearest
   tiles of other clean worlds are far away. A world raises an alarm if its odd
   tiles pass a level that 5 percent of clean worlds pass."""
import sys
import numpy as np

def read(files):
    return np.concatenate([np.fromfile(f, "<f4").reshape(-1, 32) for f in files])

clean = read(sys.argv[1].split(","))
bad = read(sys.argv[2].split(","))
SETS = {
    "forms at 8 m": list(range(0, 10)),
    "forms at 32 m": list(range(10, 20)),
    "forms, both": list(range(0, 20)),
    "measure.rs": list(range(20, 27)),
    "all": list(range(0, 27)),
}
NAMES = ["none", "steps", "teeth", "smooth", "seam", "lattice"]

def scaled(x):
    y = x[:, :27].copy()
    y[:, :20] = np.sqrt(np.maximum(y[:, :20], 0))
    y[:, 20] = np.log1p(y[:, 20])
    y[:, 21] = np.log1p(y[:, 21])
    y[:, 26] = np.log1p(np.minimum(y[:, 26], 500))
    return np.nan_to_num(y)

C, B = scaled(clean), scaled(bad)
mu, sd = C.mean(0), C.std(0) + 1e-3
C, B = (C - mu) / sd, (B - mu) / sd
seeds = clean[:, 27]

print("1. kinds of land")
worlds = np.unique(seeds)
for name, cols in SETS.items():
    W = np.array([np.r_[C[seeds == s][:, cols].mean(0), C[seeds == s][:, cols].std(0)] for s in worlds])
    K = np.array([clean[seeds == s][0, 28] for s in worlds])
    d = ((W[:, None] - W[None]) ** 2).sum(-1)
    np.fill_diagonal(d, np.inf)
    near = np.argsort(d, 1)[:, :5]
    hit = np.mean([np.bincount(K[n].astype(int)).argmax() == k for n, k in zip(near, K)])
    # A guess that always names the most frequent kind.
    base = np.bincount(K.astype(int)).max() / len(K)
    print(f"  {name}: {100*hit:.0f} percent right (always the most frequent kind: {100*base:.0f})")

print("2. planted faults")
half = worlds[: len(worlds) * 3 // 4]
train = np.isin(seeds, half)
def dist(X, T):
    out = np.empty(len(X))
    for i in range(0, len(X), 400):
        d = ((X[i:i+400, None] - T[None]) ** 2).sum(-1)
        out[i:i+400] = np.sqrt(np.partition(d, 3, 1)[:, :3].mean(1))
    return out
test = clean[~train]
for name, cols in SETS.items():
    T = C[train][:, cols]
    good = dist(C[~train][:, cols], T)
    gs = seeds[~train]
    odd = dist(B[:, cols], T)
    # The mean of the eight oddest tiles of a world.
    top = lambda v: np.sort(v)[-8:].mean()
    g = np.array([top(good[gs == s]) for s in np.unique(gs)])
    f0 = np.array([top(odd[(bad[:, 27] == s) & (bad[:, 29] == 0)]) for s in np.unique(bad[:, 27])])
    level = np.quantile(np.r_[g, f0], 0.95)
    line = []
    for f in range(1, 6):
        v = np.array([top(odd[(bad[:, 27] == s) & (bad[:, 29] == f)]) for s in np.unique(bad[:, 27])])
        line.append(f"{NAMES[f]} {100*np.mean(v > level):.0f}")
    # The same world with and without the fault: how often is it odder?
    more = []
    for f in range(1, 6):
        v = np.array([top(odd[(bad[:, 27] == s) & (bad[:, 29] == f)]) for s in np.unique(bad[:, 27])])
        more.append(np.mean(v > f0 * 1.02))
    print(f"  {name}: seen, percent: " + ", ".join(line) + f" | odder than its own clean world: " + " ".join(f"{100*m:.0f}" for m in more))
