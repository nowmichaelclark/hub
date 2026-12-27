# New methods for the generator

**New methods for the generator** collects ideas from new research in procedural generation that could serve Broken Friends, with a first test where one was possible. It holds what a general page cannot say: whether an idea fits a zone of 2,048 m, the seed rules and an ordinary laptop. The tests were small programs outside the game, run on December 27, 2026 on one thread of a cloud computer. Nothing here is in the game. The methods themselves, with their sources, are on the background pages that each section links.

## Mountains that rivers made

**The idea.** The erosion filter in `erosion_filter.rs` draws gullies along the slope, but they do not form one river system, so the drainage step has to dig and fill afterward. A stream power solver works the other way around. It lets the ground rise and lets the water that really collects at each cell wear it down. Valleys then branch, each valley leads out, and slopes flatten downstream. The method is on [[Landscape evolution solvers|Background/Landscape evolution solvers]].

**Why it fits.** `flow` in `drainage.rs` already gives the three things that the solver needs: the receiver of each cell, the drained area and the order of the cells. The update itself is one line for each cell:

```text
k    = K*dt * (A^0.45 + hill * A^-0.6) / d
z[c] = (z[c] + U*dt + k * z[r]) / (1 + k)
z[c] = at most z[r] + 0.8 * d        (the steepest slope)
```

**The test.** A program of about 100 lines started from soft noise on 64 by 64 cells, ran 24 steps there, doubled the grid, and went on to 1,024 by 1,024 cells of 2 m, which is the grid of the drainage step. The two finest grids got eight steps each.

| Grid | Cell | Steps | Time |
|---|---|---|---|
| 64 | 32 m | 24 | 0.02 s |
| 128 | 16 m | 24 | 0.1 s |
| 256 | 8 m | 24 | 0.4 s |
| 512 | 4 m | 8 | 0.7 s |
| 1,024 | 2 m | 8 | 3.3 s |

The whole run took 4.6 s and gave a range 237 m high that looks like worn mountains. Nearly all the time goes to the drainage (about 0.3 s for each step at the finest grid), and not to the solver. Stopping at 4 m and leaving the last level to the present noise would cost 1.3 s.

![A generated range seen from above, lit from the side: branching valleys and sharp ridges](eroded-range.jpg)

**The numbers.** Measured against [[River network laws|Background/River network laws]], the result had a Hack exponent of 0.51 and an area exponent of 0.52. A second run with no hillslope part, on 512 cells and 60 steps, gave 0.56 and 0.46, close to real rivers, and a slope-area exponent of -0.45, which is the value that was put in. Plain layered noise had 0.24 and 0.81.

**What went wrong first.**

- Without the hillslope part, every cell becomes a channel and the ground looks like crumpled foil. The factor `hill` sets the width of the smallest valleys, and it is the knob that varies most between worlds.
- Water that crosses a flat, filled hollow runs dead straight along a diagonal. Two cheap cures worked: a fixed random weight for each pair of cells when the receiver is chosen, and a filled surface that rises by a random few centimeters.
- With no coarse levels, 60 steps on the full grid still left lakes and untouched noise in the middle.

**Before it goes into the game.** `A^0.45` needs a function of `detmath`, not `powf`. The edge of the zone is the outlet at height 0 in the test, so the ground falls to all four sides, and a real use needs a rule for the edge, such as fixed heights from the present noise. Lakes have no place in a solved landscape, because each hollow is cut open, so they have to be put back on purpose by the uplift map or by holes.

**What to measure.** The time for a zone on the laptop, the world audit over 30 seeds, the share of the ground that the bear can walk on, and Mikey's eye on three values of `hill`.

## Sponge rooms and noise caves that surely connect

**The idea.** A sponge room is a [[gyroid|Background/Gyroids]] now, or a Schwarz P surface, so its holes repeat. A cut random field gives a sponge in which no two holes are alike, and nothing about it needs a grid: a sum of 30 to 60 cosine waves with seeded directions can be read at any point. The open question was always whether one can get through. [[Percolation in random fields|Background/Percolation in random fields]] answers it: above about 16 percent of open space, one system runs through the whole room.

