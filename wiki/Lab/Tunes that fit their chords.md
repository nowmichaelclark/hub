# Tunes that fit their chords

**Tunes that fit their chords** is an experiment on the melody of Ballad Falls (December 28, 2026). In today's loops, 11 of 100 strong notes of the tune lie a semitone from a note of the chord. The lab tried an exact method that draws tunes under rules. It works as its papers say, but the tunes lose their repeats. A much plainer rule did better: each bar keeps its figure and moves whole to the nearest place where it fits. That leaves fewer than 1 note in 100, and every repeat stays.

## The question

A chain with a memory of a few notes can draw a tune under rules, with no trial and error. [[Constrained Markov models in music|Background/Constrained Markov models in music]] shows how. Can it make tunes that end at home and do not rub on their chords, without losing what the tunes are now?

A note is strong here if it starts on a beat or lasts at least a beat. It rubs if it lies a semitone from a note of the chord and is not in the chord.

The yes was fixed beforehand, all of these:

- 93 percent of the tunes end at home as heard.
- The rubs fall to a quarter.
- Bars that repeat an earlier bar, moved or not, fall by at most 5 points.
- What is still new late in a loop stays nearly the same.
- A loop takes at most 10 percent more time, and gives the same bits on each system.

## The ways

- **A, every note drawn anew.** The chain learned steps along the scale from 3,000 other tunes of the generator, with a memory of up to three steps.
- **B, repair.** Only a note that breaks a rule and its two neighbors are drawn anew.
- **Bars that fit.** This way was added after A and B had failed. Each bar moves along the scale by at most four steps, to the place with the fewest rubs. Among equal places the nearest wins. The rhythm and the figure stay. A tune whose length drifts against the chords is left alone, because each pass meets other chords.
- **Bars that fit, then the heard end.** The rule of [[Endings that are heard|Lab/Endings that are heard]] comes after it.

A fourth way drew the moves of all bars at once with the exact method. It was no better than taking bar after bar.

## Results

2,437 tunes from 3,000 seeds. A second set of 2,452 tunes from other seeds gave the same picture.

| | Ends at home | Strong notes that rub | Bars that repeat | New late (distance) |
|---|---|---|---|---|
| Now | 66.9% | 10.9% | 63.5% | 0.485 |
| The heard end alone | 91.5% | 10.7% | 59.6% | 0.487 |
| A, all drawn | 92.2% | 1.6% | **20.7%** | 0.527 |
| B, repair | 92.2% | 0.7% | **44.8%** | 0.493 |
| **Bars that fit** | 65.8% | **0.7%** | **63.5%** | 0.488 |
| **Both** | 86.1% | **0.6%** | 59.4% | 0.490 |

- **The exact method is right, and still the wrong tool.** Its odds agree with a full count of 52,915 small tunes. It follows each rule wherever a way exists. But a chain knows only the last few notes, so it cannot know that bar 5 should repeat bar 1.
- **Bars that fit** change 54 percent of the tunes and no other layer. Over all passes of a loop the rubs go from 11.8 to 1.6 percent.
- **No way reaches the 93 percent.** In 14 percent of the loops the home note itself rubs on the last chord, so the two rules cannot both hold. Only another last chord could help, and that is a choice for the ears.
- **Leaps and steps** stay as they are (2.7 semitones on average, 2.6 now).
- **The measure of what is new late** rests on only 14 loops that Mikey judged ([[An exam from Mikey's ears|Lab/An exam from Mikey's ears]]). It says only that nothing gets worse.

| Time, a loop is 1 | |
|---|---|
| Bars that fit | 1.05 |
| A, for a tune of 24 notes | about 4 (1 ms) |
| B, for each repair | about 1.6 |

Native and WebAssembly give the same bits, for the exact method and for the bars. With the change off, all 5,139 generation goldens stay the same.

## What the numbers do not say

Six in ten of the rubs lie a semitone under a chord note, as the seventh does in a major seventh chord. Many people like that sound, and lo-fi music is full of it. The other four lie a semitone over a chord note, the kind that lessons on harmony tell a player to avoid. The app has a rule of its own against that second kind, but only for the second tune of a loop. So the fair question for the ears is whether a loop without rubs sounds cleaner or duller. Three pairs of files are ready.

## For the app

The change is flag 256 of `lab/sound/lab.patch`: `fit_bars` in `render.rs`, about 90 lines, called in `finish_part` before the end is set. It needs a code version, and Mikey's ears decide first.

**The lesson.** Give a rule the largest piece that can still obey it. Moving notes breaks the figures. Moving bars keeps them, and nine places to choose from are enough.

## Repeat it

`lab/sound/setup.sh`, then `python3 lab/sound/chain.py` and `python3 lab/sound/fit.py`. The exact method in Rust is `lab/sound/chain`. The output is in `lab/results/`, in the files that start with `s7`.

## Related pages

- [[Lab]]
- [[Endings that are heard|Lab/Endings that are heard]]
- [[A second voice under the tune|Lab/A second voice under the tune]]
- [[New methods for the composer|Ballad Falls/New methods for the composer]]
- [[Constrained Markov models in music|Background/Constrained Markov models in music]]

## Sources

- The runs of December 28, 2026, with Ballad Falls at commit 00341dd.
