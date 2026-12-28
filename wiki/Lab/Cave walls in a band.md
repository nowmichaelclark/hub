# Cave walls in a band

**Cave walls in a band** is an experiment on the caves of Broken Friends (December 27, 2026). The game computes the full value of its cave field, with six layers of 3D noise, at nearly every one of 64,000 points for each piece of cave. The mesh needs the exact value only at points beside a wall. The experiment settles all other points with bounds that need no noise. The meshes came out the same to the last bit, and the field took between a sixth and two fifths of the time.

## The question

Where does the time of a cave go? On five seeded worlds, on one thread, the cave chunks of a zone took 7 to 17 s in total. That is more than the rest of the zone. About 70 percent of it was the field, 20 percent colors and light, 8 percent the repair of touching walls and 2 percent the mesh itself.

The yes was fixed beforehand: the same mesh bits in 10 seeded worlds and 3 plain zones, and half the time or less in the middle world.

## How it works

Surface nets reads a value only in a cell whose corners lie partly in air and partly in rock ([[Surface nets|Background/Surface nets]]). Elsewhere it reads the sign.

1. **Bounds without noise.** Each shape says how far its bumps can move its surface. So each shape gives a lowest and a highest value for a whole block. The joins of the field (smooth minimum, smooth maximum, limits) never fall when one of their inputs grows. Joining all lowest values therefore gives a true lower bound, and joining all highest values an upper one.
2. **Cut into eight.** A cube of 8 samples is tested first. If its bounds have one sign, all 512 points are settled. If not, it is cut into eight, down to 2 samples. This kind of search is described in [[Lipschitz bounds for distance fields|Background/Lipschitz bounds for distance fields]].
3. **Drop shapes on the way down.** A shape that surely changes no bit in a block leaves the list of that block.
4. **Exact values last.** The signs sit in words of 64 bits, one bit for each point of a row. A few shifts find the cells with a wall, 40 at a time. Only their corners get the true value, from the game's own function.

The bit words also find the places where two walls touch, which the game looks for point by point.

## Results

One thread; each chunk was made in both ways, and the way that went first took turns.

| World | Chunks | Field today | In a band | Ratio | Middle chunk |
|---|---|---|---|---|---|
| Seeds 1 to 10, slowest gain (seed 4) | 1,634 | 16.2 s | 6.0 s | 2.7 | 6.7 to 0.66 ms |
| Seeds 1 to 10, middle gain | | | | 3.8 | |
| Seeds 1 to 10, best gain (seed 8) | 575 | 5.3 s | 0.8 s | 6.5 | 6.3 to 0.56 ms |
| Plain zone 1 | 3,210 | 27.1 s | 10.5 s | 2.6 | 6.4 to 0.77 ms |
| Plain zone 7 | 5,478 | 45.1 s | 18.0 s | 2.5 | 6.7 to 0.93 ms |

No mesh differed, and no settled sign was wrong. Bounds alone settled 74 to 96 percent of the points in blocks. Only 3 to 14 percent ever needed the noise.

The middle chunk gained most, 7 to 11 times. The slowest chunks gained little (95 to 71 ms in seed 2). They hold crack caves, where 25 to 50 shapes meet at each point, and there the shapes cost more than the noise. The third plain zone, 42, was in the plan and was not finished.

## What broke first

- **Dropping far shapes by a rule of thumb changed bits.** The first version dropped a shape that lay 3 blend sizes behind another one, and a second version 2.3. The second changed 140 of 1,584 meshes. The order of a chain of smooth joins matters, and a far shape can nudge a middle one that nudges the near one. The final rule only drops a shape if a surely lower one comes earlier in the list, or if all shapes before a lower one lie two blend sizes above it. Both can be proved.
- **Dropping the air under solid rock changed walls.** With no air shape at all, the game's field falls back to a fixed value of 6 m, so the air has to stay in the list. This showed only in plain zones. Ten seeds of one kind were not enough of a test.
- **One bound of the game is too small.** `Duct::lip` in `caves/duct.rs` promises how fast the distance to a canyon or a hall can change. At the round edge between a wall and a roof the true rate is up to 14 percent higher, because the two slopes add up. For a slope `u` the right factor is `u/2 + sqrt(1 + u²/4)`, not `sqrt(1 + u²)`. 91 of 11,698 ducts broke the promise. The game uses the number to leave out whole chunks, so a wall could be missing. It was not: of 47,158 chunks beside the walls of 16 worlds, none was left out by mistake. The patch has the right factor.

