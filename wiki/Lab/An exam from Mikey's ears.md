# An exam from Mikey's ears

**An exam from Mikey's ears** is an experiment on judging the loops of Ballad Falls before he hears them (December 28, 2026). His old answers from listening albums were lost to the programs: the words were kept, but not the loops. The lab found the seeds again, rebuilt the loops as notes with the generator of that day, and let simple measures sit the exam. Two measures of what is new late in a loop put 88 percent of the pairs in his order. The measure used until now, the number of different bars in the tune, gets 67 percent.

## The question

Can a number say which loop "goes somewhere" and which one "loops", as Mikey does? And can one say which place of the chords he will like?

The yes was fixed beforehand. For the first: 80 percent of the pairs in the right order, 5 points more than both baselines, and a chance of 1 in 60 or less. For the second: his side in 10 of 11 pairs. His answers were known when the measures were chosen, but no measure had been computed.

## The answers that survive

| Set | Loops | His answers |
|---|---|---|
| Depth and Depth two, September and October 2026, blind | 14 loops of 16 to 32 bars | "goes somewhere" 9, partly 2, "loops" 3 |
| Phase 2 album, November 2026, blind pairs | 10 pairs; the chords moved an octave in 7 | 6 times one side, 4 times the same |
| Nearer chords, November 2026, blind pairs | 7 pairs, one of them a control | 5 times one side, twice the same |

The codes of the first Depth album were gone, but its eight names were in the queue of that week. They are eight loops of one corpus of the statistics tool (seed 5). All loops now lie as notes in `lab/sound/ears/answers.json`, so that any new measure can sit the same exam in a second. His 181 rankings of mood words are still lost ([[How the words were tested|Ballad Falls/Mood words and vibes/How the words were tested]]).

## Goes somewhere

| Measure, over one pass of the loop | Pairs in his order | By chance |
|---|---|---|
| Bars in the loop (baseline) | 65% | 0.22 |
| Different bars in the tune (baseline) | 67% | 0.15 |
| All news of the tune, in bits | 57% | 0.35 |
| **Late news** | **88%** | 0.004 |
| **Late distance** | **88%** | 0.005 |

- **Late news.** A model learns the tune while it hears it and notes how surprised it is by each step, in bits ([[Expectation and surprise in music|Background/Expectation and surprise in music]]). The measure is the surprise a note in the second half over that in the first.
- **Late distance.** Each two bars of the second half are compared with the nearest two bars before them, over tune, chords and bass. 0 means the same notes, 1 means none in common.

So it is not how much a loop holds that he hears, but whether something new still comes late. Of the three that "loop", the one with the most news had more of it than seven of the nine that "go somewhere".

**A look afterwards**, so not proof: the late distance does not hang on its window (90, 88 and 84 percent with one, two and four bars). It needs all three layers, since the tune alone gives 77 percent. Among the loops of 16 bars, where length cannot help, it gives 94 percent and the bars in the tune 67. The ranks of both winners added give 97.

**On today's generator** the late distance agrees with the generator's own label. Of 299 simple loops of 12 to 16 bars, 37 percent lie at 0.36 or under, where all three of his "loops" were. Of 174 developing ones, 5 percent do. Developing loops of 24 bars lie there in 37 percent, because their last third brings the first part back.

## How the chords sit

| Measure | His side | Size where he heard a difference, and where not |
|---|---|---|
| Chords near the tune | 9 of 10 | 9.4 and 2.6 semitones |
| Chords high | 10 of 11 | 9.8 and 2.6 semitones |
| Little roughness | 10 of 11 | 0.31 and 0.02 |
| Chords move little | 1 of 11 | |

Two measures pass, but this yes is weak. That he likes raised chords was known, and every measure of height had to follow. Roughness, the rubbing of tones that lie close together in the ear ([[Tuning and detuning|Background/Tuning and detuning]]), adds one thing: it tells apart where he hears nothing. In one pair the chords rose by a whole octave and he called both the same. There the roughness had hardly changed.

## Limits

One listener, 14 loops and 17 pairs, and only three loops that "loop". The exam can throw out a bad judge. It cannot prove a good one. The next step is a guess made before he listens: six loops wait for his ears, three that the measures call "goes somewhere" and three "loops". All have 14 to 60 notes in the tune and come from the simple kind, so the present label does not tell them apart.

## For the app

Nothing changes in the app. A session can use the late distance as a check beside `tools/stats.mjs`, or to choose loops for an album. If the six guesses hold, the generator could draw a second time when a loop of 16 bars or more comes out at 0.36 or under. Some loops should still just loop: Mikey said that it is "not a bad thing".

## Repeat it

`python3 lab/sound/ears.py`, and with `today` after `lab/sound/setup.sh`. The output is in `lab/results/s4-ears.txt`.

## Related pages

- [[Lab]]
- [[A tune that grows|Lab/A tune that grows]]
- [[What the ears found|Ballad Falls/What the ears found]]
- [[Listening tests|Background/Listening tests]]

## Sources

- The runs of December 27 and 28, 2026.
- The old history of the balladfalls repo: `docs/ALBUMS.md` at f040b5b, `docs/QUEUE.md` at df4ac42 (item 17) and `docs/BRAIN.md`.
- The generators that he heard: commits 25f0745, d739d79, 14875fe, 58dc3b6, 380ca7f and 686543d there.
