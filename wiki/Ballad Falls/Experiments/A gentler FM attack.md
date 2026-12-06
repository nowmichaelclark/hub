# A gentler FM attack

**A gentler FM attack** is a lab test of December 2026 (queue item 128). It asked whether the [[FM|Background/FM synthesis]] voice can lose its click and keep the fast start that Mikey liked. It is one of the [[Experiments|Ballad Falls/Experiments]], and it follows [[The mix, reviewed|Ballad Falls/What the ears found/The mix, reviewed]].

## The problem

The FM voice starts each note at 0.0001 and ramps exponentially to its peak in 3 to 6 ms (`core/src/blocks/fm.rs`, `strike`). Most of an exponential rise comes in its last part. At the peak the envelope turns at once into a slow decay. That turn is a sharp corner in the wave, and in the full mix it is heard as a click. The mix review tried a straight ramp of the same length. It cut the corners, but Mikey preferred the voice as it played.

## The hypothesis

Keep the exponential rise and round only its top. Then the slope does not jump at the peak, and the corner goes. The note keeps its timing and its snap. The measure is `tools/mixreview.mjs --attacks`: for each note, the largest second difference in its first 20 ms against that of its next 100 ms. A smooth start reads about 1 to 5. The test fails if the FM notes' 90th percentile stays far above the straight ramp's 9.8, or if the peak moves by more than a few milliseconds.

## The shapes

Each shape follows today's curve at first.

- **Round** leaves the curve at half the peak. A parabola then starts with the curve's slope there and ends flat at the peak. For an attack of 6 ms the peak comes at 7.0 ms, and 90% of it at 6.3 ms (now 5.9 ms).
- **Rounder** leaves the curve at 0.3 of the peak: peak at 8.7 ms, 90% at 7.3 ms.
- **Long** is today's curve over twice the time.
- **Longround** is long and round together.

The parabola is eight linear ramps on the envelope's parameter, so the envelope needs 14 scheduled events, not 8.

## Method

Each shape had its own scratch build of the core's test renderer (`dlrender`), chosen at build time with `FM_SHAPE`. The branch is `lab/128-fm-attack` in the Ballad Falls repo. It never merges. Each build rendered the same 24 corpus loops (corpus 20261009, loops 0 to 23, 40 s each), and `mixreview.mjs --corpus 20261009:24 --seconds 40 --stems --attacks` measured them. The "now" build renders koath-kui exactly as the mix review's clip did.

## Results

The note starts, median and 90th percentile:

| Voice (notes) | now | round | rounder | long | longround |
| --- | --- | --- | --- | --- | --- |
| FM (2207) | 12.6 / 41.0 | 3.5 / 6.6 | 3.2 / 5.5 | 9.1 / 25.9 | 3.0 / 5.7 |
| Kalimba (90) | 40.6 / 71.3 | 8.1 / 24.7 | 6.4 / 24.1 | 15.8 / 60.8 | 5.8 / 14.1 |
| Knock (178) | 41.6 / 76.1 | 7.7 / 11.8 | 6.0 / 9.3 | 24.3 / 62.4 | 5.7 / 7.8 |

The fidelity scanner (`tools/fidelity.mjs`) found one click in koath-kui (corpus #22) now, ratio 15.9, and none with any other shape. In woth-rul (#14) it found three clicks after FM chord notes now, and none with round.

## Decision

Long loses: a longer exponential ramp keeps a corner, and it delays every note. Longround is no smoother than round for the FM voice, and it is twice as slow. Round and rounder remove the corner and keep the timing within about 1.4 ms of now. They wait for Mikey's ears, in A/B/C clips of three loops (koath-kui, woth-rul and mu-meth). If he picks one, a Build item puts it in `strike`.
