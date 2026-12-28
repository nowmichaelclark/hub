# New methods for the generator

**New methods for the generator** collects ideas from new research in procedural generation that could serve Broken Friends, with a first test where one was possible. It holds what a general page cannot say: whether an idea fits a zone of 2,048 m, the seed rules and an ordinary laptop. The tests were small programs outside the game, run on December 27, 2026 on one thread of a cloud computer. Nothing here is in the game. Where the [[lab|Lab]] has since tried an idea on the game's own code, a paragraph says what came of it. The methods themselves, with their sources, are on the background pages that each section links.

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

**In the lab.** On the real sponge rooms and doors of 26 worlds, a level found in this way joined every door in 156 of 156 tries. The rooms could hold about 70 percent rock and still join them, and today they hold 22 percent: [[Sponge rooms that join themselves|Lab/Sponge rooms that join themselves]]. Rooms with twice the rock were then made in the game's own field. The doors held, but the bear sees fewer holes and not more, so smaller cells are the thing to try.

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

**In the lab.** On real caves the count is a weaker check than hoped. The loops equal those of the plan in 88 percent of caves without pillars, and it noticed 84 percent of damage done on purpose. It is the only check that sees an unplanned hole. For closed ways a flood from the mouths is better: [[Rooms that no one can reach|Lab/Rooms that no one can reach]].

**Lakes in the same way.** The depth of a hollow below its spill point is its persistence. The first step of `partial_fill_basins`, which fills every hollow that is less deep than `shallow_basin_m`, is therefore already the best possible removal of small features by filling alone. Filling by half and carving the pass by half would change the ground only half as much.

## An even scatter with no bald patches

**The idea.** `chunk_instances` in `scatter.rs` looks at every cell of a grid and keeps it if a random roll, `chance_roll`, is below the chance for that ground. Independent rolls make clumps and bald patches that nobody asked for, on top of the clumps that the noise adds on purpose. A small table of ranks fixes this ([[Blue noise and hyperuniformity|Background/Blue noise and hyperuniformity]]): the roll of a cell is read from a tile of 64 by 64 numbers, shifted by the seed, and not from the hash. For every chance, the kept cells are then spread evenly.

**The test.** A grid of 128 by 128 cells, each kept cell with a random place inside it. The table gives the spread of the count in windows that hold 64 props on average, and how strong the long waves are in the pattern, where 1 is pure chance and 0 is a grid.

| Share kept | Roll from the hash | Roll from the tile |
|---|---|---|
| 5 percent | 13 percent, 1.19 | 4 percent, 0.05 |
| 25 percent | 11 percent, 0.69 | 3 percent, 0.02 |
| 50 percent | 9 percent, 0.50 | 3 percent, 0.01 |

![Two scatters with the same number of points: clumps and bald patches on the left, even spacing on the right](even-scatter.jpg)

**Three things that come with it.**

- **Changing chance:** with a chance that varies over the ground between about 1 and 49 percent, the count in blocks of 16 by 16 cells missed the wanted number by 3.3 percent and not 10.4, and the total by 0.2 percent and not 1.0, on average over 200 seeds. The number of props in a zone becomes nearly fixed, which helps the budget.
- **Several kinds:** any band of the ranks is even too. Cells with ranks from 0 to 0.1 can be shrubs and those from 0.1 to 0.2 rocks. Each kind is evenly spread, and no two share a cell. This needs one shared grid, and today each class has its own cell size and seed.
- **Cost:** one table lookup in place of one hash. The table is 4,096 numbers of two bytes and took 0.2 s to make in Python, once, ahead of time.

A short formula does nearly as well with no table: the fractional part of `0.7548776662 * gx + 0.5698402910 * gz`. It shows faint slanting rows at some densities. Whole-number arithmetic on 32 bits makes it exact on every computer.

**What to measure.** Pictures of the same zone before and after, and the number of props over 30 seeds. The tile repeats every 64 cells. Look for that from a high place. The lab has since put it into the game's own scatter as a patch: [[Stones that lie evenly|Lab/Stones that lie evenly]].

## Dunes that make themselves

