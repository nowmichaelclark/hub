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
Second look, written after the first one was judged (`results/e21-judge.txt`)
and before its own run. The recipe with equal weights agreed with the look in
34 of 60 sets, which is chance, the small map in 40 and the finished measure
in 42. Colors alone did better than any shape (46 of 60 for the finished
ground colors), but that was read off after the fact. So: weights for the
recipe are taken from the first look (land 1, ground colors 1, sky 2, dials
and features 0; 44 of the 60 it was fitted to), and 40 new sets, seeds 1501
and up, are looked at blind. Yes: 28 of 40 or more (chance gives that less
than once in 100 times). The shelf is then picked with this score if it
passes, and with the finished measure of fewer worlds if not.

## S1. A reverb whose echoes grow dense (Ballad Falls)

- Method: a table that mixes the six lines; later also four allpass filters
  after them. In a copy of the core, at the settings that real loops use.
- Yes: an echo density of 0.7 or more at 0.2 s, a tail 2 dB more even, the
  decay within 10 percent, the loudness within 0.5 dB, held notes no more
  uneven, and a mix block that takes at most 10 percent longer.
- Answer: the table fails on Lite. The allpasses pass all but the even tail.
- Closed: Mikey heard a reverb with allpasses on December 6, 2026 and kept
  the one without them (Ballad Falls, item 129). The question missed that.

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
- Answer: late news and late distance pass (88 percent, chance 0.005; the
  baselines 65 and 67). Height and little roughness pass with 10 of 11, but his
  liking for raised chords was known before. Six guesses wait for his ears.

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
- Added after the first run: a grown tune hangs its bars where the written one
  does, or one edit could move a whole bar.
- Answer: yes on the time, the likeness and the chords. No on the limit for the
  time to make a section (1.3 to 1.4 times). The project's check keeps all that
  it kept.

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
- Answer: 91.5 percent, 1.5 under the goal. All the rest passes, and it beats
  flag 17 on every count.

## S7. Tunes drawn exactly from rules (Ballad Falls)

A chain with a memory of varying length can draw a tune that obeys rules set in
advance, with no retries and no shift of its odds (Constrained Markov models in
music). It learns from 3,000 tunes of the generator itself, as steps along the
scale, so the style is today's and no record is copied.

- Searched first: the decisions of Ballad Falls say nothing on such a method.
- The rules: the last note that sounds is home; a note on a beat, or a beat
  long, never lies a semitone from a chord note unless it is in the chord; the
  range stays that of the tune. Rhythm and loudness stay as they are.
- Way A, free: every pitch is drawn anew. Way B, repair: only a note that breaks
  a rule, and the note on each side of it, is drawn anew between fixed neighbors.
- Baselines: today, and flag 128 of S6 for the ending.
- Yes, for a way: 93 percent or more end at home as heard; the rubs fall to a
  quarter or less; late distance and late news (S4, which rest on only 14 rated
  loops) in loops of 16 bars or more fall by no more than 0.03 and 0.1; bars
  that repeat an earlier bar, moved or not, fall by no more than 5 points; it
  adds at most 10 percent to the time of a loop; and native and WebAssembly
  give the same bits.
- Expected: A fails on the repeats, because a chain has no plan.
- Answer: no for A and B, on the repeats (21 and 45 percent of the bars, 64
  today), the ending (92) and, for A, the time. Added after that: whole bars
  that move to the nearest place that fits. Yes on the rubs (0.7 percent, 10.9
  today), the repeats, the time (1.05) and the bits, no on the ending (86 with
  flag 128): in 14 percent of the loops the home note rubs on the last chord.

## S8. A second voice by an exact search (Ballad Falls)

One kind of loop gives some held notes a fixed third or sixth below. The idea
is to choose the voice for the whole tune at once: for each note one of the
scale notes below it, by the least total cost (rubs, leaps, moves in the same
direction, bare fifths and octaves), found by dynamic programming.

- Baselines: the fixed third and the fixed sixth of `harmony_of`, on the same
  notes, over all loops with a tune.
- The judges stand outside the cost: the roughness of all sounding notes
  (Plomp and Levelt), notes outside the chord on the beat, and the share of
  moves that go another way than the tune.
- Yes: roughness no higher than the better fixed interval and half its rubs or
  fewer; at least a third of the moves not in the direction of the tune; leaps
  of the voice at most 3 semitones on average; the search equals a full count
  in small cases; at most 2 percent more time; the same bits.
- Answer: yes, on new seeds (0.411 against 0.424 in roughness, no rubs against
  12 percent, 43 percent of the moves its own). The time is 0.3 percent where
  only the loops that ask for it have the voice, and 1.9 to 2.7 if each has one.

## M8. A walk for friends of other shapes (Broken Friends)

Friends with four legs are not in the plans of the game. What `plan/inbox.md`
does name is other friends from the same code: a recipe with other head, arm and
leg sizes. The question is whether today's walk carries such bodies.

- Method: the game's own `anim.rs` with its tests' flat floor, 500 random bodies
  with legs, arms, hips and feet from 0.6 to 1.6 times the bear's, standing,
  walking and running, with all limbs and with one leg.
