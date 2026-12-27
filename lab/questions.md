# Questions of the lab

Each question is written here before its experiment runs, with the result
that would count as a yes. The answers are in `results/` and in the wiki.
A question may get a second version. Then the first one stays, with its
answer.

Rules for all of them: compare with what the game does today or with a
simple method; give the spread over seeds; two runs and 1 and 4 threads
must give the same bits; report a no as plainly as a yes. The times are
from a cloud computer, so only the ratio between two methods counts.

## E1. Cave walls: noise only where the wall is

The game fills a block of 40 x 40 x 40 samples for each piece of cave
(32 m) and calculates six layers of 3D noise at nearly every sample. The
mesh needs exact values only at the corners of cells that the wall goes
through. Everywhere else it needs only the sign.

- Method: bound the value without the noise. Where the bound settles the
  sign, skip the noise. Then calculate the exact value at the corners of
  the cells whose sign changes.
- Yes: every mesh of 10 seeded worlds and 3 plain zones has the same bits
  as today, and the field step takes half the time or less in the middle
  world.

## E2. One seed, one world?

`powf`, `exp`, `ln` and `hypot` come from the math library of the system.
Nobody has compared two systems.

- Method: make the same worlds with one compiler and different math
  libraries (glibc, musl, and glibc on a processor without FMA), and on
  another kind of processor in an emulator. Compare the game's own
  fingerprints. Then shake the last bit of those calls on purpose and
  count what moves.
- Yes (a real problem): at least one seed gives a different fingerprint
  with an unchanged source code.

## E3. The ground: the same gullies for less

The erosion filter takes most of the time of a zone. Its noise cells are
13 to 215 samples wide, but every sample makes the 16 cells again.

- Method A (exact): make the cells once and use them for the whole cell.
  Yes: the same bits, and 1.5 times as fast or more.
- Method B (not exact): calculate the wide layers on a coarse grid and
  fill in between. Yes: 3 times as fast or more, with no height more than
  5 cm off.

## E20. A way back from each place

The game's audit asks whether a tunnel is closed. It does not ask whether
the bear can leave each place that it can enter. Falls work in one direction
only, and the climb has limits.

- The limits, from the game's code at the lab's commit: ground up to 50
  degrees is walked, 50 to 110 is climbed, more than 110 cannot be held; the
  climb goes 0.7 m a second; a vertical wall empties the stamina in 30 s and
  a gentle one in 100 s; it comes back on ground; the grip is 1.0 on rust
  rock, 0.45 on ash rock, 0.8 on soil, 0.1 on river sand and 0.85 in caves; a
  bear in deep water floats and rests.
- Assumed: all four limbs; no obstacle, prop, wind, smoke or current; a fall
  goes straight down and does no lasting harm; a step from one triangle to
  the next is always possible.
- Method: a graph of all ground samples and all cave triangles of a zone.
  Forward from the start point: what can be entered. Backward from it: what
  can be left. A trap is a place to stand that is in the first set and not in
  the second.
- Check 1: the game's own climbing code (`climb.rs`) tries to get out of a
  sample of the traps, and out of a sample of places that count as no trap.
- Check 2: pictures of a sample.
- Yes (worth adding to the audit): a trap of 4 m² or more in at least 1 of
  10 seeded worlds, at least 8 of 10 looked-at traps are real, and the check
  costs less than the world itself takes to make with its cave meshes.

Second part, written after the first 40 seeds and before its run: **a cure**.
Nearly all traps are caves whose only mouths are holes in the ground over a
shaft that is higher than one breath of climbing. The cure cuts a small niche
with a flat floor into the wall of each such shaft, every 12 m or less, each
one a third of a turn on from the last. Yes: over 20 seeds the area of the
traps falls by 80% or more, the zone takes at most 2% longer, and no rule of
the game's audit gets worse. Also measured: a quick check that looks at the
caves alone and takes the open ground as free. Yes for it: over 20 seeds it
finds every trap of 4 m² or more that the full graph finds, for less than a
tenth of the time of the zone and its meshes.

## E21. A shelf of the best seeds

A list of tested seeds is the cheapest way to better worlds, if the score
that fills the list is right. So the score is tested before the list.

- Three scores of how different two worlds are. **Recipe**: the distance of
  two recipes (kind of land, palette, dials, which features are on), with no
  world made. **Small map**: measures of a world made on a grid 8 times
  coarser each way (heights, slopes, water, colours of the ground and the
  sky). **Finished**: the same measures of the full world.
- Check, before any use: a blind look. 60 sets of three worlds (seeds 1001
  and up), a map in ground colours and a view from the ground for each. The
  question for each set, with no numbers in sight: is B or C more like A?
  The answers go in a file before the scores are read. 15 sets come twice,
  with B and C changed over, to see how far the look agrees with itself.
- Yes for a score: it gives the same answer in at least 70% of the 60 sets
  (42 or more; chance gives that less than once in 500 times).
- Then the shelf: from 2,000 recipes, pick 24 that are as far from each other
  as can be, by the cheapest score that passed. Compare with 200 shelves of
  24 random seeds, by the finished measure and by the number of pairs of a
  kind of land and a palette. Yes: more than the best 5% of the random
  shelves on both, and in 6 blind pairs of sheets (12 picked worlds against
  12 random ones) the picked sheet looks the more varied at least 5 times.
- A second question, for "better" and not only "more varied": 40 blind pairs,
  which world would I sooner walk into? Two scores try to tell: the wildness
  of the recipe, and the variety of ground inside one world (entropy of
  slope, height and water). Yes: 65% or more (26 of 40). The look is that of
  the one who runs the lab, not of Mikey; a yes here is weak.
- A third: do cheap values of a recipe tell which worlds have a fault (a trap
  from E20 of 4 m² or more, a start that the bear cannot climb back to)? Over
  the 100 seeds of E20, rank correlation of 0.3 or more counts as yes.