## For the game

The patch is `lab/patches/01-cave-band.patch`, for commit 4dfe215. It adds `caves/field/band.rs` and the function `band_field`, which gives the same as `fill_air` and `split_saddles` in `build_chunk`. The chunk as a whole would take about half the time, computed from the shares above. After it, colors and light are the largest part, since they ask the field at several places for each vertex.

The cave chunks are made on worker threads while the bear walks, so the gain is shorter waits for near walls and less heat, not more frames. Nobody has measured it on the laptop. The command there is `lab/setup.sh`, then `cargo run --release --bin cave_band 1,4,8` in `lab/`.

A newer patch fits the game as of December 27, 2026: `lab/patches/today/1-caves-in-a-band.patch`, see [[Patches for the worlds|Broken Friends/Patches for the worlds]]. It took more than a merge. The rock beds that the game got have floors with a *negative* relief, and the bound had added its size to that of the noise in place of subtracting it. 40 signs in one piece were wrong until a check of each bound against 400 random points of each shape showed it. On today's game the whole cave piece, not only its field, takes about half the time.

## The next step: colors and light

With the field in a band, the colors and the light take about 30 percent of a piece in plain caves and half in the caves of planets. A second experiment (December 28, 2026) asked if a whole piece could then be made in three quarters of its time, with the same bits.

**No, only in about nine tenths.** Each vertex asks the field five to twelve times, and each question went through all shapes over and under the point. Now a table of cubes of 4 m keeps the shapes that can count there. A faster hash for the water cells took the question for damp rock from 0.9 to 0.15 µs. The colors and the light stayed the same bit for bit in ten worlds. But the questions themselves, with their noise, are still most of the work. The pieces of eight worlds took between 0.84 and 1.01 of the time before, 0.88 in the middle. The patch is `lab/patches/today/5-near-shapes.patch`.

## Earlier work

None of the parts is new. Pruning a tree of shapes by its Lipschitz bound, also with smooth joins, was published by Barbier and others in 2025.[1] Matt Keeter describes the same test with one sample for each block, and the older way with intervals.[2] What the experiment adds is the case of the game: a rule that keeps the bits, and noise that is left out by its bound.

## Repeat it

`lab/setup.sh`, then in `lab/`: `cargo run --release --bin cave_band`, `--bin cave_bounds` for the promises of the shapes, and `--bin lost_chunks` for the chunks that are left out. The output is in `lab/results/e1-cave-band.txt` and `e1-bounds.txt`.

## Related pages

- [[Lab]]
- [[Cave shapes in code|Broken Friends/Cave shapes in code]]
- [[Smooth blending of distance fields|Background/Smooth blending of distance fields]]
- [[Fast processor code in Rust|Background/Fast processor code in Rust]]

## Sources

- The runs of December 27, 2026, with rustc 1.100.1 and the release settings of the game.
- [1] Barbier, W.; Sanchez, M.; Paris, A.; and others (2025). ["Lipschitz Pruning: Hierarchical Simplification of Primitive-Based SDFs"](https://diglib.eg.org/handle/10.1111/cgf70057). *Computer Graphics Forum*. Read as an abstract.
- [2] Keeter, Matt (May 14, 2025). ["Gradients are the new intervals"](https://mattkeeter.com/blog/2025-05-14-gradients). Read December 27, 2026.
