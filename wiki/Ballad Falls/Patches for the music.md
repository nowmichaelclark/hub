# Patches for the music

**Patches for the music** says how a session of Ballad Falls can take changes to tunes, chords and long pieces. The [[Lab]] of this wiki tested them. There is one patch for each thing that Mikey may say yes or no to, and one more that only saves time. The lab does not touch the app's repo. The patches fit `nowmichaelclark/balladfalls` at commit 00341dd, which was still the newest commit on December 28, 2026.

**Mikey decides first.** Each change waits for his answer to a short pack of five files. Take only the patches that he said yes to. Patch 0 needs no answer, because it changes no note.

## The patches

They are in `lab/sound/ready/` in this wiki's repo. The numbers give the order.

| Patch | What the listener hears | File of the pack | More |
|---|---|---|---|
| `0-faster.patch` | Nothing. The same notes in less time | none | below |
| `1-ending.patch` | The last note of the tune is the home note in 93 of 100 loops, 68 now. In 10 of 100 loops the last chord changes a note to let it in | 1, with patch 2 | [[All the winners at once|Lab/All the winners at once]] |
| `2-bars.patch` | Strong notes of the tune that rub on the chord fall from 12 in 100 to under 1. The figure of each bar stays, but whole bars move | 1, with patch 1 | [[Tunes that fit their chords|Lab/Tunes that fit their chords]] |
| `3-under.patch` | In the 3 loops of 100 whose tune has a second voice, that voice fits the chords | 4 | [[A second voice under the tune|Lab/A second voice under the tune]] |
| `4-grow.patch` | The tune of a long piece changes by small steps and comes home. Single loops stay | 2 | [[A tune that grows|Lab/A tune that grows]] |
| `5-leading.patch` | Chords change with fewer jumps of the top note. Half of the loops stay | 5 | [[Chords that stay near|Lab/Chords that stay near]] |

- **Any mix works.** All 64 sets of the six patches were built. Each set applies in the order of the numbers. It gives the same notes as the lab's own build with the same changes, in 500 loops and 120 long pieces.
- **Patch 4 wants patch 1.** Alone, only half of its later tunes end at home. With patches 1 and 2 it is 91 to 95 of 100.
- **Small changes in the text of the code are fine.** `git apply --3way` merges them.

## Do old codes sound different?

- **Codes made with 1.0 (version 2) stay as they are.** Each patch begins with a check of the loop's version, and the new notes start at version 3. The test `frozen-codes` holds this, and it would fail without the check. All 64 sets were compared with the app of today on loops of version 2: no difference.
- **Codes made since 1.0 on the open version 3 change.** The app's rule allows that until a release closes version 3 (`data/codes.txt`).
- **A new loop drawn from the same seed** sounds different where the change applies.
- **After a release** that closes version 3, a patch that comes later has to raise its number. That is `SINCE` at the top of the new file, or `GROWS_SINCE` in `longform.rs` for patch 4. `newest` in `data/codes.txt` moves with it.

If Mikey wants an improvement in old loops too, his decision of November 10 allows it, but the frozen codes of November 25 do not. That is a new decision, and only his.

## Steps

1. Read which patches have a yes, and take `0-faster.patch` with them.
2. In the root of the app's repo, run `git apply --3way` with each patch, lowest number first.
3. Run the new test of each patch: `cargo test --test ending`, `bars`, `under`, `grow` or `leading` in `core/`. Each one counts in 1,500 loops or more what the change does, and that a loop of version 2 stays.
4. Update the stored results that are meant to move. Three files are enough, each with its own tool:
   - `node tools/gen-golden.mjs` for `core/golden/generation.hashes`, which the tests `codes`, `generation` and `dummy` read too;
   - `node tools/dials.mjs --write-scale` for `test/dial-scale.json`;
   - `node tools/stats.mjs --write-baseline` for the balance lock, after a look at what moved (next section).

   The stored hashes of the sound (`node tools/baseline.mjs --update`) and the lists of `core/golden/` that render loops move as well. The lab did not run those.