**The idea.** `dunes.rs` draws ridges from a formula and bends their crests with noise. Werner's model of 1995 lets them form: slabs of sand are lifted, carried five cells and dropped, and slide if they lie too steep ([[Sand dunes and ripples|Background/Sand dunes and ripples]]). Crescents with horns, ridges that join, and bare ground between them come out without being asked for.

**The test.** 256 by 256 cells, wrapped at the edges, wind from the left. A slab is one third as high as a cell is wide. One round tries as many slabs as there are cells.

| Sand, in slabs per cell | Rounds | Time | Highest dune | Bare ground |
|---|---|---|---|---|
| 3 | 100 | 1.8 s | 17 slabs | 48 percent |
| 3 | 200 | 2.7 s | 22 slabs | 59 percent |
| 3 | 400 | 5.0 s | 29 slabs | 67 percent |
| 10 | 400 | 6.5 s | 39 slabs | 23 percent |

![Simulated dunes after 200 rounds: a net of crescents with little sand on the left, cross ridges with much sand on the right](dunes-by-slabs.jpg)

With cells of 2 m the tile is 512 m wide, about the size of the plain of a dune world, and the highest dunes are 11 to 26 m. The heights and the random numbers are whole numbers, and the few fractions are single comparisons, so the result is the same on Linux and Windows.

**What went wrong first.** A newer version for graphics cards moves shares of sand and no slabs, with no random part. A quick copy of it gave only small, straight ripples from an even start, because nothing breaks the symmetry. The old model with chance is slower and better here. The slides look at four neighbors, so the crests have corners in the picture; eight neighbors and a light smoothing would round them.

**In the lab.** On the plains of six real worlds this idea lost. Dunes of 6 to 9 m are only 10 to 12 slabs high, and at that size the model makes heaps with two nearly equal sides. The formula looks better and takes a quarter of the time. The model stays an option for dunes of 15 m and more: [[Dunes made by the wind|Lab/Dunes made by the wind]]. What follows was written before that test.

**Before it goes into the game.** The run takes seconds, which is long for the building of a zone. Two ways out: compute one tile for each world in the background and lay it over the plain with a fade at the rim, or ship a few tiles of ranks made ahead of time and turn them to the wind of the world.

## Plants in bands, spots and mazes

**The idea.** The clumps of shrubs and reeds come from gradient noise. In a dry world, plants arrange themselves by the water: spots where it is driest, a maze where it is wetter, and bands across any gentle slope ([[Self-organized ground patterns|Background/Self-organized ground patterns]]).

**The test.** The two equations from that page on 128 by 128 cells across 300 units of length, 8,000 steps, 4 s in Python for each picture. All four have the same death rate of 0.45, and water that also spreads to all sides with `d = 500`.

![Four computed plant covers: a maze, dense spots, sparse spots, and wavy bands across the slope](plant-patterns.jpg)

From the left: rain 2.6, 1.8 and 1.0 on flat ground, then rain 1.4 with a runoff of 180 to one side. The spacing was 15 to 27 units of length, and one unit is about 0.5 to 2 m for grass. The last picture is a sign of a slope that a player can read from far away.

**In the lab.** The plan of the game asks for rings and bands on some living worlds. A formula at each place follows the slope, which a tile cannot, and it is ready as a patch: [[Plants in rings and bands|Lab/Plants in rings and bands]].

**How to use it.** As a stored tile that sets the chance in `scatter.rs` and the color of the ground, on dry worlds with long gentle slopes. The bands need the direction of the slope, so for ground that turns, [[phasor noise|Background/Noise from waves and impulses]] is the better tool: stripes from a formula, with the angle taken from the smoothed ground.

## Spots, stripes and mazes for skin and crust

**The test.** The Gray-Scott model in Rust ([[Reaction-diffusion patterns|Background/Reaction-diffusion patterns]]), 256 by 256 cells, 10,000 steps: 1.1 s on one thread, and 0.3 s for 128 by 128. The speeds were 0.16 and 0.08 in units of cells, and the start was a scatter of small squares.

![Six patterns from one program: maze, dots, dividing dots, worms, holes and branching ridges](spots-and-stripes.jpg)

