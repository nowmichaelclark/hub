# A shelf of the best seeds

**A shelf of the best seeds** is an experiment on the worlds of Broken Friends (December 27, 2026). A list of tested seeds is the cheapest generator there is: the search runs once, and the game ships only numbers. But a list is only as good as the score that fills it. So the score was tested first, against a blind look at pictures. A plain sum of all differences between two worlds did no better than a coin. A score that puts colors first agreed with the look in 35 of 40 new cases and needs no world to be made. The 24 worlds that it picked from 2,000 lie 40 percent farther apart than random ones, and looked more varied in 6 of 6 blind pairs of sheets.

## The questions

They were fixed in writing before each run.

1. Does a score of how different two worlds are agree with the eye? **Yes** means 42 of 60 cards, which chance reaches less than once in 500 times.
2. Are 24 seeds picked with it more varied than 24 random ones? **Yes** means more than the best 5 percent of 200 random shelves on two measures, and 5 of 6 blind pairs of sheets.
3. Can a score say which world is the better one, and not only the more unlike one? **Yes** means 26 of 40 pairs.
4. Do cheap values of a recipe tell which worlds have a fault, namely the caves of [[A way back from each place|Lab/A way back from each place]]? **Yes** means a rank correlation of 0.3 or more.

## How it works

Each card shows three worlds, each as a map in the colors of its ground and a view from the start. The question is whether B or C is more like A. The answers were written to a file and committed before any score was read. 15 cards came twice, with B and C changed over, and got the same answer 15 times.

Three scores were tried:

- **Recipe:** the kind of land, the colors of the ground and of the sky, the dials, and which features are on. No world is made.
- **Small map:** measures of the world on a grid 8 times coarser each way.
- **Finished:** the same measures of the full world: heights, slopes, roughness, water, colors of the ground and of the sky.

Each group of values is divided by its mean difference between two random worlds, so that no group wins by its units.

## Results

### Does the score see what the eye sees?

| Score, all groups equal | First 60 cards | 40 new cards | Time for one world |
|---|---|---|---|
| Recipe | 34 | 29 | 0.01 ms |
| Small map | 40 | not run | 460 ms |
| Finished | 42 | 31 | 3,000 ms |

The recipe with equal weights failed the first look, since 34 of 60 is chance. The finished measure passed by a hair. Group by group, the colors of the ground did best (46 of 60) and the shape of the land near chance (29 to 33).

So the recipe got new weights from those 60 cards: land 1, ground colors 1, sky 2, and nothing for the dials and the features. That fits 44 of the 60 it was made from, which proves nothing. The test was 40 new cards, with 28 as the yes. It got **35 of 40**.

The dials were the surprise. Wet, rugged, hollow and the rest are what the recipe is built on, and how far two worlds lie apart on them said little about how unlike they look from above.

### Is the shelf more varied?

2,000 recipes took 7 ms, and the pick 3 ms. Each new seed is the one that is farthest from its nearest neighbor on the shelf.

| 24 worlds | Picked | Random, middle of 200 | Random, best 5% |
|---|---|---|---|
| Distance to the nearest other world, finished measure | 0.72 | 0.52 | 0.59 |
| Different pairs of land and colors | 24 | 22 | 24 |

**Yes, with one part that could not be won.** By the finished measure, which did not make the pick, the shelf lies 40 percent farther apart than a middle random one, and beyond the best of 200 random shelves at the 5 percent mark. In six more tests, each with 12 worlds picked from another 2,000 recipes against 12 random ones, the picked sheet looked the more varied one **6 times of 6**. The count of pairs was a bad test: the best random shelves reach the full 24 too, so it could not be beaten.

![Twelve picked worlds on the left and twelve random ones on the right, as maps in the colors of their ground: the left half has twelve clearly different colors, the right half repeats sand and brown](picked-and-random.jpg)

The gain is mostly color. Random shelves are full of sand, brown and gray, because the common palettes are drawn often, and the picked ones hold the rare mineral worlds.

### Which world is better?

**No.** In 40 blind pairs, the wilder recipe was the preferred one 24 times, the world with the more varied ground inside it 19 times, and the one with more height 25 times. All of that is near chance. A score of difference does not turn into a score of beauty.

### Can the recipe tell the faults?

**Hardly.** In 100 worlds, no dial had a rank correlation above 0.17 with the caves that hold the bear, and wildness 0.03 to 0.15. Only the kind of land said something: rock fins have more of them (0.32), ice valleys and young ranges fewer (-0.38 and -0.35). With 36 numbers tried, a few of that size are to be expected by chance alone. So a fault has to be looked for in the finished world.

## How far to trust it

- **One pair of eyes, and not Mikey's.** The session that runs the lab looked at small pictures. Someone who walks through a world for ten minutes may weigh shapes and caves much more than colors.
- **The second look was not innocent.** By then the looker knew that colors had done best, and may have leaned toward them. The yes is real for new worlds and weaker than it sounds for new eyes.
- **29 against 35.** The plain recipe did better on the new cards than on the old ones. The gain from the weights could partly be luck.
- **Far apart is not good.** Picking the farthest worlds also picks odd ones, and each pick needs the audit.

## For the game

- The pick needs only the recipe, so it can run over hundreds of thousands of seeds in seconds. The checks on finished worlds, at seconds each, then run only on the picks.
- A good order is: pick 100 far apart, drop those that fail the audit or hold the bear, and let Mikey choose from a sheet.
- The first worlds that a new player meets could come from such a list, and random seeds after that.
- The same trick works while playing: of ten next seeds, take the one whose recipe is farthest from the last three worlds. It costs a tenth of a millisecond.
- For Ballad Falls and Bent Fables the lesson is the order of work: test the score with a blind look or a blind listen on one set, then on a new one, and only then pick with it.

## Repeat it

In `lab/`, after `setup.sh`: `cargo run --release --bin shelf sets DIR 1-75` draws the cards, `judge` compares the answers with the scores, `weigh` finds the weights, `fresh` and `again` do the second look, `faults` the fourth question and `pick DIR` the shelf. The answers and the output are in `lab/results/`, in the files that begin with `e21`.

## Related pages

- [[Lab]]
- [[Zone recipe|Broken Friends/Zone recipe]]
- [[Measuring variety|Background/Measuring variety]]
- [[Quality diversity search|Background/Quality diversity search]]
- [[Learning taste from choices|Background/Learning taste from choices]]
- [[Expert guide to procedural generation|Hub/Expert guide to procedural generation]]

## Sources

- The runs of December 27, 2026, on the game's generator at commit 4dfe215.
