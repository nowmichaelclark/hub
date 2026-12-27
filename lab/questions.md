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

(E4 to E9 are free for the other threads that add tests today.)

## E10. The narrowest spot between two cave mouths

The game's check of the cave ways (`audit/ways.rs`) goes along the middle
of each tunnel and asks at nine places round it whether one of them is
air. It says "closed" when none is. It does not say how large a body gets
through, and it does not look at rooms, shafts or ways that are not
tunnels.

- Method: fill the inside of one cave system on a grid from the game's own
  field, with bumps. Give each cell of air its distance to the nearest
  rock. Join cells from the widest to the narrowest (union-find) until two
  mouths are joined. That last cell is the narrowest spot of the best way,
  and its distance is the largest ball that gets through. Check each spot
  under 1.5 m again on a grid four times as fine.
- Baseline: the game's check on the same systems.
- Yes: over 40 seeds or more it finds at least one pair of mouths where
  the bear does not fit while the game's check calls every tunnel open,
  the fine grid agrees, and the test takes less time than making the
  world did. If no such pair is there, the answer is "no fault found", and
  the page gives how narrow the narrowest ways are.

## E11. Counting loops and pieces as a check on caves

A cave plan with N nodes, E ways and P pieces has E - N + P loops. The
real air has a number of pieces and loops too (Betti numbers), and counting
corners, edges, faces and cells of the grid gives them exactly.

- Method: count pieces and loops of the air of every system on the grid of
  E10 and compare them with the plan. Then damage systems on purpose:
  close one tunnel with a plug of rock, or dig a way between two tunnels
  that the plan does not have, and see which check notices.
- Yes: on systems without a sponge or pillars the count is equal to the
  plan's in 9 of 10, and at least 9 of 10 damages change the count.

## E12. Sponge rooms: the ways that the pattern already has

The game cuts a lane through the sponge for every tunnel near the room,
because "without this it closed them". A gyroid has a known net of round
rooms and straight ways between them.

- Method A: in the sponge rooms of real worlds (with the bend, the
  stretch, the mix and the bumps), move the known rooms and ways through
  the bend and measure the free radius along each way inside the ball.
  Yes: 99 of 100 ways are open for a ball of 1 m radius.
- Method B: in place of the lanes, join each door to the nearest room of
  the net by one short lane. Yes: all doors that the lanes joined stay
  joined for the same ball, and the lanes cut less than half as much rock
  out of the pattern as today.
- Method C: a sponge from a random field, whose level comes from
  union-find, so that all doors are surely joined. Yes: all doors joined
  in 100 of 100 rooms, for at most twice the time of today's pattern.

## E13. Dunes that form themselves

`dunes.rs` puts crests by formula. Werner's model moves slabs of sand with
the wind, and the dunes, their branches and their ends come by
themselves.

- Method: whole-number sand on a grid that wraps, made once per world and
  read by position. Compare time, slopes, spacing and the picture with the
  game's dunes on the same area.
- Yes: the same bits on repeated runs; at least a dune field with one
  steep side at the angle of rest, crests that branch or end, no slope
  over it, and at most a tenth of the time of making the world.