| Picture | F | k | Spacing in cells |
|---|---|---|---|
| Maze | 0.037 | 0.060 | 11.6 |
| Dots | 0.030 | 0.062 | 11.6 |
| Dots that divide, never at rest | 0.025 | 0.060 | 12.2 |
| Worms | 0.046 | 0.063 | 11.6 |
| Holes | 0.039 | 0.058 | 12.2 |
| Branching ridges | 0.029 | 0.057 | 12.2 |

**How to use it.** One tile of 128 cells holds about eleven spacings and wraps at its edges. It can be a crust on the rock of a mineral world, lichen, coral, or the fabric of a friend in a new coat. Two tiles crossed at different sizes hide the repeat.

## A floor of one stone that never repeats

**The idea.** The floors of the giants could be laid from a single strange stone, the spectre, that fits only in ways that never repeat ([[Aperiodic tilings|Background/Aperiodic tilings]]). A player who looks for the pattern will not find one, and that is a fact about the shape and not a trick.

**The test.** Four levels of the rule gave 4,401 stones in twelve directions. Every inner side of a stone was shared by exactly two, so there is no gap and no overlap. The numbers after each level are 9, 71, 559 and 4,401.

![A floor of spectre stones in beige and brown, each stone turned in one of twelve ways](spectre-floor.jpg)

The rule has nine kinds of cluster. Each is made of eight smaller ones, set at places 1 to 8, except Gamma, which leaves place 3 empty:

```text
Gamma  = Pi  Delta -     Theta Sigma Xi  Phi    Gamma
Delta  = Xi  Delta Xi    Phi   Sigma Pi  Phi    Gamma
Theta  = Psi Delta Pi    Phi   Sigma Pi  Phi    Gamma
Lambda = Psi Delta Xi    Phi   Sigma Pi  Phi    Gamma
Xi     = Psi Delta Pi    Phi   Sigma Psi Phi    Gamma
Pi     = Psi Delta Xi    Phi   Sigma Psi Phi    Gamma
Sigma  = Xi  Delta Xi    Phi   Sigma Pi  Lambda Gamma
Phi    = Psi Delta Psi   Phi   Sigma Pi  Phi    Gamma
Psi    = Psi Delta Psi   Phi   Sigma Psi Phi    Gamma
```

At the lowest level each kind is one stone, and Gamma is two: the second is turned by 30 degrees and moved to corner 9. The marked corners `q1..q4` of a stone are its corners 4, 6, 8 and 12, in the list on the page above. Place 1 has no turn. From each place to the next, the cluster turns by 60, 0, 60, 60, 0, 60 and -120 degrees, and is moved so that its corner `q2, q1, q2, q2, q1, q2, q4` lands on corner `q4, q3, q4, q4, q3, q4, q4` of the one before. Then everything is mirrored from left to right, and the new marked corners are `q3` of place 7, `q2` of place 6, `q3` of place 4 and `q2` of place 1. The inventors' own program works in the same way and is under the BSD license.

**What it costs.** One mesh of 14 sides, drawn many times, with twelve turns. The bear walks on a flat box, so the shape needs no collision.

## Dust that swirls and never bunches up

**The idea.** Smog, dust and spores can follow [[divergence-free noise|Background/Divergence-free noise]], which has eddies but no drains. Following two crossed fields and correcting the place after each step keeps every mote on its own path, which is usually a closed loop.

**The test.** 2,000 motes followed the same flow for the same time. The drift is the change of the two fields along the path, which should be zero, where 1 is their normal spread.

| Steps | Correction | Drift |
|---|---|---|
| 512 plain steps | None | 0.47 |
| 512 plain steps | One for each step | below 0.0001 |
| 64 Runge-Kutta steps | None | 0.07 |
| 64 Runge-Kutta steps | One for each step | 0.0001 |

The correction also keeps the motes evenly spread. Without it, 512 plain steps thinned them out to 0.4 of their density in some places and bunched them up to 6 times in others (the range from the 5th to the 95th percent). With it, the density stayed between 0.95 and 1.05, and the median mote ended 0.02 units from its true place. So plain steps with a correction are enough, and they are the cheapest to write in a particle shader. With the height above the ground as one of the two fields, a mist keeps its height over every hill.

## Trails worn by those who lived here

