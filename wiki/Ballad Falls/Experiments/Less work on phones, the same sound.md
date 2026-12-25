# Less work on phones, the same sound

**Less work on phones, the same sound** is a lab test of 25 December 2026 (queue item 142). It asked whether [[the core|Ballad Falls/The core]] can render at full quality with at least 5% less work while every sample stays the same. It is one of the [[Experiments|Ballad Falls/Experiments]], and it follows [[Speed on phones|Ballad Falls/Speed on phones]]. It lost: every sample stayed the same, but the work fell by 4.0%.

## The hypothesis

Two parts of the core looked as if they did more work than they had to. If both were made cheaper, the player's time for a block of audio would fall by at least 5% at full quality. One changed sample, or a smaller saving, and the idea loses. Because the sound must not change, the test did not need Mikey's ears.

- **The saturator.** At full quality the master runs its [[saturation|Background/Tape and vinyl character]], a soft distortion that adds warmth, at twice the sample rate, to keep [[aliasing|Background/Aliasing]] down. That needs a step up in rate before it and a step down after it (`core/src/resample.rs`). Lite does not use this.
- **The envelopes.** Each curved segment of an envelope works out its step from sample to sample again in every block, although the step does not change within a segment (`core/src/param.rs`, `Param::fill`).

## The three changes

They are three commits on the branch `lab/142-phone-work` in the Ballad Falls repo, from `main` at ba80479. The branch never merges.

- `58020fc`: the step up in rate sums four outputs at a time.
- `a37e7d9`: the fast Fourier transform (FFT) in the step down takes its reordering from a table and runs over split slices.
- `f2c14c1`: each envelope segment's step is worked out once and kept.

## The same samples

Each change alone, and all three together, gave the same hashes as ba80479 on the [[WebAssembly|Background/WebAssembly]] player: on the 21 [[golden lists|Ballad Falls/Measures and checks]] in mono and stereo, and on corpus 20261009, loops 0 to 39, at 45 seconds each, in full mono, full stereo and lite. All three together also matched on native x86_64, in the `loops`, `stereo` and `player` parts of the core baseline, and in the core's tests. The other golden targets and the `voices` and `refusals` parts of the baseline were not run.

## The time for a block

The times come from a cloud machine (4 virtual Xeon cores at 2.1 GHz, Node 22.24.0), not from a phone. `tools/lab142-bench.mjs`, on the lab branch, plays each loop on each build in turn and keeps each block's least time. This is the main run, at full quality, on 12 loops of 45 seconds with 9 runs each:

| Build | Microseconds a block | Change |
| --- | --- | --- |
| ba80479 | 94.6 | |
| a copy of ba80479, as a control | 94.6 | +0.1% |
| both saturator changes | 91.3 | -3.4% |
| all three changes | 90.7 | -4.0% |

The control stayed within 0.8% on every loop, so the saving is real. Loop by loop it was 2.2% to 6.2%, and 2 of the 12 loops reached 5%. An earlier pass with 5 runs and no control gave 4.6% for all three, but its single loops swung by up to 9%, so the main run decides. On lite, no gain was shown: the results were inside the noise.

## Why it fell short

An instruction count (callgrind, native, 6 loops of 20 seconds) shows where the work is. The saturator took 39% fewer instructions, from 4.63 to 2.82 billion. But it was only 11% of a render, so the whole run fell by 5.0%, from 41.06 to 39.01 billion. Fewer instructions did not turn into the same share of time.

The envelopes had little to give. A block must still work out its first value with `pow` or `exp`, or the samples would change. Only the call for the step goes away, and that is under 0.5% of the instructions.

## Decision

The idea loses by its own rule, and nothing goes in the app. The three changes are exact, so a later item can take them from the branch. They add 2.7 KB to the WebAssembly file. No phone was measured, because the test on Mikey's Moto was only for a win.

One lead is left. `Param::fill` is 9% of a full render with what it calls, and most of that is its loop over the samples, not the step. The loop checks at every sample whether the segment has ended. Working out the segment's last sample once could save that check. It is a line in `docs/inbox.md`, and nobody has measured it.

## Sources

- The lab's note, `docs/notes/142-lab-result.md`, in the balladfalls repo at `main` (e621bc2, 25 December 2026).
- The branch `lab/142-phone-work`, at f2c14c1.
- Pull request #125 (the result).

## See also

- [[Speed on phones|Ballad Falls/Speed on phones]]
- [[Measures and checks|Ballad Falls/Measures and checks]]
- [[A gentler FM attack|Ballad Falls/Experiments/A gentler FM attack]]
- [[Low-end Android as a target|Background/Low-end Android as a target]]
