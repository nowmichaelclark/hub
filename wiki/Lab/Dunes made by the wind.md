# Dunes made by the wind

**Dunes made by the wind** is an experiment on the sand of Broken Friends (December 27, 2026). The game draws its dunes from a formula. The experiment let grains of sand and a wind make them, as in nature, and asked whether that gives better dunes for the price. It does not at the size that the game needs. A look at the pictures found something else: the dunes of today end in blocks and have a seam every 8 m. A patch takes away the blocks and most of the seams, by letting the sand slide until it lies as sand does.

## The question

`dunes.rs` puts one ridge behind the other, bends each crest with noise and gives it a soft side and a steep side. In the model of B. T. Werner from 1995 nobody draws a dune. The wind lifts thin slabs of sand, carries them a few cells and drops them, and slabs slide where they lie too steep ([[Sand dunes and ripples|Background/Sand dunes and ripples]]).

The yes was fixed beforehand: the same bits on repeated runs, one side of the dunes at the angle at which sand slides, crests that branch or end, no slope over that angle, and at most a tenth of the time of making the world.

## How it works

The sand moves in whole numbers, so chance and time give the same dunes on every computer. A slab is a third as high as a cell is wide. One round tries as many slabs as there are cells:

1. Pick a cell. If it has sand and no dune shelters it, take a slab.
2. Carry the slab five cells down the wind. It stays with a chance of 6 in 10 on sand and 4 in 10 on bare ground, and always behind a dune. Otherwise it flies five cells more.
3. Where a cell stands more than two slabs over its neighbor, or three over a corner, slabs slide down.

A field of 320 by 320 cells with 3.5 slabs in each cell blew for 90 rounds. The edges wrap, so the field can repeat. Its high dunes are then scaled to the height that the world asks for.

## Results

Six seeded worlds with dunes (30, 85, 141, 200, 259 and 298), on the ground of the game, one thread. Both ways use the first cure of the edges, the strip described below.

| | Formula | Wind |
|---|---|---|
| Time | 0.14 to 0.18 s | 0.59 to 0.77 s |
| Share of the time to make the ground, 6.6 to 7.6 s | 2 percent | 8 to 10 percent |
| Same bits twice | yes | yes |
| Slope of the side that faces the wind, middle value | 0.21 to 0.28 | 0.23 to 0.27 |
| Slope of the side behind the crest, middle value | 0.43 to 0.50 | 0.25 to 0.28 |
| Sand steeper than 40 degrees | 0.1 to 0.8 percent | 0.1 percent or less, at worst 55 degrees |

**No.** The time, the bits and the crests that branch are fine. A little sand lies too steep, mostly where a dune meets a hillside. The real fault is another one: the two sides of a dune came out nearly equally steep, and one steep side is what makes a dune look like a dune. The dunes of the game are 6 to 9 m high, which is about 10 to 12 slabs. A shape that small is a heap. After longer winds or with more sand the model does make clear crests and steep sides, 20 slabs high and more, but these would stand 13 m high with cells of 2 m, or take cells half as wide and at least four times the work.

![The same plain from above with dunes from the formula, long and clean, and with dunes made by the wind, short and lumpy](dunes-two-ways.jpg)

The formula stays. The wind is worth another look only for a world of large dunes, 15 m and higher.

## What went wrong first

The first version let the wind blow over the real ground of the zone, with its slopes, its lakes and its cave mouths. That took 9 to 10 s, more than making the ground itself. Sand piled up against every place where none may lie, in walls up to 20 m high. A field without edges that is only read at each place cured both.

## Side find: dunes that end in blocks

Close up, some dunes of today end in a square block, and others have straight creases across them.

![Dunes from above in pairs, today and with the first cure: square ends and creases today, rounded ends with the cure](dune-ends.jpg)

- **The creases** come from the slope of the ground under the dune. The game reads it once for each cell of 8 m, so it jumps at every border. The patch reads it smoothly between the middles of the cells, as the height of the ground already is. A faint line can still be seen where the ground is far from flat.
- **The blocks** come from the map that says where sand may lie, which has one number for each cell of 8 m. Near a mouth, a thin roof or a slope it can fall from full to nothing within one cell, and a dune 5 m high ends in 8 m. A lone cell with sand becomes a small pyramid.

### Three ways to end a dune

The first cure thinned the sand out in a strip along every border. It worked, but it took away about half of the sand area. So a second test asked for more, again with the yes written down first: at least 85 percent of today's sand area in each world, at most 1 percent of the sand over 40 degrees, dunes as high as with the strip, and at most a quarter more time.

The idea is to let the sand slide. No point with sand may stand higher than its neighbor plus 0.65 m for each meter between them, about 33 degrees. Two passes over the height map do this, one there and one back, as in a distance transform. The ground itself does not move, so sand can lie at the brink of a hole.

| 14 worlds | Sand area left, least, middle and most | Sand over 40 degrees, middle and most | In the pictures |
|---|---|---|---|
| Today | 100 percent | 4.8 and 7.3 percent | blocks, pyramids, creases |
| A strip without sand | 35, 54 and 69 | 0.3 and 1.2 | clean, but bare |
| Sliding | 95, 98 and 99 | 0.3 and 0.7 | pyramids stay, with softer sides |
| Lone cells out, then sliding | 55, 75 and 86 | under 0.1 | clean |

![The same two places in world 85 three times: today with a pyramid and a block at the end of a dune, with the strip where these and much sand are gone, and with sliding where the dune ends in a round slope](dune-ends-three.jpg)

**Sliding alone passes every number and fails the eye.** The pyramids are still there. The last way first takes out lone cells and thin necks: the map shrinks by one cell and grows again by one, so only what is two cells wide or more comes back. Then the sand slides. This looks right, but it misses the 85 percent. Part of what is lost are the pyramids themselves. It is the better cure all the same, with less steep sand and more sand than the strip in every world, so it is now the patch.

## For the game

- `lab/patches/12-dune-ends.patch` is the cure. It adds about 110 lines to `dunes.rs`, takes about 0.04 s longer than the strip, and moves the ground of every world with dunes, so the stored fingerprints of such worlds change. Six of the first 420 seeds have dunes.
- `lab/patches/13-dunes-by-wind.patch` adds the wind as `sand.rs`, switched off, only so that the test can be repeated.

Neither was seen in the running game. To repeat: `lab/setup.sh`, then in `lab/` `cargo run --release --bin self_dunes -- 30,85`. For the dunes of today, `lab/setup.sh 11` and `--bin dune_ends`.

## Related pages

- [[Lab]]
- [[Sand dunes and ripples|Background/Sand dunes and ripples]]
- [[New methods for the generator|Broken Friends/New methods for the generator]]
- [[How a zone is made|Broken Friends/How a zone is made]]

## Sources

- The runs of December 27, 2026, on a cloud computer with one thread; `lab/results/e13-dunes.txt` and `e16-dune-ends.txt`.
- `rust/worldgen/src/dunes.rs` of the game at commit 4dfe215.