**The idea.** Give a world a few places, such as a spring, a cave mouth and a ruin, and let imagined walkers go between them on the way of least effort. Ground that was walked on is easier for the next walker, so the ways join into a few clear trails ([[Paths and trails on terrain|Background/Paths and trails on terrain]]). Trails guide the player without a marker and make a world look lived in.

**The test.** 512 by 512 cells of 4 m from the erosion test above, 9 places, all 36 pairs, a measured formula for the effort of walking, and links to 16 neighbors.

![The same land with separate ways on the left and joined trails after four rounds on the right](worn-trails.jpg)

| | First round | Fourth round |
|---|---|---|
| Cells with a trail | 8,396 | 6,366 |

One search took 0.08 to 0.15 s, and all four rounds 4.5 s with a thread for each place. On steep land the ways kept to the ridges and valley floors by themselves.

**What went wrong first.** Links to cells farther away give smoother ways, and the first version found one with 35 percent less effort. It was wrong: the long links leaped over gullies, because only the heights at both ends were read. With the height read at every cell on the way, 8 neighbors cost 5 to 6 percent more effort than 80 on soft ground and 12 to 17 percent more on steep ground. 16 cost 1 to 4 percent more, and 32 mostly less than 1. On one route near the steepest slope that was allowed, 16 neighbors missed the good way and found one with 67 percent more effort. So 16 are enough on gentle land, and 32 are safer on steep land.

**How to use it.** The count of walks in each cell becomes bare ground, fewer plants and small stones at the edge. On the 8 m grid the four rounds took 0.9 s. The search also gives a second opinion for the audit: with the limits of the bear in place of the human formula, it says which places can be reached on foot and how hard the way is.

**In the lab.** One search from all places at once does the work of the four rounds in about a twentieth of their time. The ways can not all be walked, as no world of 40 has all its places on foot, and the bear often started on a small shelf: [[Ways over the land|Lab/Ways over the land]].

## Plants that grew up together

**The idea.** A stand in which each plant found its own place has gaps, thickets and seedlings where they belong ([[Plant communities by program|Background/Plant communities by program]]). The scatter chooses each prop alone.

**The test.** Three kinds of plant on a square of 128 m that wraps at its edges, 200 years, one step for each year: a tree that shades the rest, a bush, and an herb with many seeds.

![A stand grown for 200 years on the left, and its plants moved to random places on the right](grown-plants.jpg)

The run took 0.8 s and ended with 885 trees, 989 bushes and 1,765 herbs. Both pictures show a corner of 64 by 64 m. On the right, all plants of the square were moved to random places. On the left the trees keep their distance: only 0.3 to 0.4 times as many neighbors stand within 2 m as chance would give. Bushes have three to four times as many bush neighbors as chance would give, at 1 to 4 m, and fill the clearings.

**How to use it.** Make a few such squares for each kind of world ahead of time, with crystals, coral or stuffed trees in the roles of the three plants. At a place in the zone, keep the plant if the ground suits it. No simulation runs in the game.

## Landform shares in the audit

**The idea.** Count which share of a zone is ridge, spur, slope, hollow, valley and so on, from the lines of sight in eight directions ([[Measuring terrain realism|Background/Measuring terrain realism]]). Ten numbers then say what kind of land it is, and two versions of the generator can be compared.

**The test.** A real map of the Appalachian Mountains with cells of about 74 by 93 m, which comes with the program Matplotlib, against generated land. The number is the share of the land that would have to change its form, with a look-out distance of 5 cells and a threshold of 1 degree.

| Land | Distance from the real map |
|---|---|
| Each quarter of the real map against the other three | 3, 8, 9 and 13 percent |
| Stream power erosion, four settings | 7 to 9 percent |
| Layered noise, Hurst exponent 0.5 (rough) | 17 to 18 percent |
| Layered noise, Hurst exponent 0.8 | 8 percent |
| Layered noise, Hurst exponent 1.0 | 13 to 15 percent |
| Layered noise, Hurst exponent 1.2 | 23 to 24 percent |
| Layered noise, Hurst exponent 1.5 (smooth) | 34 to 37 percent |

The Hurst exponent `H` says how fast the layers weaken: each layer of twice the frequency has `2^-H` times the height, so 0.8 is a gain of 0.57. The count took 0.17 s in Python for 512 by 512 cells.

