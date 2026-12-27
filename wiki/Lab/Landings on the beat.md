# Landings on the beat

**Landings on the beat** is an experiment on how Bent Fables bends a scene to its music (December 27, 2026). People feel a movement as in time when it ends on the beat, not when it starts there. So a rule that prefers landings to starts looked like a sure gain. On the 364 scenes of the repo it gained nothing. The rule of today stays.

## The question

`beat.rs` looks for sudden changes of speed and bends the clock a little so that they fall on half beats. It treats a start like a landing. The idea from [[New methods for motion|Bent Fables/New methods for motion]] was to give a start a third of the weight. The yes was fixed beforehand: more landings within 50 ms of a half beat, with no more bending than now.

## How it was tested

The rule was written again in Python and run over all scenes: at the tempo of their own music, and at 72, 90, 108 and 126 beats a minute. A second change replaced the search, which takes the hits in order, by one that finds the best set of hits that the clock allows (at most 12 hits, checked in every combination that matters).

## Results

| Four tempos, 7,606 landings | Landings in time | Starts in time |
|---|---|---|
| Not bent | 32.5% | 32.4% |
| **The rule of today** | 66.9% | 75.8% |
| Starts weigh a third | 65.4% | 43.9% |
| The hits of today, best set | 67.1% | 76.0% |
| Starts weigh a third, best set | 66.2% | 43.4% |

At the scenes' own tempo the picture is the same: 83.2 percent of the landings now, 81.1 and 82.5 percent with the change.

**Why it fails.** A landing and a start hardly ever compete for the same place. The clock has room for both, so a lower weight only throws the starts away. What keeps a landing off the beat is the limit on how much the clock may bend, and the better search shows that this limit is already used well.

## For the app

Nothing to change. The study behind the idea still holds for a person who sets keys by hand: the end of a movement belongs on the beat ([[Timing of natural movement|Background/Timing of natural movement]]).

## Repeat it

`python3 lab/motion/beat.py` with the path of the Bent Fables repo. The output is in `lab/results/m2-beat.txt`.

## Related pages

- [[Lab]]
- [[New methods for motion|Bent Fables/New methods for motion]]
- [[Timing of natural movement|Background/Timing of natural movement]]

## Sources

- The runs of December 27, 2026, on Bent Fables at commit 50ce9c1: `src/beat.rs` and all files in `scenes/`.
