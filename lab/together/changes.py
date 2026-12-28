#!/usr/bin/env python3
"""E41: which parts of how many worlds each patch changes. changes.py DIR"""
import pathlib
import sys

order = "9-river-ranges 10-every-room-reached 11-sponge-rooms 14-sponge-rock 12-dune-ends ways-back 20-fallen-rock 21-start-on-foot 22-plant-rings".split()
parts = "before ground water caves obstacles start rocks pebbles plants".split()


def read(name):
    out = {}
    for line in (pathlib.Path(sys.argv[1]) / f"{name}.txt").read_text().splitlines():
        w = line.split()
        out[w[0], w[1]] = dict(zip(w[2::2], w[3::2]))
    return out


print(f"{'patch':22} {'worlds':8}" + "".join(f"{p:>10}" for p in parts))
last = read(order[0])
for name in order[1:]:
    now = read(name)
    for kind in ("plain", "planet"):
        keys = [k for k in now if k[0] == kind]
        n = [sum(now[k][p] != last[k][p] for k in keys) for p in parts]
        print(f"{name:22} {kind:8}" + "".join(f"{v:>10}" for v in n) + f"   of {len(keys)}")
    last = now