**What it means.** The erosion lands in the range of real mountains with all four settings, and noise only in a narrow band, with a gain from 0.54 to 0.62 for each layer. Noise in that band still has no rivers, so the shares must be used together with the Hack exponent from the first section. One real map is a small base. Maps of other mountains would show how wide the range really is.

**In the lab.** The count tells the game's 25 kinds of land apart better than the seven numbers of `measure.rs` do, but it misses most planted faults. A direct test for each fault does better: [[Counting landforms|Lab/Counting landforms]].

## A generator that tunes itself

**The idea.** Say what a world should measure, and let a program search the settings ([[Fitting a generator to examples|Background/Fitting a generator to examples]]).

**The test.** Noise with four knobs (roughness, share of ridged noise, bending and height) was fitted to the landform shares and slopes of the real map above. Eight rounds of 48 worlds, each with a new seed, took 9 s on four cores in Python. On a fresh seed the shares were off by 5 percent and the middle slope was right to two digits. This is within the spread of the quarters of the real map. The steepest slopes came out too steep, 0.55 and not 0.46.

**How to use it.** The audit already produces numbers for each world. A small program outside the game could fit the knobs of a world type to wishes such as 60 percent of the ground walkable, three ways through each cave and no more than two lakes. This would take the slowest part of tuning off Mikey, who then only judges the last few.

## Stones that broke like real ones

**The idea.** Measured stones have on average 6.6 faces and 8.9 corners, close to a cube. Halving a block again and again gives nearly the same ([[Cracks, fragments and soft cells|Background/Cracks, fragments and soft cells]]). The block and shard shapes of `stones.rs` could come from this one rule, with a knob from stocky to splintery.

**The test.** One block, cut nine times, about 500 pieces, 0.4 s in Python for all.

| Direction of the cuts | Faces | Corners | Shortest to longest spread of the corners |
|---|---|---|---|
| Random | 6.4 | 8.7 | 0.27 |
| Partly across the longest side | 6.4 | 8.7 | 0.35 |
| Mostly across the longest side | 6.2 | 8.4 | 0.52 |

![Twenty-one broken stones with flat faces, some stocky and some like splinters](broken-stones.jpg)

A convex piece with 8.7 corners has about 13 triangles, far below the present limit of 80. The rest could go into a small bevel along the edges, which catches the light. Pieces of one block also fit together, so a boulder that has split in place, or a wall with its fallen stones in front of it, comes for free.

**In the lab.** The game's worlds now have a patch that lays such pieces at the foot of each wall: [[Rock that fell from the walls|Lab/Rock that fell from the walls]].

## Soft floors and walls

**The idea.** A soft cell has no sharp corner, or as few as geometry allows. Bent in this way, a plain grid of tiles looks sewn and stuffed, which is the world of these friends.

![A square grid and a brick wall with bent edges, like scales and like quilted cloth](soft-floor.jpg)

Each picture uses one tile shape, and the bend is one number for the strength. It costs nothing at run time, because the tile is a fixed mesh or a picture. For caves, the paper of 2026 says that soft cells are building blocks of the gyroid and of Schwarz P, the two sponge surfaces already in the game, and that a continuous family links the Schwarz cells to Kelvin's foam cell. A cave that passes from separate rooms to a Schwarz sponge with one slider may be possible. The paper gives the cells on that way by their directions at the corners and has no ready formula.

## Sponge rooms have a street map

**The idea.** The open side of a gyroid is not a tangle that has to be searched. It is a net of rooms with known places, in which every room has three doors, and a straight way leads through each door ([[Gyroids|Background/Gyroids]]). In Schwarz P each room has six. So the ways through a sponge room can be written down from its shift and cell size alone.

**The test.** With the pattern `sin x cos y + sin y cos z + sin z cos x`, the value is highest, 1.5, at eight places in each period. The nearest neighbors of each are three others, 0.354 of a cell away, and the value along the straight line between them never falls below 1.414. This is the level at which the comment in `forms.rs` says that the network breaks up, and it is the square root of 2: the doors close.

| Rock in the room | Free radius along the whole way, gyroid |
|---|---|
| 22 percent (level 0.85 in the game) | 0.30 of a cell |
| 30 percent (level 0.62) | 0.28 |
| 50 percent (level 0) | 0.22 |
| 60 percent | 0.19 |
| 76 percent | 0.14 |

