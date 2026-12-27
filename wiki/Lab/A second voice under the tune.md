# A second voice under the tune

**A second voice under the tune** is an experiment on the harmony of Ballad Falls (December 28, 2026). Some loops play a second note under the tune, always a third or always a sixth below. The lab chose that voice for the whole tune at once, with an exact search. The new voice never rubs on the chord, where the fixed third does so on 12 of 100 strong notes. It moves on its own, and it costs almost no time. All goals were met on new seeds. The ears have not judged it.

## The question

Today `harmonize` marks held notes and the ends of phrases in one kind of loop, the style `tide`. The player then adds the note a third or a sixth below in the scale. That voice copies every move of the tune and does not look at the chord. Can a voice that is planned for the whole tune sound smoother and freer?

The yes was fixed beforehand, all of these:

- No more roughness than the better fixed interval, and half its rubs or fewer.
- At least a third of the moves do not go in the direction of the tune.
- The voice steps by at most 3 semitones on average.
- The search gives the same answer as a full count in small cases.
- A loop takes at most 2 percent more time, and gives the same bits on each system.

## The method

Under each note there are up to ten places: the notes of the scale from a minor third to a tenth below. Each place has a cost, and so has each move from one place to the next.

| What costs | How much |
|---|---|
| The interval to the tune: thirds and sixths | 0 |
| Fifth, fourth, tritone | 1.5, 2, 4 |
| Seconds and sevenths, over an octave | 3 to 9 |
| A place outside the chord, on a strong note | 3 |
| A rub on the chord, on a strong note | 6 more |
| Each semitone of distance over 5 | 0.3 |
| A move in the direction of the tune | 0.7 |
| The same, into a bare fifth or octave | 6 more |
| Each semitone of a step over 2 | 0.35 |
| A voice that stands still | 0.5 to 0.8 |

Dynamic programming finds the voice with the least total cost. It goes through the tune once and keeps the best way to each place. Nothing is left to chance.

## Results

2,706 tunes from new seeds. The weights were set on other seeds, where only the cost of distance had to be raised, twice. The judges are not part of the cost, except for the rubs.

| Under the same notes | Fixed third | Search | Fixed sixth | Search |
|---|---|---|---|---|
| Roughness added (Plomp and Levelt) | 0.424 | **0.411** | 0.524 | **0.425** |
| Strong notes that rub on the chord | 11.9% | **0%** | 18.0% | **0%** |
| Strong notes outside the chord | 35.6% | **6.2%** | 40.3% | **6.3%** |
| Moves not in the tune's direction | 0.3% | **42.6%** | 0.3% | **43.1%** |
| Average step, semitones | 2.2 | 2.2 | 2.3 | 2.2 |

- **It fits more notes.** A fixed third has no answer for 20 percent of the notes, because some scales have no third there. The search has one for every note of a tune whose notes are in its scale.
- **The gain in roughness is small** against the third, 3 percent. The large gains are the fit to the chord and the freedom.
- **The search is needed.** The best place under each note, chosen alone, is as smooth, but it jumps 3.6 semitones on average and follows the tune more often.
- **One weakness:** the voice stands still on 28 percent of its moves (23 for the third).
- **It is exact.** It equals a full count in 60 small cases, and the Rust and Python versions agree on all of 1,315 tunes.
- **The time:** 0.3 percent more for a loop, because few loops have a second voice. If each loop had one it would be 1.9 to 2.7 percent, about the limit.
- **The same bits** come from the native build and from WebAssembly, over 5,139 cases.

## For the app

The change is flag 512 of `lab/sound/lab.patch`: `second_voice` in `render.rs`, one new field of a melody note, and one line in the player. Flag 1024 adds the voice to each note of each loop, for a sketch. It needs a code version. Three pairs of files are ready for Mikey's ears.

The same function could serve more than one style. It needs only a finished tune, its chords and its scale.

## Repeat it

`lab/sound/setup.sh`, then `python3 lab/sound/voice.py`. The output is in `lab/results/s8-voice.txt` and `s7-s8-cost.txt`.

## Related pages

- [[Lab]]
- [[Tunes that fit their chords|Lab/Tunes that fit their chords]]
- [[New methods for the composer|Ballad Falls/New methods for the composer]]
- [[Constrained Markov models in music|Background/Constrained Markov models in music]]

## Sources

- The runs of December 28, 2026, with Ballad Falls at commit 00341dd.
