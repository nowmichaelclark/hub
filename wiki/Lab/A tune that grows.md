# A tune that grows

**A tune that grows** is an experiment on the long pieces of Ballad Falls (December 28, 2026). A long piece has a journey, a second theme and a return. But its own tune plays the same bars again and again. In the middle piece of about ten minutes this lasts for three minutes at a stretch. Here the tune climbs a ladder of small edits instead: untouched at first, farthest from itself at the peak, and home again before the close. The longest time on the same bars falls to less than half, and the tune stays closer to itself than nearly any other tune would be. Mikey has not heard it yet.

## The question

[[Structure in generated music|Background/Structure in generated music]] describes how composers bring material back changed. [[Long pieces|Ballad Falls/Long pieces]] do so once in each arc: the return has one variation. Can the tune change by small steps all along, so that a listener hears it grow and still knows it?

The yes was fixed beforehand:

- the longest time that the tune plays the same bars falls to half or less in the middle piece;
- on every step the tune is nearer to its original than 95 percent of other tunes bent into the same loop, and the return is nearer than the peak;
- the notes on the beats fit the chord as often as today, within 2 points;
- making a section takes at most 10 percent more time;
- the project's own check of long pieces fails on no piece that passes today.

## The ladder

Each arc draws a list of four small edits to the figure of the tune, the few notes that the whole tune is built from. An edit does one of four things:

- **turn** an inner note to its neighbor in the scale;
- **split** a long note in two, the second a step toward the note that follows;
- **drop** an inner note and hold the one before it;
- **push** an inner note a little earlier or later.

The place in the arc says how many of the edits hold:

| Role | Edits |
|---|---|
| Opening, first half of the theme | 0 |
| Second half of the theme | 1 |
| Build | 2 |
| Development, release | 3 |
| Peak | 4 |
| Return | 2, then 1 |
| Close | 0 |

Two neighbors share all edits but one or two, so the ear has a thread to hold. The list is drawn from the seed and the number of the arc. Nothing has to be remembered, and a jump into the middle of a piece finds the same tune, as the plan of long pieces asks. The generator then writes the tune again around the edited figure, with the machinery that already makes the second theme.

**One thing had to be repaired.** At first an edit could move whole bars, because the generator hangs each bar on a chord by the middle of its notes. Now a grown tune hangs where the written one does. That raised the likeness of the fourth step from 0.45 to 0.53.

## Results

500 seeds at each length, all as arcs; 459 have a tune. A tune that moves to another octave, key or voice, or leaves out some notes, still counts as the same bars.

| | 64 bars | 256 bars | 1,024 bars |
|---|---|---|---|
| Middle piece lasts | 2.3 min | 9.3 min | 37 min |
| Longest time on the same bars, now | 121 s | 192 s | 566 s |
| **The same, grown** | **35 s** | **81 s** | **237 s** |
| In the middle piece, of today's | 0.25 | 0.44 | 0.48 |
| Share of the time that the tune is as first written, now and grown | 100%, 38% | 69%, 23% | 76%, 37% |

Likeness counts the notes at the same time on the same pitch: 1 is the same tune.

| In pieces of 256 bars | Likeness to the original | Nearer than 95% of other tunes | On a chord note at the beat |
|---|---|---|---|
| The tune as written | 1 | | 69% |
| 1 edit | 0.75 | 96% of tunes | 71% |
| 2 edits | 0.67 | 93% | 71% |
| 3 edits | 0.60 | 91% | 72% |
| 4 edits | 0.53 | 85% | 71% |
| Another tune (the second theme) | 0.13 | 5% | 72% |

- **It stays itself.** The middle tune passes the mark on every step. One in seven of the fourth steps does not, and in pieces of 1,024 bars one in four.
- **It fits the chords** as well as before, and no more often rubs on them.
- **The return is nearer than the peak** by the way the ladder is built.
- **The limit on time fails.** A section takes 1.3 to 1.4 times as long to make, about 10 millionths of a second more, because one more tune is written. A section lasts many seconds, and the player makes that tune ahead in small stages, as it does for the second theme. So the limit was a poor one, but it is missed. A later round found slow arithmetic in the notes and took it out. With the same notes, a section takes 1.25 to 1.27 times as long as today ([[All the winners at once|Lab/All the winners at once]]).
- **The project's check keeps every line that it kept before.** `tools/longform.mjs` rendered 16 arcs whole (a third of what the project's own run takes) and measured them against the loop as itself. The largest step in loudness between two units is 2.62 LU with and without the ladder, and no join leaves a hole. Three lines about wanders fail in both versions alike.

## What it does not reach

Half of the long pieces are not arcs but wanders. There the tune plays the same bars from the first minute to the last. That was so in all of 182 wanders of 256 bars, and in 94 percent at 1,024 bars. Only its density, key and voice move. Mikey called the wander's pace right on November 14, 2026, with one thing moving every few minutes, so the lab left it alone. If he likes the tune that grows, a wander could take one edit as one of its moves.

## For the app

A clean patch is ready ([[Patches for the music|Ballad Falls/Patches for the music]]). In the lab the change is flag 64 of `lab/sound/lab.patch`, for commit 00341dd. It has three parts: the count of edits for each unit of the plan (`rung_of` in `longform.rs`), the edits (`grow_figure` in `melody.rs`), and a new kind of second tune in `heard.rs`. With the flag off, all 5,139 generation goldens stay the same. It needs a code version. Three pieces of about two minutes wait for Mikey, each twice, without a label. Nothing should be built before he has chosen.

## Repeat it

`lab/sound/setup.sh`, then `python3 lab/sound/grow.py`. The output is in `lab/results/s5-grow.txt`.

## Related pages

- [[Lab]]
- [[Long pieces|Ballad Falls/Long pieces]]
- [[An exam from Mikey's ears|Lab/An exam from Mikey's ears]]
- [[Structure in generated music|Background/Structure in generated music]]
- [[New methods for the composer|Ballad Falls/New methods for the composer]]

## Sources

- The runs of December 27 and 28, 2026, with Ballad Falls at commit 00341dd and rustc 1.99.0.
- `docs/LONGFORM.md` and `docs/DECISIONS.md` in the balladfalls repo at that commit.
