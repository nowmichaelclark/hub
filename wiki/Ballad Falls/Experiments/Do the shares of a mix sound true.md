# Do the shares of a mix sound true

**Do the shares of a mix sound true** is a lab test of December 2026 (queue item 152). A listener can ask for several mood words with weights, for example half *glacial*, 30% *merry* and 20% *happy*. The test asked if the music then holds those words in those amounts, and tried to make it so. It is one of the [[Experiments|Ballad Falls/Experiments]], and it follows [[Several ways for each word|Ballad Falls/Experiments/Several ways for each word]].

**The result, as of 25 December 2026.** Today's mixes do not hold their shares. When each word gets its share of the track's time, they do, by the lab's own ruler. On 200 unseen mixes the error falls from 31 points to 4. The order of the words is right in 95% of tracks, against 14% today. A plainer form with nothing to choose reaches 9 points. Whether such a track is one piece is open. Its parts sound about as far apart as separate loops of one word, and a second phase brought them only a little closer. Mikey has not heard it yet.

## The question

Mikey asked it on 25 December 2026: "Does a track that is 20% mood X, 30% mood Y and 50% mood Z actually sound like that? If not let's run lots of tests and tweaks and iterate again and again until we get it very good".

The test used the ten pilot words. Each has four or five "ways", which are small recipes written as requests. The splits were 50/30/20, 60/30/10, 70/30, 40/30/30 and equal parts. The plan, the target and a set of unseen word groups were written before any result.

## A ruler for shares

A share needs a meaning before it can be measured. Here it is the part of a track's evidence for a word, over its time. The ruler reads the track about 8 seconds at a time. For each piece it asks how much it resembles the lab's own picture of each asked word, or of no word. Half of the ruler reads the rendered sound, and half reads the notes. Both are forests of decision trees, taught on loops whose words were known.

So the ruler can say "as merry as our merry". It cannot say that a listener agrees.

It was proved on 1,000 known mixes, built from loops that it had never met:

| Test | Error in points | Largest word right | Full order right | Slope |
|---|---|---|---|---|
| known mixes, sound and notes | 5.3 | 89% | 77% | 0.87 |
| known mixes, the notes alone | 4.9 | 90% | 80% | 0.88 |
| known mixes, the sound alone | 14.7 | 69% | 45% | 0.60 |
| the control: the ways dealt to random words | 26.5 and 27.3 | 42% | 19% and 14% | 0.02 and 0.06 |

The error is the mean distance between the asked share and the measured share of a word. The slope says how far the measured share moves when the asked share moves by one point. A perfect ruler has an error of 0 and a slope of 1.

Two weak sides matter. The sound alone is a much rougher judge than the notes. And the ruler cannot read a blend. On loops whose musical parts belonged to different words, it was 23.4 points off, and guessing equal shares is 20.7 off. So this study cannot say if a blend inside one loop works. It can only judge words that take turns in time.

## Today

500 tracks were asked for with weights, as the app does it now, and compared with loops where no word was asked at all.

| | Today | No word at all |
|---|---|---|
| Error in points | 32.2 | 33.3 |
| Largest word right | 55% | 53% |
| Full order right | 13% | 7% |
| Words lost (under a third of their share) | 42% | 41% |
| Slope | 0.39 | -0.06 |

So today's weights do push the music, but weakly. On average, 50/30/20 reads as 41/30/30 and 60/30/10 as 44/31/25. A single loop is mostly luck. *Adventurous*, *happy* and *joyful* were lost most often. The reason is the one that item 148 found: a mix is an average, and an average of several words is close to no word.

## The rounds

Each round had one idea, a prediction and a measurement. Every figure is from tuning mixes, and the error is for sound and notes together.

