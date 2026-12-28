# Gullies sixteen at a time

**Gullies sixteen at a time** is an experiment on the ground of Broken Friends (December 27, 2026). The game calculates the gullies of a zone one point after another, 4.2 million times. The experiment calculates sixteen neighbors at once and gets the same bits. The gullies took 30 percent of the time, and the whole ground of a plain zone about half on one thread and two thirds on four.

## The question

On one thread a plain zone took 7.8 to 8.8 s to make. The erosion filter took about 4 s of that and the noise under it 1.5 to 2 s. The question had two parts, each with a yes that was fixed beforehand:

- **A, the same bits:** 1.5 times as fast or more.
- **B, other bits:** 3 times as fast or more, with no height more than 5 cm off.

The plan for A was to keep the random cells of the noise from one point to the next, and for B to calculate the wide layers on a coarse grid. Both changed when a simpler way won: do all the same steps, but on sixteen points in step.

## How it works

The filter in `erosion_filter.rs` already did four of its waves at once. The waves of one point are of different number, about 7 of 16 cells, so much of the work was sorting and leftovers. The new code turns this around. Each step is a loop over sixteen neighbors in a row of the map, with no branch, and the compiler turns the loop into vector instructions ([[Fast processor code in Rust|Background/Fast processor code in Rust]]).

A vector instruction rounds each number just as the single one does. So a wider register changes no bit, and the program may ask the processor whether it has AVX2 and use it. The world stays the same with and without it.

## Results

One thread, best of three, plain zones 1, 7 and 42:

| Way | Bits | Times as fast | The most off |
|---|---|---|---|
| Sixteen at once | same | 1.9 | 0 |
| Sixteen at once with AVX2 | same | 3.3 to 3.7 | 0 |
| Waves in 32 bits | other | 2.9 to 3.2 | 0.04 mm |
| Waves in 32 bits with AVX2 | other | 5.4 to 6.1 | 0.04 mm |

Both parts are a yes. The way with the same bits is the one to take, because it moves no world.

The noise under the gullies was done in the same way. There the cells are at least 87 points wide, so sixteen neighbors nearly always share one cell and its four random directions. The whole of `generate`, with the same bits in each of 12 comparisons:

| Zones 1, 2 and 5 | One thread, before and after | Four threads, before and after |
|---|---|---|
| Plain | 7.8 to 8.8 s, then 4.5 to 4.6 s | 3.3 to 3.6 s, then 2.1 to 2.6 s |
| Seeded, seed 2 | 7.7 s, then 5.9 s | 3.2 s, then 2.6 s |
| Seeded, seeds 1 and 5 (landforms) | 5.7 and 2.5 s, no gain | 3.1 and 1.8 s, then 2.9 and 1.5 s |

A seeded world with a landform, such as dunes or karst, uses a base and gullies of its own, so it gains little.

## What was learned

- **Eight lanes were half as fast as sixteen.** Eight numbers of 32 bits fill one AVX2 register, so eight looked right. But the compiler unrolls a loop that short before it looks for vectors, and then finds few. With eight lanes AVX2 gained 6 percent, with sixteen it doubled the speed, and 32 were no better. A look at the machine code showed it: 320 single-number instructions against 390 vector ones.
- **The guess about the time was wrong.** Making the cells once was the first plan. The waves cost far more than the cells.
- **On four threads other steps weigh more.** The search for basins and rivers runs on one thread and takes 0.5 to 0.8 s, and the shaping of falls and lakes about 1 s. They are the next to look at.

## For the game

The patch is `lab/patches/03-sixteen-at-once.patch`, on top of 01 and 02. It adds `erosion_filter/lanes.rs` and `noise/lanes.rs` and changes two calls in `highlands.rs`. The old functions stay for single points. The file with the filter keeps its MPL-2.0 license. For the game as of December 27, 2026, take `lab/patches/today/2-sixteen-at-once.patch`, as [[Patches for the worlds|Broken Friends/Patches for the worlds]] says.

Other parts of the generator call the same noise 182 times. Wherever a call fills a row of a map, `fbm_wide` can take its place.

On the laptop: `lab/setup.sh`, then in `lab/` `cargo run --release --bin gullies` and `--bin time_ground`. Intel Core processors have AVX2 since the Haswell generation of 2013, and the code also runs without it.

## Related pages

- [[Lab]]
- [[Erosion-like noise|Background/Erosion-like noise]]
- [[Noise for terrain and placement|Background/Noise for terrain and placement]]
- [[How a zone is made|Broken Friends/How a zone is made]]

## Sources

- The runs of December 27, 2026, with rustc 1.100.1 and the release settings of the game; `lab/results/e3-gullies.txt`.
