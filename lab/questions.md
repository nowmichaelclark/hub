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

## S4. A measure that agrees with Mikey's ears (Ballad Falls)

Old listening albums in the history of Ballad Falls hold his answers with the
seeds. Two sets can be played back as notes: 14 loops that he called "goes
somewhere", "partly" or "loops" (Depth, Depth two, September 2026), and the
blind pairs where only the octave of the chords differs (Phase 2 album and the
chords of the Batch 6 album, November 2026).

- Known before the run: his answers, and that he liked chords moved up better
  than chords moved down. No measure had been computed.
- Going somewhere, on one full pass of the loop. The baselines are the length
  in bars and the number of different bars in the tune. Three candidates:
  the bits of a model that learns the tune while it hears it (all bits of the
  pass); the same model's bits a note in the second half over the first; and
  the distance of each two-bar window of tune, chords and bass to the nearest
  earlier window, averaged over the second half.
- Yes: over all pairs of loops with different answers, one candidate puts 80
  percent or more in the right order, at least 5 points more than both
  baselines, with a chance of 1 in 60 or less by shuffling his answers.
- The octave pairs. Four candidates: nearness of the chords to the tune, the
  height of the chords, the roughness of all sounding notes (Plomp and Levelt's
  curve, six partials), and how far the chords move.
- Yes: one candidate picks his side in 10 of the 11 pairs or more, or in all
  but one if fewer can be rebuilt, and its differences are smaller in the pairs
  that he called the same.

## S5. A tune that grows over minutes and comes home changed (Ballad Falls)

Long pieces return to theme A, but between its variations the tune plays the
same bars again and again. The idea is a ladder of small edits to the figure
of the tune, drawn once for each arc. Each role of the arc stands on a rung:
none in the theme, more in the build and the development, most at the peak, and
in the return the first edits stay. Neighbors differ by one edit or two.

- Baseline: `longform.rs` of commit 00341dd, arcs of 64, 256 and 1024 bars.
- Yes, all of: the longest time that the tune plays the same bars falls to
  half or less in the middle piece; at every rung the tune is nearer to its
  original than 95 percent of other tunes bent into the same loop, and the
  return is nearer than the peak; the notes on the strong beats fit the chord
  as often as today, within 2 points; making a section takes at most 10
  percent more time; and the project's own check of long pieces fails on no
  piece that passes today.
- Then Mikey's ears, blind. Without them it is no more than a candidate.

## S6. An ending that is heard (Ballad Falls)

S2 brought every written tune home, but only 80 percent as heard: the layer of
the tune often leaves before the tune ends, or a borrowed chord bends the last
note. The idea is to look at the end that sounds. When the layers have come and
gone and the chords are spelled, the last note that sounds moves to the home
note next to it, unless that note rubs on its chord.

- Baseline: commit 00341dd, 3,000 loops; and flag 17, the winner of S2.
- Yes: 93 percent or more of the tunes end at home as heard, no more ends that
  rub on their chord than today, no other layer changes, the move is at most 7
  semitones, and a loop takes at most 2 percent more time to make.
- The gaits from clocks that the plan of this round also named are left out:
  the first test of the idea already found no gain for a bear on two legs.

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
