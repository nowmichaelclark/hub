# All the winners at once

**All the winners at once** is an experiment on the music of Ballad Falls (December 28, 2026). Several changes had each won or nearly won a test of their own. The lab first added the missing piece, a last chord that lets the tune come home. Then it turned everything on together, on loops and long pieces that no test had used. None of the changes undoes another. In long pieces, 91 to 95 percent of all tunes then end at home. About 1 in 100 of their notes on the beat rubs on the chord, or fewer. Two limits were missed: the repeats by a hair, and the time of the sections in long pieces. A later round made the sections faster with the same notes, and that limit now holds.

## The last chord

In 14 percent of the loops the home note rubs on the chord under the end of the tune ([[Tunes that fit their chords|Lab/Tunes that fit their chords]]). Moving the tune alone cannot help there. The smallest cure is in the chord. Each of its notes that lies a semitone from home moves to home. A chord G, B, D before the home note C becomes G, C, D. It keeps its place, its length, its bass and most of its pull. The bass and the bells under it follow the same rule.

The rule acts only where the chords go round once with the tune, and only if home would rub. It changes the chords of 10 percent of the loops.

The yes was fixed beforehand. The table shows 3,000 new seeds, judged by what sounds and not by what was planned.

| | Now | End and bars | With the last chord | Goal |
|---|---|---|---|---|
| Ends at home, as heard | 67.2% | 86.7% | **93.6%** | 93% |
| Ends that rub on what sounds | 10.0% | 5.3% | **2.2%** | half |
| Strong notes that rub on the chord | 7.9% | 1.8% | 1.8% | 1.5% |
| Bars that repeat an earlier bar | 62.9% | 58.8% | 57.8% | 57.9% |

So the ending is solved, and two goals were missed by a hair. The rest of the rubs sit mostly in tunes that drift against their chords and are left alone. The last bar could also move whole at the cost of a rub. Then the repeats lose only 3 points, but the rubs go to 2.2 percent. That was tried on the seeds of the search and not taken.

## All together

The changes: the tune that grows, the heard end, bars that fit, the last chord, and the second voice. The second tunes of a long piece now get the same care as the first.

**In loops** each change does as much with the others as alone. Without the bars, 7.6 percent of the notes rub. Without the chord, 5.3 percent of the ends rub. Without the end, 68.5 percent come home.

**In long pieces** the gain is larger, because the later tunes had more faults than the first one. 453 pieces of 256 bars:

| | Notes on the beat that rub | Ends at home |
|---|---|---|
| The loop's own tune, now | 11.0% | 72% |
| Its answers, now | 8.2% | 58% |
| The second theme, now | 7.8% | 64% |
| The grown tunes, alone | 9.0% | 52% |
| **The four kinds, all changes on** | **0.4 to 0.9%** | **91 to 95%** |

The longest time on the same bars stays as short as with the growing tune alone: 82 s, where it is 192 s now. Pieces of 64 and 1,024 bars gave the same picture.

**The time.** A loop takes 1.05 times as long to make. The last chord costs nothing. The sections of a long piece take 1.25 times as long at 64 bars and 1.5 times at 256 bars, for the average section. The goal was 1.42 at most, so this one fails. The growing tune alone takes 1.19 and 1.37 of it.

**The time, one round later.** The profile showed where it went: finding a note in its octave with the remainder of a floating number, which is slow. With whole numbers and one pass over the chords, every note of 5,139 stored loops and 600 long pieces stayed the same. The sections now take 1.24 times as long at 64 bars and 1.25 at 256 with the clean patches, so the limit holds. A loop takes 0.95 of today's time. Single pieces with many new tunes still take up to twice as long.

**The same bits** come from the native build and from WebAssembly in all 5,139 cases, and with everything off all goldens stay.

**The project's own checks.** Its tool for long pieces, `longform.mjs`, plays 48 wandering pieces and 16 arcs. With all changes on, it keeps every check that the code of today keeps. Three checks fail in both, as before. The project's counts over 2,000 loops hardly move: steps and repeats are 72.0 percent of the tune's moves, where they were 72.6.

## What the app's own tests found

The lab had checked the notes, the stored results and the long pieces. It had not run all tests of the app with the changes on. When it did, one round later, five tests of special loops failed. Three were real faults of the last chord and the end:

- **Chords opened in fifths.** The turned note could be the fifth of the chord, and an open chord without its fifth is a tritone. Now the chord turns first and is opened after.
- **Chords that hold a color.** The turn could take the only chord that can hold one. Such a loop now keeps its chord.
- **Tunes over borrowed chords.** The end could leave the scale of the chord under it. Such an end now stays.

The two others belong to the growing tune. Its notes came 6 ms later after a jump into a long piece, because its making took one step more. It now takes one step less. One test also expects today's single tune and had to learn about the grown one.

The balance lock of the app, 22 averages over 10,000 loops, found one more. The smoother chords ([[Chords that stay near|Lab/Chords that stay near]]) lay under five semitones from the tune in 7.4 percent of the loops, 4.4 today. Now a loop keeps its chords as drawn where that would happen, and it is 4.8. With every change on it is 6.0.

After the cures, 93.1 percent of the tunes end at home and 2.2 percent of the ends rub, still inside the goals. The seeds of Mikey's pack did not change.

## For the app

The flags of `lab/sound/lab.patch` are 64, 128, 256, 512 and 2048, together 3008. They need a code version, and Mikey's ears decide. One short pack of five files, four minutes in all, takes the place of the earlier sets. Its first file has the bars, the end and the last chord together.

[[Patches for the music|Ballad Falls/Patches for the music]] has one patch for each change, without flags, and the steps for a session of the app.

## Repeat it

`lab/sound/setup.sh`, then `python3 lab/sound/together.py 17` and `python3 lab/sound/pieces.py`. The pack comes from `lab/sound/pack.py`. The output is in `lab/results/`, in `s9-s10-together.txt`, `s10-cost.txt` and `s10-longform.txt`, and the later times in `s11-sections.txt` (`lab/sound/sections.py`).

## Related pages

- [[Lab]]
- [[Tunes that fit their chords|Lab/Tunes that fit their chords]]
- [[Endings that are heard|Lab/Endings that are heard]]
- [[A tune that grows|Lab/A tune that grows]]
- [[A second voice under the tune|Lab/A second voice under the tune]]
- [[New methods for the composer|Ballad Falls/New methods for the composer]]

## Sources

- The runs of December 28, 2026, with Ballad Falls at commit 00341dd.