**What it means.** Sponge rooms in the game have cells of 19 to 30 m and levels of 0.62 to 0.85. A ball of 5 to 9 m radius rolls along every straight way of the gyroid, so the bear needs no lane cut through it. Each tunnel only has to be joined to the nearest room of the net, and the rest of the way is there. The net also gives a place for each prop and light, a number for each room in the audit and a graph for a guide.

**How to use it.** Air in the game is where the pattern is below the level, so its rooms are at these places, in units of an eighth of a cell, and one cell farther in each direction: `(-1,-1,-1), (-1,-7,-3), (-3,-1,-7), (-3,-7,-5), (-5,-3,-7), (-5,-5,-5), (-7,-3,-1), (-7,-5,-3)`. The three doors of a room lead to the rooms at the distance 0.354 of a cell. About a third of the rooms mix in Schwarz P by a half or more. For these the ways of Schwarz P are the open ones: rooms at the middle of each cell, `(4,4,4)`, with six doors along the axes. On them the pattern stayed at or below -0.16 in the test, far from the rock.

**In the lab.** In real rooms, with the bend and the rough walls, 4,030 of 4,042 such ways were open for a ball of 1 m, and the other 12 were closed by other rock. Tunnels that pass through the rim of a sponge still need their lane. From each door a short lane to the nearest room is enough: [[Sponge rooms that join themselves|Lab/Sponge rooms that join themselves]].

**What to watch.** `Sponge::dist` bends the pattern by up to a few meters with two noises and stretches it upward by 1/0.85, so each place has to be moved back through the same bend. The bend is slow, so a few steps of "guess, bend, correct" find it. The lab uses twelve. The bumps on the walls take a little of the free radius.

## Dripstone by two laws

**The idea.** Two short laws give the shape of every stalactite and stalagmite. A form on the roof has a length that goes with its radius to the power of 4/3. One on the floor follows a law found in 2025: the slope of its side at the part `x` of its width has the cosine `da * (1 - x * x)`. The one number `da` makes a cone, a column or a flat top ([[Caves in nature|Background/Caves in nature]]).

**In the lab.** The game's caves in soluble rock and ice now have a patch that grows both along the cracks of the rock, where water would drip: [[Dripstone along the cracks|Lab/Dripstone along the cracks]].

## How wide is the narrowest spot

**The idea.** The audit asks whether the bear can get from one mouth to the other. A sharper question is how big a bear could. On the grid the answer is exact for a ball, to within about half a cell, and needs no search with trial sizes. Take the distance to the nearest rock in each open cell, join cells from the widest down to the narrowest, and stop when both mouths are in one group. The value at that moment is the radius of the narrowest spot on the best way. A tree built from the same order also gives the way itself and the place of the spot.

**The test.** Sponge caves of 96 cells on each side, three seeds, between the widest cells near two opposite sides: the distances and the tree took 0.4 s together. The narrowest spots had radii of 5.7, 5.7 and 6.7 cells, and the check with a slightly larger body found no way in all three.

**In the lab.** Over 48 worlds no two mouths of a cave were cut off, and the narrowest spot had a radius of 0.35 m, which the bear fits through. The same runs turned up rooms that no mouth leads to: [[Rooms that no one can reach|Lab/Rooms that no one can reach]].

**How to use it.** One number for each pair of mouths in the world audit, in meters, and a marker at the spot. A generator can also widen the cave only at the spots on this way that are too narrow, which would replace lanes that are cut along the whole way.

## Related pages

- [[How a zone is made|Broken Friends/How a zone is made]]
- [[Findings for the game's sessions|Broken Friends/Findings for the game's sessions]]
- [[What to read for each job|Broken Friends/What to read for each job]]

## Sources

The tests of December 27, 2026, described above; `rust/worldgen/src/caves/field.rs`, `rust/worldgen/src/caves/forms.rs`, `rust/worldgen/src/drainage.rs`, `rust/worldgen/src/erosion_filter.rs` and `rust/worldgen/src/highlands.rs` in the game repo `nowmichaelclark/brokenfriends` at commit 4dfe215.