| Round | Idea | Error | Sound alone | Kept? |
|---|---|---|---|---|
| | today | 32.2 | 34.4 | |
| 1 | whole musical parts dealt by the shares | 27.4 | 34.4 | no |
| 2 | 40 loops of round 1, keep the nearest by the notes | 14.4 | 32.4 | no |
| 3 | the share as time | 10.6 | 19.5 | yes |
| 4 | round 3, with the main word's instruments throughout | 10.6 to 12.0 | 22.0 to 23.7 | no |
| 5 | clear ways only, and loops that get along | 4.7 | 18.1 | partly |
| 6 | round 5 without shared instruments, the tune in every part | 4.4 | 16.5 | yes |
| 7 | the clearest sound weighs more, 60 candidates | 3.9 | 14.3 | yes |

**A blend inside one loop is not measured.** Rounds 1 and 2 blended the words inside one loop, and the ruler cannot read such blends (see above). They were dropped because their sound did not move, not because a listener would hear nothing. One reason to doubt blends stays: style, tempo and mode carry most of what tells the words apart, and a loop has only one of each.

**Choosing by the notes alone fooled the notes.** Round 2 looked like a large gain, but the sound saw none of it. After that, each method also had to pass by the sound alone.

**Time works.** Each word gets its share of the track's time, as one of its ways. The largest word is home. The track leaves it for a visit to another word, and comes back. It is close to a decision of Mikey's about words that pull against each other (28 September 2026): "a conflict becomes a shape over time: a home state, with excursions from it" (`docs/MOODS.md`).

**A shared instrument costs clarity.** When the visits borrowed the main word's instruments, the sound heard them as the main word. A visit read 61% as itself before, and 48% to 50% after.

## The form that won

- Every section has the same tune seed, home note and meter. The tempo is one pulse: from section to section it stays, doubles or halves.
- Every section has a tune, or none has.
- Each word uses one of its three clearest ways. *Adventurous* is clear on the open road (93 of 100) and vague in "Into the unknown" (53).
- The program draws 60 candidate tracks as notes. It keeps the one that reads nearest to the shares, whose neighbors sound close, and whose ways are clear in sound.
- Sections change on a phrase line with a crossfade of 4 seconds. Each loop's level is measured ahead, as the app does.

A second ruler, taught on other seeds, does the choosing. The ruler that gives the figures never chooses.

## The unseen set

The form was frozen first. Then it made 200 tracks from word groups, pairs and seeds that no round had used. The plain form is the same, but it takes the first candidate and the asked times as they are. It needs no ruler, so it is the one that an app could build easily.

| 200 unseen mixes | Today | Plain form | Full form | Target |
|---|---|---|---|---|
| Error in points | 30.9 | 8.7 | 4.0 | |
| Error on the uneven splits | 33.0 | 9.5 | 4.1 | 8 |
| Largest word right | 50% | 81% | 97% | 85% |
| Full order right | 14% | 66% | 95% | 60% |
| Words lost | 38% | 5% | 0.2% | 10% |
| Slope | 0.15 | 0.80 | 1.03 | 0.8 to 1.2 |
| Strength (how much of the track is any asked word) | 0.51 | 0.91 | 0.98 | 0.8 |
| Error by the sound alone | 34.8 | 14.3 | 13.0 | |
| Error by the second judge, notes | 32.2 | 10.3 | 7.5 | |
| Error by the second judge, sound | 33.9 | 14.7 | 12.4 | |
| Error by the third judge, notes | 33.0 | 9.8 | 5.0 | |
| Error by the third judge, sound | 34.9 | 15.6 | 14.0 | |

Two more judges were never used to choose a track:

- **The second judge is another method on the same data.** It learned from the same loops as the ruler, with kernel ridge regression in place of forests. On known mixes its own error is 8.7 by the notes and 14.5 by the sound.
- **The third judge is the same method on other data.** It learned from 1,500 loops that the ruler never learned from. On known mixes its own error is 7.1 by the notes and 16.4 by the sound. It is not fully apart, because the table of clear ways was scored in part on the same loops.

Both put the full form as near as they can tell. All three judges take the lab's own ways as the picture of a word, so none of them stands in for a listener.