- Yes for today's code: in 95 percent of the bodies a planted foot slips no more
  than the bear's own by a factor of 1.5, no foot sinks more than 1.5 times as
  deep for its leg, and no limb turns more than 1.5 times as far in a step.
- If not: find which size breaks it, and the smallest change that repairs it.
- Answer: whole, yes for all 500. With one leg, 55 percent pass. Legs shorter
  than the bear's break the hop. A shorter hop with a shorter stand repairs all.
  The slip counts along the ground only: the first count took the height of a
  sole on its toes for a slip.

## S9. A last chord that lets the tune come home (Ballad Falls)

In 14 percent of the loops the home note rubs on the chord under the end of
the tune (S7). The idea is the smallest change of that chord: in its last turn,
each note of it a semitone from home moves to home. A dominant with its third
becomes one with a fourth. The chord keeps its place, its length and its other
notes. Then the bars move (flag 256) and the end goes home (128).

- Searched first: no decision of Ballad Falls speaks of the last chord.
- Only where the tune and the chords turn together, on the loop's own length.
  Bass and pitched textures under that chord follow the same rule.
- What sounds is judged, not the plan: the chords, the bass and the textures
  that are there while the last note sounds.
- Yes: 93 percent end at home as heard; ends that rub on what sounds are half
  of today's or fewer; strong notes that rub stay under 1.5 percent; the
  chords of at most 20 percent of the loops change; repeats fall by no more
  than 5 points; a loop takes at most 10 percent more time.
- Answer: nearly. Home 93.6 percent, ends that rub 2.2 (10.0 today), chords
  changed in 10 percent, time 1.05. Missed by a hair: strong notes that rub 1.8
  percent, repeats 5.1 points lower.

## S10. All the winners at once (Ballad Falls)

- Flags 64 (a tune that grows), 128, 256, 512 and the one of S9, all on, on
  3,000 seeds that no test has used, and on long pieces of 64, 256 and 1,024
  bars. Each is measured alone and with all the others.
- Yes: each change keeps at least 90 percent of its own gain with the others
  on; the second tune and the grown sections of a long piece rub no more than
  the first tune; a loop takes at most 10 percent more time and a section at
  most 1.42 times (the worst of S5); native and WebAssembly give the same bits;
  the project's own `longform.mjs` and corpus checks fail nothing that they
  pass today; and with all flags off all goldens stay.
- Answer: yes on all but one. No change loses to the others, the later tunes of
  long pieces rub on 1 percent of the beats and end at home in 91 to 95 percent,
  a loop takes 1.05 times as long, the bits are the same and `longform.mjs`
  keeps every check. No on the sections: 1.5 times at 256 bars.

## M9. The paw that sinks (Broken Friends)

M8 saw a crawling bear push its paw 19 mm into a flat floor and slide it 14 mm.

- Find the cause in `anim.rs` first: log the target, the joint and the stretch.
- Then the smallest change. Yes: at 0.5 to 2 times the normal crawl speed, with
  two arms and with one, the paw is at most 3 mm under a flat floor and slides
  at most 3 mm; no limb turns more in a step than today; the arms step no more
  than 1.5 times as often; the game's own tests pass; a pose costs no more.
- Then the arms of M8 (0.6 to 1.6 times) with the same limits, and slopes of 10
  and 20 degrees, where it must be no worse than today.
- Answer: the arm of a crawl may not get shorter than 0.8 of its length, and has
  to. With 0.58 the paw is 0 mm under the floor and slides 1.8 mm at most. All
  met, but a limb turns 26.4 degrees in a step at twice the speed, 25.1 today.

## M10. A camera that glides (Bent Fables)

The rule of December 27 in `tools/shots/README.md`: an eye that walks glides,
with no pulse, a soft start and a long soft stop, because Mikey sees each shake.
A camera track is a row of keys. With `linear` the speed jumps at each key, and
with `inout` the camera stops at each. A smooth curve through the same keys
could take the jumps away.

- Method: all scenes `quiet-*` at commit a07dc0d. The speed of the picture on
  the screen at the subject's depth, just before and after each inner key. A
  jump counts if the speed changes by over 20 percent and by over 10 stage
  pixels a second. People notice a change of speed of about 5 to 20 percent.
- The cure writes plain linear keys again, so the format stays: a curve
  through the same keys at the same times, thinned to 1 pixel.
- Worth it if at least a third of the scenes with a moving camera have such
  jumps, the cure takes away 90 percent of them, the frame never lies more
  than 1 percent of its width off the old one, each cut stays, and a scene
  file grows by under 5 percent.
- Answer: no. 17 percent of the scenes with a moving camera have such jumps,
  and the curve left 217 of 242.

## S11. The growing tune, faster (Ballad Falls)

With all winners on, a section of a 256-bar piece takes 1.5 times as long to
make (S10). The time goes into the notes of a new tune (10 to 60 microseconds)
and into moving its bars (5 to 30), mostly in remainders of f64 that are worked
out again and again.

