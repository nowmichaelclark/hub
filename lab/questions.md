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

## S1. A reverb whose echoes grow dense (Ballad Falls)

- Method: a table that mixes the six lines; later also four allpass filters
  after them. In a copy of the core, at the settings that real loops use.
- Yes: an echo density of 0.7 or more at 0.2 s, a tail 2 dB more even, the
  decay within 10 percent, the loudness within 0.5 dB, held notes no more
  uneven, and a mix block that takes at most 10 percent longer.
- Answer: the table fails on Lite. The allpasses pass all but the even tail.

## S2. Tunes that end at home (Ballad Falls)

- Yes: 93 percent of the tunes or more end on the home note, the other layers
  stay the same in 95 percent of the loops, the new ends rub on the chord no
  more often than the old ones, and no more time.
- Answer: yes as written (100 percent), 80 percent as heard.

## S3. Chords in the nearest inversion (Ballad Falls)

- Yes: 1.3 semitones a note a change or less (1.75 before), fewer jumps of the
  top note, the register within 2 semitones, and 5 percent more time or less.
- Answer: 1.16 in plain loops, but these had only 1.36 before.

## M1. Leaves that fall like leaves (Bent Fables)

- Yes: the speed varies, a leaf rises for part of the time, at most 3 times
  the keys, and no time worth naming.
- Answer: all but the keys (3.5 to 5 times).

## M2. Landings before starts (Bent Fables)

- Yes: more landings within 50 ms of a half beat, with no more bending.
- Answer: no.

## M3. A change of limbs without a jump (Broken Friends)

- Yes: the largest turn of a limb in a step falls to under a third, the feet
  sink no deeper than today, and the pose costs 5 percent more or less.
- Answer: the fade fails on the feet and the cost. A cure at the source, added
  after the first run, passes: under a third in the worst case and in the
  middle one.
## E4. Rivers that made the mountains

The ground of the game is noise with gullies drawn on it. The rivers come
after, and the drainage step has to dig and fill for them. A landscape
solver lets rivers wear a rising land down, so the valleys fit the water.
The page New methods for the generator has a first test of it.

- Method: a solver on a coarse grid (8 m and 4 m) makes the wide shape in
  place of the ridged noise. The gully filter of the game then draws the
  detail on it, and all later steps run as today. Compare the implicit
  solver with the analytical one (Tzathas and others, 2024). Measure the
  river laws, the closed hollows, the ground that the drainage step moves,
  the slopes, and the faults of the game's own world audit.
- Yes, all three: the solver adds less time than the present base noise
  costs on one thread (1.5 s); the drainage step moves half the ground or
  less; the audit of 20 seeds finds no more faults than today.

## E5. Stones that lie evenly

Each stone, pebble and shrub of Broken Friends has its own cell of a grid,
and a random number for the cell decides if it exists. So the grid is
even, but the choice of the cells is not: they clump and leave holes by
chance, on top of the clumps that the generator wants.

- Method: give each cell a rank in place of the random number. The ranks
  come from a table of 64 x 64 cells in which each next cell is the one
  farthest from those before it (void and cluster, Ulichney 1993), so any
  share of the cells is spread evenly. Compare with the random numbers of
  today, with the ranks of a simple formula (R2), and with true Poisson
  disks as the best case.
- Yes, all three: with 10 to 50 percent of the cells taken, the count of
  stones in a window that holds 10 on average varies half as much or less;
  the largest empty circle is a quarter smaller; and a chunk takes no more
  time than today.
