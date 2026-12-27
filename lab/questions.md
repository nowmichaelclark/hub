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
