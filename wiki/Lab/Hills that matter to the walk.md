# Hills that matter to the walk

**Hills that matter to the walk** is an experiment on how the bear of Broken Friends could move (December 27, 2026). The bear's speed comes from the stick alone, so a hill hardly changes it. The lab ran five rules of movement over the game's own land: the bear's, those of three known games, and a new one. On gentle ground a new rule changes the feel but not the way to go. On steep ground it changes a lot: a bear that sits down and slides over an edge tumbles once in about 30 walks, where today's bear tumbles more than once in two.

## The question

Decision R33 wants land that is interesting to move in. Does the land matter more if the slope and the speed that is there already have a say, and does the bear still answer the stick as quickly as today? The five results that count as a yes were written down before the first run.

## How it was tested

The ground was the middle square kilometer of 24 seeded zones, as the triangles that the bear walks on. On it, 1,440 walks of 60 m that never meet water or ground over 45°.

| Rule | Where it comes from |
|---|---|
| Today | `walk` in `bear.rs`, with Godot's `move_and_slide` |
| Mario | *Super Mario 64*, from its readable code, at the bear's size |
| Overgrowth | *Overgrowth*, from its published scripts |
| Source | Valve's Source engine |
| New | Today's stick, plus a lean of 0.6 by the slope, a fade of extra speed, friction, and a tuck that slides |

[[Momentum in player movement|Background/Momentum in player movement]] explains the three known rules.

## Results on gentle ground

| | Today | Mario | Overgrowth | Source | New |
|---|---|---|---|---|---|
| Seconds to 90% of full speed on the flat | 0.17 | 1.07 | 0.53 | 0.12 | 0.17 |
| Seconds to run the other way | 0.35 | 1.33 | 0.70 | 0.20 | 0.35 |
| Speed up a slope of 30° (m/s) | 2.8 | 0.8 | 1.5 | 3.7 | 2.2 |
| Speed down a slope of 30° (m/s) | 3.7 | 3.7 | 4.7 | 3.7 | 4.2, in a tuck 7.6 |
| Spread of the time of a walk | 3% | 40% | 20% | 0% | 8 to 10% |

- **The feel stays:** the new rule is as quick on the flat as today.
- **A detour never pays:** in 0.2% of the walks a curved way was 10% faster. The answer was no.
- **A tuck saves nothing in the middle walk.** The answer was no again. Only walks that go down by 6 m or more gain: 15.9 s against 18.6 s.

Only 12% of the lines tried could be walked at all. The others met water or ground over 45°. So the land of these worlds is in its steep faces, and the first question had left them out.

## Results on steep land

A second question was written after the first run, and it is marked so in the lab. The lines could now cross any dry ground. On the way up over 50° every rule climbs as today, with the game's stamina. On the way down, today's bear walks off the edge, falls along the face and tumbles after a hit of 8 m/s. The new bear sits down at the edge and slides, and its paws hold it to about 7 m/s.

| | Today | New |
|---|---|---|
| Walks that meet ground over 50° | 53% | 53% |
| Tumbles in a walk | 0.56 | 0.04 |
| Walks with at least one tumble | 30% | 3% |
| Way down by 10 m or more: time | 26.2 s | 22.0 s |
| Way down by 10 m or more: tumbles | 1.50 | 0.13 |
| Tries that fail | 11% | 13% |

Two of the three results that count as a yes came out. The third did not: slightly more tries fail. A bear that slides back down a face has to climb it again, which is the likely cause. With a tuck on top, the numbers are nearly the same, so the seat slide is what counts.

## For the game

The seat slide over a steep edge is the one part worth building. R11 already allows a slide that keeps its speed and may end in a tumble. A tumble should stay possible: a hit at speed still sets it off, and a player who tucks goes faster and takes that risk. The rest of the new rule is a matter of taste, and Mikey said that the walk feels good enough.

All of this is a model of the rules, not the game. It has no cave, no rock forms and no camera, and the walker always runs straight at its goal.

## Repeat it

`lab/setup.sh`, then `cargo run --release` in `lab/motion/ground` and in `lab/motion/walk`. The output is in `lab/results/m4-land.txt`.

## Related pages

- [[Lab]]
- [[Approaches to movement|Broken Friends/Approaches to movement]]
- [[A bear moved by physics|Lab/A bear moved by physics]]
- [[Climbing|Broken Friends/Climbing]]

## Sources

- The runs of December 27, 2026, with Broken Friends at commit 4dfe215.
- The code of the other games, listed on [[Momentum in player movement|Background/Momentum in player movement]].
