# Plants in rings and bands

**Plants in rings and bands** is an experiment on Broken Friends (December 28, 2026). On dry ground each plant takes the water from the soil round it, so plants stand in rings and in bands along the hill. The plan of the game describes this for half of its living worlds, but no branch of the game has code for it. The lab wrote it as a formula. It costs no plant and no time in play, and looks as if it grew there. One of four limits was missed: the rings cover less ground than hoped.

![Two places before and after: rings with a red crust above, and wide bands with a pale one below](before-after.jpg)

The pictures come from the lab's own drawing program. Today is on the left.

## The question

`plan/living-worlds.md` gives the sizes, which come from measured ground:

- **Circles:** bare rounds of 5 to 10 m with a thick ring, 35 in a hectare, as the fairy circles of Namibia.
- **Bands:** along the hill, one for each 2.6 m of height, so they are further apart on a gentle slope, as in the Sahel.
- **The crust:** the ground there has a living crust in the color of the plants, as dry soil on Earth has.

The first idea for this was a computed tile from the equations of [[plants and water|Background/Self-organized ground patterns]]. A tile does not know which way the ground slopes, and it repeats. The two patterns of the plan are simple enough for a formula at each place.

## How it works

```text
bands:    u = (height + 2.2 m * slow noise) / 2.6 m
          grows where the fraction of u is near 0 or 1
circles:  one point in each square of 16.9 m, moved a little
          bare within 2.5 to 5 m of it, thick for the next 2 m, then thin
```

The slow noise bends the bands. On level ground the height does not change, so the noise alone decides, and the bands turn into a maze. That is also what real plants do ([[Self-organized ground patterns|Background/Self-organized ground patterns]]).

The number of plants stays as it was, because each one has about 200 triangles. They only move into the pattern. The crust does the rest: it is a color of the ground, painted when the world is made, and costs nothing while the game runs. Its edge is broken into spots, or it looks like spilled paint.

## Results

Of 40 seeded worlds, 27 have plants, and 17 of those got a pattern: 14 rings and 3 bands. That is chance, since over 3,000 seeds both are equally common.

| 17 worlds with a pattern | Result | Yes if |
|---|---|---|
| The pattern covers a tenth of the ground or more | **10 of 17** (all 3 with bands, 7 of 14 with rings) | 13 of 17 |
| Plants in sight at the fullest place, highest of all worlds | 701, and 731 today | up to 1.1 times today's |
| Time for the colors of the ground, once for a world | 1.11 to 1.16 times in three worlds | up to 1.15 times |
| Heights, water, caves, plain worlds | every bit the same | the same |

**Mostly yes.** Thick growth covers 6 to 12 percent of the ground in worlds with rings and 17 to 38 percent with bands. The rest is rock, sand, water or bare soil. A ring is thin by nature, so the limit of a tenth was set too high for it.

**On gentle ground the bands are so wide** that they read as large patches and not as stripes. They look like stripes only from a height or on a steady slope.

**Left out: plants that grew up together.** The idea needs a stand of trees, bushes and herbs that shade each other, and the worlds have at most two plants on 100 square meters. There is nothing to grow together there.

## For the game

`lab/land/patches/22-plant-rings.patch` is for today's game (d218014), after patches 20 and 21. It adds `growth.rs`.

- **What changes:** the plants and the colors of the ground in 17 of 40 seeded worlds. The heights, the water, the caves and the plain worlds stay.
- **Still only in the plan:** the forests of smog kelp in the same file have no code either.
- **A question of taste:** the crust has the color of the plants, which can be a strong red or black. How strong it may be is one number in `highlands.rs` (0.8).

The game's own tests pass with it, and nobody has seen it in the running game. To repeat: `lab/land/setup.sh`, then in `lab/land/` `cargo run --release --bin growth -- 301-340`, and with `views` at the end for places to look at.

## Related pages

- [[Lab]]
- [[Self-organized ground patterns|Background/Self-organized ground patterns]]
- [[Plant communities by program|Background/Plant communities by program]]
- [[Rock that fell from the walls|Lab/Rock that fell from the walls]]
- [[New methods for the generator|Broken Friends/New methods for the generator]]

## Sources

- The runs of December 27, 2026, on a cloud computer with one thread; `lab/results/e34-plant-rings.txt`.
- `plan/living-worlds.md`, `rust/worldgen/src/plants.rs` and `scatter.rs` in the game repo `nowmichaelclark/brokenfriends` at commit d218014, and a search through all branches on December 27, 2026.
