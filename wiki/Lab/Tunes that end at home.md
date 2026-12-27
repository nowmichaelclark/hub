# Tunes that end at home

**Tunes that end at home** is an experiment on the melody of Ballad Falls (December 27, 2026). The generator wants a tune to end on the home note, but drops the wish when the last bar is a rest. Moving one note repairs it: every tune is now written to end at home, up from four in five. Nothing else in the loop changes, except the octave of the chords in one changed loop of eight.

## The question

The last bar of a tune is shifted so that its last note is the home note. A phrase may rest in its last bar, and when that happens to the closing bar, no other bar takes over ([[New methods for the composer|Ballad Falls/New methods for the composer]]).

The yes was fixed beforehand: 93 percent of the tunes end at home, the other layers stay the same in 95 percent of the loops, and the new ends rub on the chord no more often than the old ones.

## Three ways to move

The rule runs once, after the tune is written and only if its closing bar rested. It draws no random number, so all that follows is the same. It was tried on the whole last bar, on the whole bar by the shortest way, and on the last note alone.

## Results

The same 3,000 seeds; 2,439 loops have a tune of two or more phrases.

| | Written end at home | Last note heard at home | Leap into the change | The chords changed octave too |
|---|---|---|---|---|
| Now | 80.5% | 66.9% | | |
| The whole bar moves | 100% | 80.1% | 5.2 semitones | 163 loops |
| **Only the last note moves** | 100% | 80.1% | 4.6 semitones | 65 loops |

- **513 tunes change,** by one note in most. The generator takes as long as before.
- **The new ends fit the chord better.** 19 percent of them lie a semitone from a note of the chord, against 24 percent of the old ends at home.
- **The chords follow the tune.** They sit in the octave that keeps them away from the middle of the tune. A moved bar moves that middle, and near the limit the chords jump by an octave. One moved note does it much less often. Using the tune as first drawn for that choice would end it.

## Why some tunes still do not

This also answers a question that the first test left open. A fifth of the tunes are still not heard to end at home, for two good reasons:

- In 342 loops the tune's layer leaves before its end. The home note is written, but nobody hears it. That is the arrangement.
- In 143 loops a borrowed or sliding chord bends the note by a semitone, so that it fits the chord.

## For the app

**Overtaken** by a rule that looks at the end that sounds: 91.5 percent heard at home, and no other layer changes ([[Endings that are heard|Lab/Endings that are heard]]). Take that one.

The change is flag 17 of `lab/sound/lab.patch`, in `melody.rs`. It needs a code version. Whether a tune that floats is a fault at all is Mikey's call; three pairs of files went to him.

## Repeat it

`lab/sound/setup.sh`, then `python3 lab/sound/notes.py`. The output is in `lab/results/s2-s3-notes.txt`.

## Related pages

- [[Lab]]
- [[New methods for the composer|Ballad Falls/New methods for the composer]]
- [[Structure in generated music|Background/Structure in generated music]]

## Sources

- The runs of December 27, 2026, with rustc 1.99.0 for Ballad Falls and 1.100.1 for Broken Friends.