- Allowed: only changes that give the same notes. Baseline: the code of the app
  at 00341dd with no patch, in its own build.
- Yes: all 5,139 goldens stay with the flags off; with flags 64 and 3008 every
  tune of 150 long pieces is the same as before; the sections of 60 pieces of
  256 bars take at most 1.42 times the baseline, all together; a loop with all
  on takes at most 1.05 times. Native and WebAssembly agree.
- Answer: yes. All goldens and all 600 pieces the same, 1.29 at 256 bars and
  1.28 at 64, a loop 0.97 (1.25, 1.24 and 0.95 with the clean patches). The remainder of an f64 was the slow part.

## S12. The sound of a step (Broken Friends)

`plan/inbox.md` names sounds for the moment a foot is planted, and sounds for
the tells of obstacles, when the game has sound. No decision says how. Sound
made by code needs no files, and no step repeats.

- Method: a step as a short program: a soft thud of felt, and grains that fall
  at random times, each a small damped resonance, with their energy running
  down (Cook's model of particles). One set of numbers for each of six grounds:
  rock, sand, gravel, salt crust, snow or ash, shallow water. The weight and
  the speed of the foot set the loudness and the length.
- Yes, all: a step costs at most 0.2 ms of one core in the cloud and no memory
  is asked for while it plays; a simple judge that knows 50 steps of each ground
  by their spectrum and their decay names the ground of 95 percent of new steps;
  two steps on one ground differ by at least a tenth of the distance to the
  nearest other ground, so that none sounds copied; a step at a run is 3 to 10
  dB louder than at a walk; no click at the start or end; the same bits from
  native and WebAssembly.
- This cannot say if the steps sound right. That needs ears.
- Answer: yes on five parts (the judge names 99.8 percent, steps differ by 0.25
  to 0.70 of the way to the nearest ground, a run is 4 to 5 dB louder, no click,
  the same bits). No on the time for snow (0.24 ms) and water (0.28).

## M11. The crawl on slopes (Broken Friends)

With M9's change the paw still goes 11 mm under a slope of 20 degrees uphill,
and slides 31 mm downhill on one arm.

- Find the cause first, then the smallest change.
- Yes: on slopes of 10, 20 and 30 degrees up and down and across, with two
  arms and one, the paw is at most 5 mm under the ground and slides at most 5
  mm; the flat floor stays as in M9; no limb turns over 10 percent more in a
  step; the game's tests pass; no more rays than now.
- Answer: yes on the ground and the slide (0 mm at the normal speed, 1.9 and
  3.0 mm at twice the speed). No on the turns: downhill with two arms 10.0
  degrees a step where today has 7.4, though a flat floor has 13. The cause was
  the lean of the body, 0.4 of the slope. Hills with bends keep 6.5 mm of slide.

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

## M4. Does the land matter to how the bear moves? (Broken Friends)

Decision R33 asks for land that is interesting to move in. The rule of the
bear today sets its speed from the stick. Other games let the slope and the
speed that is there already have a say.

- Method: the middle square kilometer of 24 seeded zones, as the triangles
  that the bear walks on. 60 m walks that never meet ground over 45 degrees
  and no water. Five rules on the same walks: the bear's own (`walk` in
  `bear.rs` with Godot's `move_and_slide`), the rules of Super Mario 64, of
  Overgrowth and of Valve's Source engine at the bear's size, and a new one
  that keeps the bear's stick on flat ground and adds the slope, friction and
  a tuck to slide. Each goes straight, and by eight curved ways.
- Yes, all of these for the new rule: (a) walks of the same length differ
  at least twice as much in time as today; (b) in half of the walks or more a
  curved way beats the straight one by 10 percent or more; (c) on flat ground
  the time to full speed, to a stop and to turn back is within 0.05 s of
  today; (d) a player who tucks at the right time is 10 percent faster or more
  than one who only runs; (e) the bear is over 8 m/s, where a hit makes it
  tumble, for less than 2 percent of the time.
- Answer: (a), (c) and (e) yes, (b) and (d) no. No curved way pays on ground
  under 45 degrees, and the tuck saves nothing in the middle walk.

## M5. Are stiff legs enough on real ground? (Broken Friends)

The bear has no knees, no elbows and no skeleton. A skeleton with knees could
set a foot on ground that a stiff leg cannot reach.

- Method: the game's own `anim.rs` walks and jogs over the ground of M4. For
  each foot that stands: how far the sole is from the ground, and how long the
  leg would have to be. The same hips with a leg of two bones, as long as the
  stiff one plus 5 percent, that can fold to half its length.
- Knees are worth it if, on ground of 20 to 45 degrees, more than 10 percent
  of the standing feet miss the ground by over 1 cm with the stiff leg and
  fewer than half as many with the knee.
- Answer: no. A knee makes it worse, for the legs are too short and not too
  long: the round foot of the capsule stands off a slope. The model lower by
  that distance cures most of it.

## M6. A bear that physics moves all the time (Broken Friends)

- Method: the six bodies of the game's ragdoll (`tumble.rs`) in the Rapier
  engine at 60 steps a second. (a) Motors hold the joints on the pose of a
  walk and a soft hand keeps the body upright and pushes it along, with one
  set of numbers for every set of limbs. (b) The ragdoll of today, thrown down
  real slopes: when does it come to rest, and when could a player who presses
  a button roll out of it, by the rule of Overgrowth.
- Physics all the time is worth it if the bear walks 20 m of ground up to 30
  degrees in 95 percent of the tries, is at 90 percent of its speed within
  0.25 s, does so with one leg too without new numbers, and costs under
  0.1 ms a step in the cloud.
- Rolling out is worth it if it halves the middle time without control.
- Answer: physics all the time passes as written, but a hidden hand moves the
  bear, which then walks as fast with no legs, and its feet slide. The question
  missed both. Rolling out: yes, 0.3 s against 1.9 s.

### M4, the steep land (added after the first run)

The first run answered (b) and (d) with no, and only 12 percent of the tried
lines could be walked at all: the rest met water or ground over 45 degrees. So
the land of these worlds is in its steep faces, and the first question left
them out.

- Method: the same, but the lines may cross any ground, not water. On a way up
  over 50 degrees every rule climbs as today, with the stamina of the game.
  On a way down, the bear of today walks off the edge, falls along the face,
  and tumbles after a hit of 8 m/s, which costs it 3.1 s (the mean of Mikey's
  playtest). The new rule slides down on its seat with friction instead, and
  the player may tuck.
- Yes for the new rule: half as many tumbles for each walk, or fewer, and the
  way down 10 percent faster or more, with no more tries that fail.
- Answer: the first two yes (0.56 tumbles a walk against 0.04, 16 percent
  faster), the last one no (13 to 14 percent of the tries fail, 11 today).

## M7. A rope with a spike (Broken Friends, added on December 27)

Mikey plans a rope with a spike that hooks into things like cave walls.

- (a) What a spike can reach. From places where the bear can stand, on open
  ground and in caves: how often is there a wall or a roof within 5, 10, 15
  and 20 m, and how high is the best place to hook. The game makes the
  collision of caves only within 20 m of the bear.
  A rope of a given length is long enough if 80 percent of the places in caves
  and 50 percent on steep land have a hook at least 2 m above the bear.
- (b) How to simulate it. Three ropes hold the bear in a swing of 6 m from 60
  degrees: one distance with bends at corners, a chain of 24 Verlet points,
  and a chain of 24 bodies in the Rapier engine. A rope passes if its length
  is never more than 2 percent off, it keeps 95 percent of the height of its
  swing after 10 s, and it costs under 20 microseconds a step in the cloud.
- (c) What the rules of movement do to it. The bear lets go at the best moment
  of the swing. With the rule for the air of today, of Quake, and one that
  keeps the speed: how far does it fly, with the stick ahead and without. A
  rule fits the rope if it keeps 90 percent of the free flight.
- Answer: (a) 8 m is enough in caves, 15 m on steep land. (b) Only one distance
  with bends passes, and only if the height sets its speed. (c) The rule of
  today fails with no stick (40 to 87 percent), the two others pass.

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

## E6. A net on the ground that never repeats

The salt crust (16 m), the ripples (8 m) and the lava crust (12 m) of Broken
Friends are one square picture each, laid side by side. From a hill the
squares show as a grid. The lines of a net must join, so moving, turning
or blending copies breaks them.

- Method: corner tiles (Lagae and Dutre, 2006). Each corner of the grid gets
  one of two kinds by a hash, and there is one picture for each of the 16
  ways to place four corners. The points of the net near a corner depend on
  its kind only, those near a side on the two kinds of its ends, so all lines
  join. Compare for the salt crust: today, today's tile with bent
  coordinates, three blended reads with random shifts (hex tiling,
  Mikkelsen 2022), and corner tiles.
- Yes, all four: seen from above over 256 m, the strongest repeat (the
  highest correlation with a shift of the ground of 6 m or more) falls from
  1.0 to 0.25 or less; the contrast of the lines stays within 5 percent; no
  step at a seam is higher than steps inside a tile, also in the smaller mip
  levels; and one read of a texture stays enough, with four times the memory
  or less.

## E7. The steps that one thread does

With E3 the steps after the gullies weigh more: on four threads the search
for basins (0.35 s), the water (0.25 s), the rivers (0.3 s) and the sites of
the falls (0.7 to 1.5 s) are two thirds of the ground of a plain zone, and
mostly one thread does them.

- Method: find the slowest parts in each step and replace them with a way
  that must give the same numbers, by a proof on paper and by a comparison
  on many zones. For the basins: a cell that lies over a finished neighbour
  is finished too, so only cells in a hollow need the ordered queue.
- Yes, both: the bits of 40 zones stay the same; on four threads all steps
  after the gullies take half the time or less.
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

## E14. The camera in tight caves

The game's own check of the camera in caves (`cave_camera_check.rs`) stands
the bear in the widest rooms near the middle of a world and turns the camera
round it. The narrow places are not looked at. Row S-171 of the game's plan
says that a narrow tunnel "holds the bear and the camera". In 1 of 6 caves
with two mouths, the best way has a place under 2 m wide (E10).

- The rules, from the game's code at the lab's commit
  (`follow_camera.rs`, `motion.rs`, `camera_probe.rs`): the camera wants to
  be 1.8 m from a point 0.38 m over the feet; it stays 0.2 m from the rock of
  the field and keeps a ball of 0.11 m free of the meshes; nearer than 0.9 m
  it bends up to 0.2 m over the look point; with no free place it lifts the
  look up to 85 degrees or turns up to 180 degrees; the bear fades from 0.38 m
  and is gone at 0.2 m.
- Method: the same rules in a program without Godot, on the game's field and
  on the meshes that the bear and the camera touch. The bear stands on the
  floor of each tunnel, every 6 m and at the narrowest place. The camera turns
  round it as in the game's check: 24 directions at -20, 10 and 45 degrees.
  Each look runs until the camera is at rest.
- Is the program right? The four places that the plan names (plain seeds 1, 7
  and 12, seeded seed 29) must show trouble, and the widest rooms, where the
  game's check passes, must show nearly none.
- Counted for each look: the camera or its near plane in rock (the game's own
  measure); the bear shown less than half; the look lifted or turned by the
  camera by more than 5 degrees; the distance.
- Yes (something to cure): rock in the picture in 1 of 1,000 looks or more, or
  in 5 of 100 places or more the bear is hidden or the look is taken from the
  player in a quarter of the looks. 32 worlds, seeds 201 and up.
- If yes: find what these places have in common, and write down a cure and its
  yes before trying it.
- Added after three worlds (201 to 203) had shown 11 looks in rock of 156,000
  from the middle of the tunnels: the bear also stands beside the nearest wall
  and hangs on it 1.2 m up, at every third place and at the narrowest one. The
  same two limits, counted apart. All 32 worlds run after this line.

## E15. Sponge rooms with more rock

A sponge room of today is 22 percent rock and looks like a hall with pillars.
E12 found that the doors would still join at about 70 percent. So the rock can
be chosen, and the doors say how much is allowed.

- Method: a setting for the part of the room that is rock. Union-find finds the
  most rock at which a ball of 1 m still goes from each door to each other
  (E12), and the room gets 45 percent or that, whichever is less. Two kinds:
  the game's pattern, and smooth noise with rooms about as far apart. Each door
  has a short lane to the open part next to it; the tunnels keep their lanes.
  In the game's own field, with patch 10, in the 96 seeded worlds of E12 with
  the chance of a sponge room set to 1 (about 26 rooms).
- Baseline: the sponge of today in the same rooms.
- Yes, for each kind, all five: (1) the doors that are joined today for the
  ball of 1 m stay joined in every room, and the audit finds no closed tunnel
  and no sealed room more than today; (2) half of the rooms or more hold 40
  percent rock; (3) on foot, by the search of E20 with walking and climbing,
  the bear reaches 95 percent of the floor of the room or more from its doors;
  (4) the meshes of the whole world's caves have at most 10 percent more
  triangles; (5) from places on the floor of the room, the camera of E14 has no
  rock in the picture, and fewer than 5 in 100 places where a quarter of the
  looks is taken.
- Pictures from the height of the camera, today and after, for the eye. They
  are no part of the yes.
- After the first 8 rooms: three of them got 0 to 15 percent rock, less than
  today, since a door at the rim of the room had only one or two cells to go on
  from. The run was stopped. Now each door has a lane in to four fifths of the
  radius, and the search starts there. All rooms were run again from here.
- Two more stops before the full run: the lane was too thin to hold the start
  of the search, and a door over the roof line or under the floor started it in
  a corner (world 84: 0 percent rock). Both put right; that run was stopped too.
- And one more stop: in world 45 the noise closed a door that the search had
  called joined, since the noise can rise between two cells of 2 m. The search
  now looks at the middle of each step too. A look at the four hardest rooms
  (41, 45, 69 and 84) then showed two alcoves shut behind a door high in the
  wall, and doors open for 0.5 m but not for 1 m. So each lane goes in at the
  height of its door, and the margin is 1.9 m in place of 1.35. These four rooms
  were used to put the method right; the other rooms are the test.
- In 16 rooms all doors were open, but one alcove was shut in world 26, and one
  is shut by the sponge of today in world 34. An alcove has no tunnel, so it was
  in no list of doors. Now it is. The last full run starts here.
- Outcome (26 rooms): no, by one part each. The pattern misses the walk on foot
  in 3 rooms (88 to 92 percent of the floor; today 2 rooms), the noise the ball
  of 1 m at 2 of 90 doors. Rock 47 percent in the middle room for both, 26
  today. The pictures say more than the table: from the ground more rock shows
  fewer holes. Smaller cells are the next thing to try.

## E16. Dunes that end at the slope of rest

The cure of E13 takes the sand out of a strip along every border, and only 48
to 69 percent of the sand area is left.

- Method: leave the sand in every cell that has it today, but let it be no
  higher than 0.6 m for each metre to the next cell that must have none (31
  degrees, a little under the angle of rest). So a high dune comes down to its
  border as sand does, and a low one stays as it is. Also tried: only the cure
  of the seams, with the ends of today.
- Baselines: the dunes of today and those of patch 12. The six worlds of E13
  and twelve more with dunes.
- Yes, all four: in each world at least 85 percent of the sand area of today;
  at most 1 percent of the sand over 40 degrees; the highest dune as high as
  with patch 12 or higher; the time of laying the dunes at most a quarter
  longer than with patch 12.
- The first way failed at once: 3 to 6 percent of the sand stayed steep, since
  sand also lies on steep old ground near the borders, and going on with the
  sand up to the border made it 7 to 9 percent. Second way, written down before
  its run: today's sand, and then no point of it higher than any other point
  plus 0.65 for each metre between them (the ground without sand counts too).
  Two passes over the height map do this, like a distance transform. The same
  four parts of the yes.
- Seen after the second way: the numbers say yes (97 to 99 percent of the area
  in the six worlds of E13, 0.2 to 0.5 percent steep) and the pictures say no.
  Lone cells of 8 m still give little pyramids. Third way, before its run: first
  take out the lone cells and thin necks (an opening: shrink by one cell, then
  grow by one), soften the supply over one cell where sand is allowed, then let
  the sand slide as in the second way. The same yes, and no pyramids in the
  pictures of the six worlds.

## E30. Rock that fell from the walls

The plan of the game's worlds (plan/bare-worlds.md, December 27) names the
empty ground round the bear, and pits with a neat edge and no fallen rock. Its
inbox asks for loose rock under cliffs. Today the loose rocks of a world lie
in clumps of noise, and their shape is drawn at random, so a world of
limestone can have blades of volcanic glass.

- Method, on today's game (d218014): a stone that falls from a wall comes to
  rest where a line that sinks 32 degrees from the top of the wall meets the
  ground. A few sweeps over a grid of 4 m give the height of this line at each
  place (an eikonal equation with a barrier). Its height over the ground says
  how much rock lies there and how large. Pieces come from a block that is
  halved again and again, as measured stones do. The rock of the world picks
  the shape. Nothing changes in the heights, the water or the caves.
- Baseline: the loose rocks of today in 40 seeded worlds (301 to 340).
- Yes, all five: in 30 of the 40 worlds, or all that have walls, the ground
  within 15 m of the foot of a wall of 5 m and more has at least three times as
  many rocks of 0.5 m and more; the plain worlds keep every rock; no stone has
  more than 80 triangles, and the rocks in sight (320 m) at the worst of 200
  places have at most 1.25 times the triangles of today's worst; the grid takes
  at most 25 ms for a world on one thread, and a chunk of rocks at most 1.3
  times as long; and on no apron does rock cover more than 30 percent of the
  ground, so that the bear always has lanes.
- Broken stones: 5.5 to 7.5 faces and 8 to 10 corners on average, as real ones.
- Outcome (December 27, 2026): four of five. 4.3 to 15.8 times as many rocks
  at the feet in all 40 worlds; highest triangles in sight 0.95 times today's;
  cover up to 0.29; pieces with 6.5 faces and 9.1 corners. The time for a chunk
  missed: 1.7 to 2.7 times.

## E31. Ways over the land, in one search

Round 1 made trails with a search from each place to each other one: four
rounds in 4.5 s. The plan has nobody who walked there. So the ways come first,
as a measure of what the bear can do in a world ("routes to choose"), and a
worn trail is only a setting that is off.

- Method: one search from all places at once cuts the land into the nearest
  part for each place. The cheapest crossing between two parts gives a link,
  and the shortest tree of links joins all places (Mehlhorn). A second search
  adds the links that save the longest way round. Walking follows the game:
  no step on ground over 50 degrees, no deep water, on a grid of 2 m.
- Baseline: the four rounds of round 1 on the same places.
- 40 seeded worlds (301 to 340), 8 to 12 places in each: the start, cave
  mouths, giants, lake shores, falls, tops.
- Yes, all four: at most 0.25 s for a world on one thread; the ways between
  all pairs over the net at most 1.25 times the effort of the best direct
  ways, on average; the net at most 1.15 times as long as that of the four
  rounds; and with the height read every 0.25 m on the game's own ground, not
  one place on a way is steeper than 50 degrees for more than 0.5 m.
- Outcome (December 27, 2026): the method yes, the worlds no. 265 ms at
  most (limit 250), 1.12 times the effort, 0.43 times the length. No world has a net that can
  be walked: 263 of 495 places need a climb and 61 are out of reach over the land.

## E32. Does the count of landforms see a bad world?

- Method: the share of peak, ridge, slope, hollow, valley and so on (ten
  numbers) for 200 seeded worlds. First: do the numbers tell the 25 kinds of
  land apart, with each world judged by the others? Then plant five kinds of
  faults in 40 worlds, in a tenth of the ground each: a stair from rounding,
  teeth of one sample, ground made smooth, a seam, a lattice of the grid. Then
  the river mountains of patch 04, whose faults the audit's own rules count.
- Baseline: the twelve numbers of `measure.rs`, the same way, and the audit's
  rules on the ground.
- Yes: at least 90 percent of the planted faults are seen with at most 5
  percent false alarms, and the count sees at least one kind of fault that
  today's audit lets through.
- Outcome (December 27, 2026): no. 8 to 47 percent of the faults seen, though the
  kinds of land are told apart better than by `measure.rs` (51 against 31 percent).
  One direct test for each fault, added later: steps 92, teeth 80, smooth 25,
  lattice 25, seam 2 percent. The river mountains were left out, because their
  faults are in the water.

## E33. Sponge rooms with smaller holes

As E15, with cells of 8 to 12 m in place of 19 to 30 m, at today's share of
rock. Only if there is time.

- Yes: every door open for a ball of 1 m; the bear reaches 95 percent of the
  floor; triangles of all caves at most 1.25 times today's; and from the middle
  of the floor the bear sees at least twice as many openings.
- Outcome: not done. There was no room for it.
- Round 5 (December 28), written before the run: the cell gets 0.4 of its size
  (8 to 12 m), 26 percent rock, the pattern and the noise, in the same 26 rooms.
  With small cells the search of E15 for the doors has no room for its margin, so
  the rock is not held back: at 26 percent the air of the pattern is in one piece
  anyway, and the test shows if the doors stay open. An opening: rays 2 degrees
  apart from the eye, 1.1 m over up to 12 places on the inner half of the floor;
  neighbors belong together when their lengths differ by less than 1.35 times; a
  group of 6 rays or more with nearer rock on 60 percent of its rim is an opening.

## E34. Plants in rings and bands

The plan of the game (plan/living-worlds.md) says that half of the living
worlds have plants in fairy circles or in bands along the hill, and a living
crust on the ground there. No branch of the game has code for it.

- Method: a formula for each place. Bands: one for each 2.6 m of height, bent by
  a slow noise. Circles: 35 for each hectare, 5 to 10 m wide and bare, with a
  thick ring. The crust is only a color of the ground. The plants move into the
  pattern, and their number stays.
- 40 seeded worlds (301 to 340), today's game against the patch.
- Yes, all four: in at least three quarters of the worlds with a pattern it
  covers a tenth or more of the ground of the bear; no more than 1.1 times the
  triangles of plants in sight at the worst place; the colors of the ground take
  at most 1.15 times as long; and the heights, the water, the caves and the
  plain worlds keep every bit.
- Outcome (December 27, 2026): three of four. The pattern covers a tenth of the
  ground in 10 of 17 worlds and not in 13. Plants in sight 701 against 731 at
  most, colors 1.11 to 1.16 times the time, all else the same bits.

## E35. A start from which the bear can walk

Found on the way in E31: in some worlds the start lies on a shelf with walls
all round, so the first thing a player must do is climb down.

- Method: join all ground up to 50 degrees into pieces (union-find on the grid
  of 2 m, water counts as a way). The start goes to the nearest flat dry place
  within 200 m that lies in the largest piece there, if its own piece has less
  than a fifth of the ground.
- Yes, all three: the share of worlds whose start piece has less than a tenth of
  the ground falls to a third or less; at most 30 ms for a world; the worlds
  whose start is good keep it.
- Outcome (December 27, 2026): yes. Under a tenth: 14 worlds, then 2. 4 to 16 ms.
  15 starts move, no good one.

## E36. Fallen rock that costs less

Patch 20 (E30) fills a piece of land in 1.7 to 2.7 times the time of today,
and E30 did not count the pebbles, the draw calls or the solid rocks.

- Method: first cheaper code with the same rocks, then fewer of the smallest.
  Time each class alone on an idle computer, the least of five runs, in 40
  seeded worlds (301 to 340), today's game against the patch.
- Yes, all six: rocks and pebbles together take at most 1.3 times as long over
  all 40 worlds, and in no world more than 1.6 times; still three times as many
  rocks at the feet of the walls in 30 of 40 worlds; the triangles of rocks and
  pebbles in sight at the worst of 200 places at most 1.25 times today's worst;
  the draw calls (one for each chunk and shape) at most 1.1 times today's worst;
  at the worst place at the foot of a wall, the solid rocks near the bear fit into
  the game's pool; the grid at most 25 ms.

## E37. Stair steps in real worlds

The test of E32 saw 92 percent of planted steps. Do they happen by themselves?

- Method: the land of 200 seeded worlds (1 to 200) and the plain zones of seeds
  1 to 20. A step is a level tread next to a riser, again and again over at
  least 30 m on ground that rises. Look at the worst places in a picture and find
  the line of code that makes them. Steps that the game wants (terraces, beds,
  ledges) are not faults: the picture and the code decide.
- Yes for a fault: at least 3 percent of the worlds have an unwanted stair of
  0.1 ha or more on ground that the bear can reach.
- Yes for a fix: nine in ten of these places are gone, the fingerprints of the
  worlds without a stair stay, and the time for a world grows by at most 1
  percent.
- Yes for the rule: on fresh worlds it raises at most 2 percent false alarms and
  still sees 9 of 10 planted stairs, in at most 50 ms for a world.

## E38. Rock ground with no rows

The pictures of E30 showed ground with cracks in rows, like a plowed field: the
bare limestone of `landform/pavement.rs`, with two even sets of cracks.

- Method: the cracks of the first direction get uneven places, open and close
  along their way, and those of the second end at them. The measure is how much
  the bumps of the ground agree with themselves some metres further along one of
  the two directions (3 to 14 m), in tiles of 64 m, in the worlds of the seeds 1
  to 80 with beds of rock that show (limestone, sandstone, quartzite, gypsum,
  ironstone).
- Yes, all three: the tiles that repeat with more than 0.3 fall to a tenth or
  less; the land takes at most 2 percent longer to make; the ground off the bare
  rock and all other rocks keep every bit.

## E39. Dripstone where water would drip

Since the caves of the game follow their rock, only the old great halls have
dripstone, in random places. A stream cave in limestone has none.

- Method: water comes down the cracks of the rock, so forms hang in lines along the
  two directions of the cracks, most where they cross and where the ground above is
  a hollow. Under each hangs its partner on the floor, and two that meet are a
  column. A slow drip feeds the one on the roof, a fast one the one on the floor.
  The shape follows the law for stalactites (Short and others 2005: height as
  the width to the power 4/3). Exact small meshes, as for the crystals, and
  nothing in the cave field. Only in rock that goes into water, and in ice.
- 40 seeded worlds (301 to 340), today's caves against the patch.
- Yes, all six: of the worlds with such rock, 9 in 10 have at least 50 forms, and
  half of the views of `cave_eyes` in these caves show one; no form comes nearer than
  1.4 m to a known way, and the bear still fits through all ways that it fits
  through today; all forms start in rock (their root is in the rock at all sides);
  the triangles near the camera at the worst place at most 1.25 times today's
  worst; the caves take at most 10 percent longer to make and a chunk of mesh at
  most 1.15 times; worlds without such rock keep every bit.
- Changes before the full run, made on the worlds 311, 27 and 301 (two of them are
  test worlds): the wettest places come first and at most 6 in a piece of 11 m, so
  that the forms spread; no more than 200 in a cave. First full run, stopped: in
  world 304 a form stood 1.13 m from a way of the storey above that comes down a
  hole; such ways count now. In world 303 the 1.10 m was the root of a form in the
  rock under a way, so the measure leaves the root out. On a steep wall a form
  looked like a nail, so its foot needs air on all sides.
- The forms on the floor got the exact shape of the ideal stalagmite (Szymczak and
  others 2025) in place of a drawn one: one number makes cones, columns and flat
  tops.

## E8. All patches of the lab in one stack

The lab wrote its patches against one commit of Broken Friends (4dfe215).
Since then the game got six more pull requests (d218014).

- Method: first see which patches still apply. Then carry them over to
  today's game in a new order: those that change no bit first (caves in a
  band, sixteen at once, the one-thread steps), then the same bits on each
  system, then those that change a look or add a setting that is off.
  Compare the bits of 20 plain and 20 seeded zones and of cave chunks in 6
  worlds at each step, the time of the whole, and run the game's tests.