**What the choice costs.** Making 60 candidates and choosing one takes about 1.2 seconds a track on one core of the lab's machine. A phone may need 3 to 6 seconds [unverified]. The steering ruler is also 360 MB as it is, so an app would need a much smaller one. The plain form costs nothing extra.

Mikey's own example words, 30 tracks each:

| Asked | Today reads | Full form reads |
|---|---|---|
| *glacial* 50, *merry* 30, *happy* 20 | 53, 33, 14 (off by 28.8 a track) | 51, 32, 17 (off by 3.3 a track) |
| *bubbly*, *adventurous*, *moonlit* in equal parts | 43, 25, 32 (off by 32.5 a track) | 36, 34, 29 (off by 5.6 a track) |

The first row shows why a mean is not enough. Today's mean over 30 tracks is close to the ask, but each single track is far from it.

The loops did not lose their variety: the longest parts of two tracks lie 0.95 as far apart as two loops of the catalog. The energy under 120 Hz is about the same as today (-6.3 dB against -6.0 dB of the whole).

The app's own tools then read 24 full tracks of each kind:

| Median of 24 tracks | Today | Full form |
|---|---|---|
| Bass against the middle | 14.7 dB | 13.4 dB |
| Low middle against the middle | 12.2 dB | 11.5 dB |
| Low hits against the loudness | -0.5 dB | 0.4 dB |
| Clicks found | 6 in 2 tracks | 6 in 4 tracks |

So the bass is a little lighter and the low hits are 0.9 dB stronger. Of the full form's six clicks, one falls on a change of loop, and it is very quiet (-69 dB).

One of the 200 tracks lost its last part. The lab's test renderer sometimes changed loop one phrase late when it rendered at 24 kHz. With the change asked for earlier, the same 200 choices were rendered and heard again, and all of them were whole. The error was then 3.1 points (3.4 on the uneven splits) and 12.7 by the sound alone. The plain form was then 8.2 points off (9.1 on the uneven splits). The table keeps the frozen run.

## Is it still one piece?

The figures cannot settle it. At every join of the 200 tracks, the home note, the meter and the pulse stay, and the first two bars of the tune keep 89% of their rhythm. The loudness moves by 0.8 LU at the median join. But the sound of the parts changes a lot:

| Two parts side by side | How far apart (two different tracks = 1) |
|---|---|
| the full form, 200 unseen mixes | 0.87 |
| the plain form, 200 unseen mixes | 0.93 |
| *glacial*, *merry* and *happy*, and the other mix of Mikey's | 0.96 |

**Is that measure fair?** The first version of this article compared these figures with the app's own long pieces, which read 0.27. That was the wrong yardstick. A second phase read known cases first:

| Known case | How far apart |
|---|---|
| one loop, heard twice in a track | 0.17 |
| the app's own long pieces: one loop that goes on | 0.27 |
| the two halves of one short loop | 0.55 |
| a track like these whose word never changes: the same way on another seed | 0.85 |
| a track like these whose word never changes: another way of the same word | 0.88 |
| two separate loops of one word, two ways | 0.99 |
| two separate loops of two words | 1.03 |

So the measure is strict. It counts any new loop as far away, and it hardly sees the word. A fair goal is 0.85: as near as a track that never changes its word. The full form is almost there.

## The second phase: the plain form, closer together

The goal was the plain form, with no ruler and no choice, but with parts that sit closer. The target was written first: neighbors at 0.85 or less, at least 0.05 nearer than plain and nearer in 60% of the mixes, an error of 12 points or less on uneven splits, 10% or fewer words lost, and by the sound alone at most 2 points worse than plain. Each idea ran alone on the same 120 tuning mixes.