**The test.** Grids of 128 cells on each side, about 14 bumps of the noise across, 12 seeds. The open part joined two opposite sides at 11.0 to 13.6 percent. Two carved mouths, 88 cells apart, joined at a median of 12.4 percent, and the worst seed needed 18.2. Gyroids joined at 3 percent. Other noises on a grid of 160 cells joined at about 11 to 17 percent, with single layers of Perlin noise near the lower end.

**The useful part is the algorithm.** Sorting the cells by value and joining neighbors with union-find gives the exact level at which two chosen places connect in this one room. The sort took 0.11 s and the joining 0.05 s for two million cells. A generator can thus take a wish such as 25 percent open, compute the level that the mouths need, and use the larger of the two. No search for a closed way is needed afterward, and no lane has to be cut by hand.

**What to watch.** The field must be cut finer than its thinnest passage, see the next section. Directions drawn from a narrow cone give sheets or columns instead of a sponge, which are two more kinds of room for one more number.

## What a mesh of 1 m can hold

[[Lipschitz bounds for distance fields|Background/Lipschitz bounds for distance fields]] gives the limit for what can vanish between the points of a grid: 0.87 of the cell size, for a field that grows like a true distance. A test with straight tunnels in 60 random directions agrees.

| Radius of the tunnel, in cells | Share of tunnels that stay open |
|---|---|
| 0.5 or less | 0 of 60 |
| 0.6 | 3 percent |
| 0.7 | 27 percent |
| 0.8 | 93 percent |
| 0.9 or more | all |

So with voxels of 1 m a tunnel or a hole needs a radius of at least 0.9 m, and with the 4 m voxels of the far mesh 3.6 m, or it looks closed in some directions and open in others. This is a possible part of the difference between field and mesh in row S-259 ([[Cave shapes in code|Broken Friends/Cave shapes in code]]). It also gives an exact tolerance for a test: where the field says air by more than 0.87 m times its slope, the grid has at least one air sample within reach. The bumps of the walls make the field steeper than 1, which makes the tolerance larger in proportion.

## Counting ways through a cave

**The idea.** The audit asks whether ways are closed. A second number says how the cave feels: how many loops it has. A cave with none makes the bear walk back the way it came. The count needs no path search. With `V` open cells, `E` open pairs, `F` open squares of four and `C` open blocks of eight, the number of loops is `pieces + islands - (V - E + F - C)`, where the islands are rock that touches no outer wall ([[Persistent homology|Background/Persistent homology]]).

**The test.** A square of tunnels with one diagonal gave one piece and two loops, as it should. A random cave of 40 cells on each side gave 21 pieces and 68 loops, the same as the program GUDHI. A block of seven million cells took 0.35 s in Python. Small holes in thin walls count too, so the count should run on the 4 m field or after small features are removed.

**Lakes in the same way.** The depth of a hollow below its spill point is its persistence. The first step of `partial_fill_basins`, which fills every hollow that is less deep than `shallow_basin_m`, is therefore already the best possible removal of small features by filling alone. Filling by half and carving the pass by half would change the ground only half as much.

## Related pages

- [[How a zone is made|Broken Friends/How a zone is made]]
- [[Findings for the game's sessions|Broken Friends/Findings for the game's sessions]]
- [[What to read for each job|Broken Friends/What to read for each job]]

## Sources

The tests of December 27, 2026, described above; `rust/worldgen/src/caves/field.rs`, `rust/worldgen/src/caves/forms.rs`, `rust/worldgen/src/drainage.rs`, `rust/worldgen/src/erosion_filter.rs` and `rust/worldgen/src/highlands.rs` in the game repo `nowmichaelclark/brokenfriends` at commit 4dfe215.
