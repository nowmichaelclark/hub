# Chords that stay near

**Chords that stay near** is an experiment on the harmony of Ballad Falls (December 27, 2026). Each chord was put into the inversion nearest to the chord before. The chords then move 15 percent less in ordinary loops, not 30 percent as the hub had claimed. Half of the loops do not change at all. It is a small gain, and only worth a code version if Mikey likes the sound.

## The question

[[New methods for the composer|Ballad Falls/New methods for the composer]] found that the notes of the chords move by 1.75 semitones at each change, where 1.07 would do. The yes was fixed beforehand: 1.3 or less in the generator itself, fewer jumps of the top note, the same register, and no other layer touched.

## Where the rule has to sit

The first version chose the inversion where the chord is made. It gained almost nothing (1.64). Later on, the generator moves the chords away from the tune, and for less than an octave it takes only the top notes of each chord down. That undoes a careful choice. The rule works only after that step, at the end of `render.rs`.

## Results

The same 3,000 seeds, semitones for each note at each change.

| Kind of loop | Loops | Now | Nearest |
|---|---|---|---|
| Plain chords | 2,104 | 1.36 | 1.16 |
| Borrowed or sliding chords | 395 | 1.70 | 1.69 |
| Opened in fifths | 346 | 4.10 | 3.99 |

- **The big number came from another place.** One loop in eight opens its chords in fifths, a choice of its own that spreads them wide. Those loops pulled the average up, and no inversion helps them.
- **Jumps of the top note** by five semitones or more fall from 12.1 to 7.9 percent of the plain loops.
- **The register stays** within half a semitone, and crowded low notes are as frequent as before. But the average hid a fault: in 3 of 100 loops the chords came nearer to the tune than the app allows itself. A later round cured it, and such a loop keeps its chords as drawn. Drums, bass and tune do not change.
- **One loop in ten moves a little more.** Each chord looks only at the one before, so the way back to the first can get longer.
- **The time** to make a loop grows by about 1 percent.

## What the first test got wrong

It measured all loops together and searched each loop on paper, without asking where the movement comes from. Splitting the loops by kind takes one line and changes the verdict.

## For the app

A clean patch is ready ([[Patches for the music|Ballad Falls/Patches for the music]]). In the lab the change is flag 2 of `lab/sound/lab.patch`. Verdict: not worth a code version for the numbers alone. Three pairs of files with the largest changes went to Mikey.

## Repeat it

`lab/sound/setup.sh`, then `python3 lab/sound/notes.py`.

## Related pages

- [[Lab]]
- [[New methods for the composer|Ballad Falls/New methods for the composer]]
- [[Geometry of chords|Background/Geometry of chords]]

## Sources

- The runs of December 27, 2026, with rustc 1.99.0 for Ballad Falls and 1.100.1 for Broken Friends.
