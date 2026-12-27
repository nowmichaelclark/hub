# Endings that are heard

**Endings that are heard** is an experiment on the melody of Ballad Falls (December 28, 2026). An earlier test wrote every tune to end on the home note, but only four in five were heard to do so ([[Tunes that end at home|Lab/Tunes that end at home]]). A simpler rule looks at the end that sounds. It brings the heard endings from 67 to 91.5 percent, moves one note and touches no other layer. The goal was 93, so it misses by a little.

## The question

The layer of the tune often leaves before the tune is over, and a borrowed chord can bend the last note. Can the last note that sounds be the home note, whatever happened before?

The yes was fixed beforehand: 93 percent or more heard at home, no more ends that rub on their chord, no other layer changed, a move of at most 7 semitones, and at most 2 percent more time.

## The rule

When the layers have come and gone and the chords are spelled, find the last note of the tune that sounds. If it is not the home note, move it to the home note next to it. If that would lie a semitone from a note of the chord, and the chord does not hold the home note, leave it.

## Results

The same 3,000 seeds as before; 2,439 loops have a tune of two or more phrases.

| | Heard at home | Ends that rub on the chord | Tunes changed | Other layers changed |
|---|---|---|---|---|
| Now | 66.9% | 24.6% | | |
| The written end moves (the earlier test) | 80.1% | 23.8% | 519 | 67 loops |
| **The heard end moves** | **91.5%** | 22.7% | 600 | none |
| Both | 92.1% | 23.4% | 703 | 67 loops |

- **It misses its goal by 1.5 points.** The 8.5 percent that are left are tunes where the home note would rub on the chord. Only a change of the chord could bring them home.
- **It is the better rule of the two.** It comes after everything else, so the chords cannot follow the moved note and change their octave.
- **The move is small:** 3 semitones in the middle case and 6 at most.
- **A loop takes as long to make** as before (1.004 times).

## For the app

The change is flag 128 of `lab/sound/lab.patch`: one function of 30 lines in `render.rs`, called in `finish_part`. Use it in place of flag 17. It needs a code version, and Mikey's ears decide first: three pairs of files with tune endings wait for him, and they test the same thing.

## Repeat it

`lab/sound/setup.sh`, then `python3 lab/sound/ends.py`. The output is in `lab/results/s6-ends.txt`.

## Related pages

- [[Lab]]
- [[Tunes that end at home|Lab/Tunes that end at home]]
- [[New methods for the composer|Ballad Falls/New methods for the composer]]
- [[Structure in generated music|Background/Structure in generated music]]

## Sources

- The runs of December 27 and 28, 2026, with Ballad Falls at commit 00341dd.