5. Go through `/finish` as for any item that moves what a loop plays. That includes the `longform` check in CI, and the balance lock.
6. Bump `BUILD` and `CACHE`, build `js/dlplayer.wasm`, and name two loops to hear in `docs/DONE.md`.

One pull request for patches 0, 1 and 2 together is sensible, since the pack plays 1 and 2 as one change. The others can each have their own.

## What the app's own checks said

The lab ran the app's tests in Rust and in Node with the patches in, and its first try failed some. Three special kinds of loop had rules that the lab had not known, and the smoother chords came too near to the tune. All of that is cured in the patches here ([[All the winners at once|Lab/All the winners at once]] tells it). Now:

- **All tests pass** with all six patches once the three files above are made new. Without that, only the tests that read them fail. The same holds for each patch alone in the 423 tests in Rust.
- **Two tests hold a stopwatch:** `every_block_passes_its_kit` and `a_section_costs_the_same_at_one_and_at_a_billion`. They failed at times while the computer did other work, also with patch 0 alone, and passed on a quiet one.
- **`frozen-codes` passes** with nothing made new.
- **The test `themes` changes with patch 4.** It said that a unit of the first theme always plays the loop's own tune. The patch lets it be the grown tune as well.
- **The balance lock moves**, as expected, in the figures below. The pull request has to say so.

| Figure of the balance lock, 10,000 loops | Today | Patch 1 | Patch 2 | Patch 5 | All | May move by |
|---|---|---|---|---|---|---|
| Span of a tune, in semitones | 10.20 | **10.45** | 10.41 | 10.20 | **10.59** | 0.21 |
| Bars that share the contour | 49.4% | **48.0%** | **50.5%** | 49.4% | **48.6%** | 0.8 |
| Bars that quote the figure as heard | 62.2% | **60.2%** | 62.1% | 62.2% | **59.2%** | 1.1 |
| Loops with chords under 5 semitones from the tune | 4.4% | 4.7% | 5.2% | 4.8% | **6.0%** | 0.9 |

Bold is over the limit. Patches 0, 3 and 4 move none of them. The last row is a guard that keeps the chords out of the tune's way, so look at it if more changes come.

## The cost

Measured in the cloud with the example `labsec`, the same 60 seeds for each build, each build with patch 0. Only the ratio to the app of today counts.

| Build, always with patch 0 | A loop | Sections, 64 bars | Sections, 256 bars |
|---|---|---|---|
| Patch 0 alone | 0.94 | 1.00 | 1.00 |
| With 1, 2, 3 or 5 | 0.93 to 0.97 | 0.99 to 1.01 | 0.98 to 1.00 |
| With 4, the growing tune | 0.94 | 1.22 | 1.23 |
| All | 0.95 | 1.24 | 1.25 |

Until December 28 the growing tune broke its limit of 1.42 at 256 bars. Three places in the code divided floating numbers to find a note in its octave, which is slow. Whole numbers do the same with the same bits, and patch 0 brings them. A loop now takes a little less time than today, even with every change on.

## What still needs a phone, and ears

- **A phone.** No time here comes from a phone. A new loop and the next section of a long piece are made while the music plays. Listen for gaps on the weakest phone with a piece of 256 bars. The mix and the voices do not change, but patch 3 can make a voice sound under more notes than now. The app's baseline gives its cost.
- **Ears.** The pack has one example of each change. Before a release, an album of ten loops made with the chosen patches shows what an example cannot.
- **Android and Lite** use the same generator, so the notes are the same there.

## Related pages

- [[New methods for the composer|Ballad Falls/New methods for the composer]]
- [[Measures and checks|Ballad Falls/Measures and checks]]
- [[Long pieces|Ballad Falls/Long pieces]]
- [[Lab]]

## Sources

- The runs of the lab from December 27 to 28, 2026.
- In the repo `nowmichaelclark/balladfalls` at commit 00341dd: `data/codes.txt`, `docs/DECISIONS.md`, `test/frozen-codes.test.mjs`, `tools/gate.sh`, `.claude/skills/finish/SKILL.md` and `core/src/generator/`.
