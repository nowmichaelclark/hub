# Ways over the land

**Ways over the land** is an experiment on Broken Friends (December 28, 2026). It finds the easiest ways between the places of a world, such as the start, cave mouths, giant crystals, falls and lake shores. One search over the ground is enough for all of them together. The first sketch of such trails needed a search for each place and four rounds. The net shows what the bear has to do in a world, and it turned up a fault: in 14 of 40 seeded worlds, the bear starts on a small shelf that it can only leave by climbing.

![The net of ways in a world of stone towers and in one of long rock hulls in a lake: red is a walk or a swim, yellow is a climb, and the yellow dots are the places](net.jpg)

## The question

The sketch of trails in [[New methods for the generator|Broken Friends/New methods for the generator]] took 4.5 s and used a formula for people. Two things were open: can it be fast enough for the making of a world, and can the bear really walk these ways?

The game's plan has nobody who lived in these worlds, so nobody wore a trail there. But the plan says how a world is judged: by the routes to choose from, the climbs, the drops and the swims. That is what a net of ways can measure.

## How it works

**The ground.** A grid of 2 m covers the 584 m round the middle that the bear can reach. The bear walks on ground up to 50 degrees, as in the game. Steeper ground is a climb of at most 18 m in one go, a little less than its stamina allows, and deep water is a swim. The effort of a step follows the measured formula for walking on slopes ([[Paths and trails on terrain|Background/Paths and trails on terrain]]). It goes on past its range for walls and is doubled there, so a way climbs only where the walk round is very long.

**One search for all places.** The search starts at all places at the same time, so each piece of ground learns its nearest place and the way to it. Where the areas of two places touch, two half ways meet and make a link. The cheapest links that join everything are the net. Kurt Mehlhorn showed in 1988 that such a net is at most twice as long as the shortest one there is.[1] Further links come in where the way over the net is more than 1.4 times as hard as they are, so that there are loops.

```text
search from all places at once: cost, way back and nearest place for each cell
for each two neighbors with different nearest places a and b:
    link[a, b] = the cheapest of cost[here] + step + cost[there]
for the links from the cheapest on:
    take it if the net has no way from a to b, or one over 1.4 times its effort
```

The efforts go into buckets of one step's width, which saves the sorting that a search normally needs.

## Results

| 40 seeded worlds, 8 to 13 places in most | Result | Yes if |
|---|---|---|
| Time for the grid and the net | 110 to 240 ms, and 265 ms in the slowest world | up to 250 ms |
| Effort of the net over the best direct ways, mean of all worlds | 1.12 times (worst world 1.23) | up to 1.25 times |
| Length of the net over the trails of four rounds, nine worlds | 0.43 times (0.51 at most) | up to 1.15 times |
| Ways that can be walked from end to end | **in no world** | in all |

**The method works, and the worlds do not let the bear walk.** From today's start, 171 of 495 places can be reached on foot or by a swim. For 263 the bear has to climb, and 61 it cannot reach over the land even with climbs of 18 m. Many of those stand on towers and islands, and some may have a way through a cave, which the net does not know. A middle net has 35 climbs and 150 m of wall in all. That is not a fault, since these worlds are made for climbing. But a painted trail would run up a wall again and again.

**Compared with the old way,** the four rounds mostly took 4 to 16 s for the same places on the same busy computer, and gave more than twice as much trail.

## A start from which the bear can walk

In 14 of 40 worlds the piece of land on which the bear starts is less than a tenth of the ground that it could walk on. The game takes the flattest place near the middle, and the flattest place is often a shelf or the top of a tower.

The cure joins all ground up to 50 degrees into pieces, with the same union-find as in [[Sponge rooms that join themselves|Lab/Sponge rooms that join themselves]]. If the piece of the start is smaller than a fifth of the ground, the start moves to a flat, dry place in the largest piece within 220 m of the middle.

| 40 seeded worlds | Today | With the cure |
|---|---|---|
| Start piece under a tenth of the ground | 14 | **2** |
| Start piece under a fifth | 19 | 6 |
| Places reached on foot | 171 of 495 | 242 of 496 |
| Worlds with all places reached on foot | 0 | 1 |
| Time for a world | | 4 to 16 ms |

It moves 15 starts, by 22 to 270 m, and leaves the good ones alone. In the two worlds that stay under a tenth (322 and 340), no large piece comes near the middle.

## For the game

- **The start:** `lab/land/patches/21-start-on-foot.patch`, for today's game (d218014), after patch 20. It adds `walk.rs`. It changes the start of 15 of 40 seeded worlds, and with it the obstacles and small caves that keep away from the start. All other worlds and the plain ones keep every bit. The game's own tests pass with it.
- **The audit:** two numbers would tell more than a picture. One is the share of the ground that the bear reaches on foot from its start, from `walk::Pieces`. The other is the highest climb on the net.
- **Trails to see:** the net is ready for them, but whether somebody walked in these worlds is a question for Mikey. So there is no patch that paints a trail.

To repeat: `lab/land/setup.sh`, then in `lab/land/` `cargo run --release --bin ways -- 304 plan.png` and `--bin start -- 301-340`.

## Related pages

- [[Lab]]
- [[Paths and trails on terrain|Background/Paths and trails on terrain]]
- [[A way back from each place|Lab/A way back from each place]]
- [[Rock that fell from the walls|Lab/Rock that fell from the walls]]
- [[New methods for the generator|Broken Friends/New methods for the generator]]

## Sources

1. Kurt Mehlhorn, "A faster approximation algorithm for the Steiner problem in graphs", *Information Processing Letters* 27, 1988, pages 125 to 128. Seen in the list of sources of [this preprint of 2020](https://arxiv.org/pdf/2002.03583), which calls it a 2-approximation; the paper itself was not read.
- The runs of December 27, 2026, on a cloud computer with one thread each; `lab/results/e31-ways.txt` and `e35-start.txt`.
- `plan/bare-worlds.md`, `rust/worldgen/src/obstacles.rs` and `rust/game/src/bear.rs` in the game repo `nowmichaelclark/brokenfriends` at commit d218014.
