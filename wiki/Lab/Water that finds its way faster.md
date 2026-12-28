# Water that finds its way faster

**Water that finds its way faster** is an experiment on how Broken Friends makes its ground (December 28, 2026). After [[Gullies sixteen at a time|Lab/Gullies sixteen at a time]] most of the time went to the steps that find hollows, fill lakes and lead rivers, and one thread did nearly all of it. With better ways to search, those steps take about half the time, and all 40 test worlds stay the same bit for bit. With all patches of the lab a plain zone is made 2.3 to 2.7 times as fast as in the game today, and a seeded one 1.5 to 1.8 times.

## The question

On four threads the steps after the gullies took about 1.3 s of the 1.9 s for a plain zone. A yes needed both:

- The bits of 40 zones stay the same.
- On four threads the steps after the gullies take half the time or less.

## How it works

### Hollows with three queues

The generator fills every closed hollow to its rim, so that rain finds a way out. The usual method is the priority-flood: start at the border and always go on from the lowest cell that was reached. Every cell passes through one ordered queue, and the queue is what costs.

Most cells do not need it. The result for a cell is the larger of its own height and the lowest finished neighbor plus a tiny step. This rule has one solution, whatever the order of the work. So:

- **Uphill, a plain stack.** A cell that lies higher than a finished neighbor keeps its own height. Nothing can change that later.
- **Inside a hollow, a plain line.** Water spreads there from low to high by itself.
- **Only over a rim, the ordered queue.**

None of this is new by itself. Richard Barnes and coauthors described the plain line for hollows in 2014,[1] and a method of 2019 lets known cells climb with no ordered queue.[2] The lab put the two together and checked that the exact bits stay the same, with the tiny step of the game.

The generator does this three times, for hollows inside hollows. The second and third time only the hollows themselves can change, since all other ground already drains. So those runs look at the hollows alone. All three runs together went from 350 ms to 95 ms.

### Lakes that ask a smaller question

For each lake the old code filled a whole window of the map to find the height at which the lake runs over. Most lakes stand well under that height. The new code first asks if water at the wanted level gets out of the window at all, with a plain search that sees only the lake. Lakes are also independent, so threads share them. 240 ms became 30 ms.

### Smaller things

- **Riverbeds** are stamped in bands of 32 rows, one band to a thread, in the same order: 70 ms became 25 ms.
- **Rivers** passed over a million cells eight times to use some thousand wet ones. A list of the wet cells took 60 ms down to 20 ms.
- **The sites of the falls** kept their wet samples in a sorted tree and asked it for every sample nearby. A flat table with a place for each sample is faster and has the same order.
- **Shores** are found once by all threads, and the slow part then sees only them.

## Results

The whole ground of a zone on four threads of a cloud computer at 2.8 GHz, the middle of five turns, in milliseconds. *The game* is the code with no patch, *before* has the patches 01 to 06 of the lab, *after* has this one too.

| Zone | The game | Before | After | Times as fast as the game |
|---|---|---|---|---|
| Plain 1 | 3,599 | 2,293 | 1,558 | 2.3 |
| Plain 2 | 3,302 | 1,924 | 1,219 | 2.7 |
| Plain 5 | 3,258 | 1,899 | 1,212 | 2.7 |
| Plain 7 | 3,199 | 1,881 | 1,232 | 2.6 |
| Seeded 1 | 2,548 | 2,497 | 1,490 | 1.7 |
| Seeded 2 | 3,142 | 2,396 | 1,728 | 1.8 |
| Seeded 5 | 1,294 | 1,262 | 813 | 1.6 |
| Seeded 7 | 1,907 | 1,886 | 1,286 | 1.5 |

On one thread the plain zones went from 9.2 to 9.9 s in the game to 3.3 to 3.9 s with all patches.

The steps after the gullies alone went from about 1.3 s to 0.6 s in plain zones 2, 5 and 7, a little under half. In zone 1, which has the largest falls, they went from 1.7 to 1.0 s. So the second answer is a yes in three of four. The first is a clean yes: 40 zones, 20 plain and 20 seeded, have the same heights, riverbeds, lakes, rivers and falls, on one thread as on four.

## What was learned

- **The first new method was slower.** Climbing with a stack but still filling the hollows through the ordered queue pushed more into the queue than the old way. Counting the pushes showed it: 1.1 million for a million cells. The line for the hollows was the missing half.
- **A proof saved more than a trick.** That the second and third run may skip all dry ground is one sentence of logic, and it removed two thirds of the work.
- **Memory that is never touched costs nothing.** A large table filled with zeros is free until it is used, and one filled with another number is not. Giving zero the meaning of *nothing here* saved some milliseconds in three places.

## For the game

The patch is `lab/patches/07-one-thread-steps.patch`, on top of 01 to 06. It changes no setting and no world, so it can go in as it is. All tests of the game passed with the patches 01 to 07 on the cloud computer: 276 of the generator and 309 of the game's own code.

The newer patches 2, 3 and 6 in `lab/patches/today/` fit the game as of December 27, 2026. The game has got more steps since, so a plain zone is now made 2.3 times and a planet 1.5 times as fast with them: [[Patches for the worlds|Broken Friends/Patches for the worlds]].

The next slowest steps are the gullies again (0.45 s on four threads), the shaping of each fall (0.1 s) and the fitting of the rivers into the ground (0.06 s).

To repeat it: `lab/setup.sh 06`, then in `lab/` `cargo run --release --bin zone_bits > old.txt`, then `lab/setup.sh`, the same into `new.txt`, and compare the two. `--bin time_ground` gives the times.

## Related pages

- [[Lab]]
- [[Gullies sixteen at a time|Lab/Gullies sixteen at a time]]
- [[Rivers that made the mountains|Lab/Rivers that made the mountains]]
- [[How a zone is made|Broken Friends/How a zone is made]]

## Sources

- The runs of December 28, 2026; `lab/results/e7-one-thread-steps.txt`.

1. Barnes, Richard; Lehman, Clarence; Mulla, David (2014). ["Priority-Flood: An Optimal Depression-Filling and Watershed-Labeling Algorithm for Digital Elevation Models"](https://arxiv.org/pdf/1511.04463). *Computers & Geosciences*. 62: 117–127.
2. Wei, Hongqiang; Zhou, Guiyun; Dong, Wenyan (2019). ["A Variant of the Planchon and Darboux Algorithm for Filling Depressions in Raster Digital Elevation Models"](https://mdpi.com/2220-9964/8/4/164). *ISPRS International Journal of Geo-Information*. 8 (4): 164.
