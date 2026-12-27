# Stiff legs on real ground

**Stiff legs on real ground** is an experiment on the legs of the bear of Broken Friends (December 27, 2026). The bear has no skeleton, no knees and no elbows. Would a skeleton with knees put its feet on the ground better? No: on a steep slope the legs are too short and not too long, and a knee only folds a leg. The cause is one line away. The round bottom of the collision capsule stands off a slope, and the bear floats with it.

## The question

Knees would be worth it if, on ground of 20 to 45°, more than 10% of the standing feet miss the ground by over 1 cm with the stiff leg, and fewer than half as many with a knee.

## How it was tested

The game's own `anim.rs` walked and jogged over the ground of 24 seeded zones. The lab measured each foot that stands, about 90,000 of them at walking speed. The leg with a knee had two bones, was 5% longer than the stiff one and could fold to half its length.

## Results

Feet that stand more than 1 cm off the ground, at a walk (1.4 m/s):

| Slope | Stiff leg, today | With a knee | Stiff leg, body lowered |
|---|---|---|---|
| up to 20° | 0% | up to 2% | 0% |
| 20 to 35° | 6% | 15% | 2% |
| 35 to 50° | 37% | 50% | 14% |

The stiff leg may stretch by 12%, which a jointed leg cannot. That is why the knee does worse. At a jog the numbers are close to these.

## The cause

The capsule of the bear has a radius of 0.11 m. On a slope it touches the ground at its side and not under its middle, so the middle of the bear is `0.11 * (1 / cos(slope) - 1)` above the ground. That is 1.7 cm at 30° and 4.5 cm at 45°, a third of the length of a leg. The model is drawn at the capsule's height, so it floats by the same amount.

Drawing the model lower by that distance cures most of it, with no new skeleton. Hips that follow the lowest foot help less.

## For the game

A small change in the place where the model is set from the body, for a floor that is not flat: lower it by the formula above, eased by the springs that are there. The lab did not check whether the soft body then touches the slope on its uphill side.

Nobody has looked for the gap in the running game. It should show best on a bear that stands still on a slope of 40°, seen from the side.

## Repeat it

`lab/setup.sh`, `cargo run --release` in `lab/motion/ground`, then `lab/motion/legs/run.sh`. The output is in `lab/results/m5-legs.txt`.

## Related pages

- [[Lab]]
- [[Approaches to movement|Broken Friends/Approaches to movement]]
- [[Findings for the game's sessions|Broken Friends/Findings for the game's sessions]]
- [[Skeletal animation|Background/Skeletal animation]]
- [[Character controllers|Background/Character controllers]]

## Sources

- The runs of December 27, 2026, with Broken Friends at commit 4dfe215: `rust/game/src/anim.rs`, `limbs.rs` and `bear.rs`.