| Round | Idea | Neighbors | Error, uneven | Words lost | Sound alone | Kept? |
|---|---|---|---|---|---|---|
| | plain | 0.93 | 7.9 | 4% | 15.5 | |
| 8 | one tempo for the whole track | 0.81 | 12.8 | 14% | 19.7 | no |
| 9 | each visit takes the clear way nearest to home's way | 0.83 | 9.1 | 4.5% | 16.4 | yes |
| 10 | home's background texture goes through the track | 0.88 | 8.2 | 4% | 16.4 | not alone |
| 10 | home's bass goes through the track | 0.92 | 8.0 | 4% | 15.9 | no |
| | rounds 9 and 10's texture together | 0.78 | 9.5 | 6% | 17.9 | no, the sound is 2.4 points worse |

"Nearest" comes from a small fixed table, made once: how far the usual sound of each way lies from that of each other way. So an app needs no ruler for it. Slow words and fast words have no tempo in common, so the tempo still doubles or halves at about 4 joins in 10.

Then round 9's form ran once on 200 new mixes, from word groups that no round was tuned on:

| 200 unseen mixes | Plain | Near ways | The rule |
|---|---|---|---|
| Neighbors | 0.94 | 0.87 | 0.85 or less |
| Nearer than plain | | in 59% of mixes (the same in 14%) | 60% or more |
| Error, uneven splits | 7.2 | 8.7 | 12 or less |
| Largest word right | 88% | 87% | 75% or more |
| Words lost | 4.5% | 6.1% | 10% or less |
| Error by the sound alone | 13.0 | 15.3 | at most 2 worse |

**Near ways are not clearly better, by the rule that was written first.** The parts do sit 0.07 nearer (95% range 0.05 to 0.10), and the shares hold. But three lines are missed, each by a little. The tuning mixes had flattered the form. So the plain form stays, and Mikey got no second page.

Near ways with the held texture ran on the same 200 mixes, for the comparison only. They meet the goal for unity (0.84, nearer in 76% of the mixes), but the sound alone reads them 3.6 points worse than plain. So there is a trade: each step that brought the parts closer also made the words less clear to the sound.

## The decision

- **The shares wait for Mikey's ears.** On 25 December 2026 he got a page with eight tracks. They are his two mixes and two others, each by the full form and by today's app, at the same length and in a shuffled order. The plain form is not on the page. He says which word is the strongest, which words he hears, and if it feels like one piece.
- **If they feel like one piece,** time is the way for weighted mixes. The plain form is the easy one to build, because it needs no ruler in the app. But its tracks were not on the page, so they need a short listen first.
- **If they do not,** the answer of item 148 stays: one word a loop. Then the words can take turns from loop to loop by their shares.
- **Blends stay open.** They need a ruler that can read them, or ears.

## Limits

- No person has judged these tracks yet. The figures say how near a track is to the lab's own picture of each word.
- The ruler favors mixes made of ways and made by time, because it was taught on ways and proved on mixes by time. Two judges that were never used to choose gave the same order of the methods, but they share the lab's picture of each word.
- The table of clear ways was made with the same rulers that measure, on tuning loops only.
- A track needs its time. In the four new tracks on the page, all the words have been heard after 54 to 96 seconds. Whoever stops at 40 seconds can miss a word.
- Ten words of 88 were tried, in groups of two and three.
- In the teaching loops, 2 of 120 *glacial* loops with a way had 8 seconds of full silence (seeds 497902654 and 4122895663). Nobody has looked into that yet.

## Where it is

The branch is `lab/152-mixed-moods` in the balladfalls repo, in the folder `lab152`. It never merges. `PLAN.md` has the target, `ROUNDS.md` has each round with its prediction, `README.md` lists the programs, and `results` has the full output. The core has small lab changes there, so that its test renderer can play a track of several requests.

## Sources

1. The lab's files: `lab152/` on the branch `lab/152-mixed-moods` of the balladfalls repo.
2. Mikey's decision on words that pull against each other, 28 September 2026: `docs/MOODS.md`, "How words combine", in the balladfalls repo.

## See also

- [[Several ways for each word|Ballad Falls/Experiments/Several ways for each word]]
- [[The mood pilot, measured|Ballad Falls/Mood words and vibes/The mood pilot, measured]]
- [[Music, emotion and words|Background/Music, emotion and words]]