- Yes, all three: the first group changes no bit of any of them; the ground
  of a plain zone is made at least twice as fast on four threads, and the
  cave chunks at least 1.3 times; and every test that passes on today's game
  still passes, but for stored fingerprints after the same-bits patch.

## E9. Rivers that made the mountains, without the faults

In E4, 6 of 20 zones with river mountains had one fault in the game's own
audit, and 3 of 20 of today's. Can small changes cure them?

- Method: on today's game with the stack of E8. Look for the causes on
  seeds 1 to 20 only. Judge on seeds 21 to 50, which nobody looked at
  before the last version. All parts of the audit but the caves.
- Yes: on seeds 21 to 50, the river mountains have no more zones with a
  fault than today's mountains, at most 10 percent more time for the
  ground than in E4, and the looks of E4 stay (gentle slopes, valleys that
  join).

Added while it ran: on seeds 21 to 50 the first version failed at the water
part alone (6 of 30 zones with a fault, today's 0 of 30). The cause was the
depth of the planned lakes, found on those seeds. So they cannot judge
any more: the second version is judged once on seeds 51 to 80.

## E30. The colors and the light of the caves

With the caves in a band (E1), the colors and the light of the vertices
should be the largest part of a cave piece. Where does their time go, and
can the same bits cost less?

- Method: on today's game with the stack. Time the parts on 20 plain and
  seeded worlds, one thread. Then look only at the shapes that can count at
  a vertex, in place of the whole column of the map, and make each constant
  only once.
- Yes: the same mesh, colors and light bit for bit on all pieces of 20
  worlds, and a whole cave piece in at most 0.75 of its time with E1 alone.
