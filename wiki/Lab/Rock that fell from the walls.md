# Rock that fell from the walls

**Rock that fell from the walls** is an experiment on Broken Friends (December 28, 2026). The cliffs of its worlds stand on empty ground: nothing ever fell from them. The lab lets rock break out of every wall, roll as far as its fall carries it, and stay there as blocks, pieces and rubble. The pieces have the shape of measured broken stones. It works in all 40 test worlds, with no more triangles than today's fullest world.

![Two places before and after: on the left the foot of a cliff as the game makes it today, on the right with the fallen rock](before-after.jpg)

The pictures come from a small drawing program of the lab, with the game's own ground, colors and props. The light and the haze of the real game look different.

## The question

The game's plan for its worlds lists what a fresh reviewer missed. The first 5 to 50 m round the bear are often empty, and a pit has a neat edge where a broken lip and a ramp of fallen rock should be. An older list of ideas asks for loose rock under the cliffs. The loose rocks of today lie in clumps of noise, wherever the ground is not too steep. Their shape is drawn at random too, so a world of limestone can have blades of volcanic glass.

## How it works

**How far a rock comes.** People who map the danger of rockfall draw a line from the cliff down to the ground. Rock stops where a line from the foot of the cliff sinks by 22 to 30 degrees, depending on who measured where.[1] The lab starts at the top of the wall and takes 32 degrees. The height of this line over the ground says how much of the fall is left at a place.

One line for each wall would be slow. But the highest line over each cell of a grid follows from its neighbors: it is the highest line of a neighbor, less the sink of one step. It ends where the ground is higher than the line. A few passes over the grid, from all four sides, give the answer for all walls of a world at once. It is the sweeping method for distance maps, with obstacles in the way.

```text
line[cell] = highest ground of the cell, if it is steeper than 55 degrees
twice, from the north-west, north-east, south-west and south-east:
    next = line[neighbor] - 0.625 * distance
    if next > line[cell] and next > ground[cell]:
        line[cell] = next
        fell[cell] = fell[neighbor]        # the top of the wall it came from
        run[cell]  = run[neighbor] + distance, or 0 on steep ground
```

**What lies there.** Most of the rock lies at the foot, and under a high wall more of it lies far out. A slow noise gathers it in fans, as if it came down in chutes. There are three layers: blocks of 1.8 to 5 m under walls of 10 m and more, pieces from 0.5 m, and rubble from 0.1 m that shows only near by, like the pebbles. Their sizes follow the power law of [[broken rock|Background/Cracks, fragments and soft cells]], with many small ones and few large ones. The large ones lie farther out, as on a real slope.

**Their shape.** A cube is halved six times, each time through its middle and more or less across its longest side. The rock of the world then picks the kind: pieces for limestone and granite, slabs for mudstone, columns for basalt, splinters for ice.

| 400 shapes | Faces | Corners | Triangles |
|---|---|---|---|
| Measured stones | 6.6 | 8.9 | |
| Pieces of the lab | 6.5 | 9.1 | 14 |
| The balls and cobbles of today | 80 | 42 | 80 |

![Broken pieces in the first row, splinters in the second and columns of basalt in the third](shapes.jpg)

## Results

| 40 seeded worlds, middle world (highest) | Today | With fallen rock | Yes if |
|---|---|---|---|
| Rocks of 0.5 m and more on 100 square meters, within 15 m of a wall | 0.2 (0.3) | 2.0 (2.5) | 3 times as many, in 30 worlds |
| The same far from walls | 0.2 (0.75) | 0.26 (1.75) | |
| Triangles of the rocks in sight | 44,000 (101,500) | 60,500 (96,900) | up to 1.25 times today's highest |
| Ground covered by rock, in the fullest square of 16 m | 0.07 (0.10) | 0.21 (0.29) | up to 0.30 |
| Time for one piece of land of 160 m | 0.17 to 0.26 ms | 0.45 to 0.48 ms | up to 1.3 times |

**Yes for how it looks and what it costs to draw, no for the time.** At the foot of the walls lie 4.3 to 15.8 times as many rocks as today. The new shapes have so few triangles that three to four times as many rocks cost only about a third more in a middle world. The grid takes 24 to 34 ms for a world, once, when the world is made; the limit was 25. The time to fill a piece of land is nearly twice as long, and in one world of three it was 2.7 times. That is half a thousandth of a second, on another thread than the picture, but it is over the limit, and two to three times as many pebbles take 1.8 times as long too. Fewer small rocks would bring it down.

A plan of one world shows where the rock lies: orange is the ground that it can reach, and the red dots are rocks of 0.5 m and more.

![Plan of 512 m of a world with round hills in terraces: the rocks follow the foot of each wall in fans](plan.jpg)

## What went wrong first

- **The whole valley filled up.** Under a wall of 150 m the line reaches 240 m far. How much of the fall is left is a bad measure for how much rock there is. The distance from the foot of the wall is a good one.
- **It cost too many triangles.** Rubble was drawn as far as the blocks, 320 m. Now it goes with the pebbles, which end at 50 m.
- **Flat pieces looked like holes in the ground,** and pyramids looked like tents. A shape that is too flat or has fewer than six faces is broken again.

## For the game

`lab/land/patches/20-fallen-rock.patch` is for today's game (d218014). It adds `fallen.rs`, the shapes in `stones.rs` and a part in `scatter.rs`.

- **What changes:** the loose rocks of every seeded world. The heights, the water, the caves and the obstacles stay, and the plain worlds keep every bit. The rules of the game for what a rock may cover hold as before: no rock on obstacles, in slot canyons or on the start.
- **What to check there:** the blocks have the same collision as the rocks of today, up to 80 near the bear. A block of 5 m is a climb of its own.
- **Next to it:** the ground itself does not rise at the foot of a wall. A ramp of loose rock would change the heights, and with them the rivers.

The game's own tests for the land, the water, the caves, the props and the audit pass with all three patches of this folder. Nobody has seen it in the running game. To repeat: `lab/land/setup.sh`, then in `lab/land/` `cargo run --release --bin rocks -- 301-340`, `--bin fallen_map -- plan.png 304 -143 284` and `--bin look -- out.png "311,-355,-91,-93,-12,6"`.

## Related pages

- [[Lab]]
- [[Ways over the land|Lab/Ways over the land]]
- [[Cracks, fragments and soft cells|Background/Cracks, fragments and soft cells]]
- [[Rock landforms in nature|Background/Rock landforms in nature]]
- [[New methods for the generator|Broken Friends/New methods for the generator]]

## Sources

1. M. Jaboyedoff and V. Labiouse, "Technical Note: Preliminary estimation of rockfall runout zones", *Natural Hazards and Earth System Sciences* 11, 2011, pages 819 to 828. <https://nhess.copernicus.org/articles/11/819/2011/nhess-11-819-2011.pdf>
- The runs of December 27, 2026, on a cloud computer with one thread each; `lab/results/e30-fallen-rock.txt`.
- `plan/bare-worlds.md`, `plan/inbox.md`, `rust/worldgen/src/scatter.rs` and `stones.rs` in the game repo `nowmichaelclark/brokenfriends` at commit d218014.
