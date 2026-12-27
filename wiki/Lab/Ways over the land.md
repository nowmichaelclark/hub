# Ways over the land

**Ways over the land** is an experiment on Broken Friends (December 28, 2026). It finds the easiest ways between the places of a world, such as the start, cave mouths, giant crystals, falls and lake shores. One search over the ground is enough for all of them together. The first sketch of such trails needed a search for each place and four rounds. The net shows what the bear has to do in a world, and it turned up a fault: @START1@ of 40 seeded worlds, the bear starts on a small shelf that it can only leave by climbing.

![The net of ways in one world: red is a walk or a swim, yellow is a climb, and the yellow dots are the places](net.jpg)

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

@TABLE@

@TEXT@

## A start from which the bear can walk

@START@

## For the game

- **The start:** `lab/land/patches/21-start-on-foot.patch`, for today's game (d218014), after patch 20. It adds `walk.rs`. It changes the start of @MOVED@ of 40 seeded worlds, and with it the obstacles and small caves that keep away from the start. All other worlds and the plain ones keep every bit.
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
