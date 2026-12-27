# Losing a limb without a jump

**Losing a limb without a jump** is an experiment on the bear of Broken Friends (December 27, 2026). When the bear loses or gets a limb, its arms can turn by up to 150 degrees in one step of 1/60 s. The planned cure, an offset that fades out, helps, but it drags the feet over the ground. A look at where the jump comes from gave a better one: three small changes in `anim.rs` that let each limb start from where it is. They cost nothing, and the game's own 48 tests of these files still pass.

## The question

[[New methods for movement|Broken Friends/New methods for movement]] suspected the jump from reading the code. The yes was fixed beforehand: the largest turn of a limb in a step falls to under a third, the feet sink no deeper than today, and the pose costs at most 5 percent more.

## How it was tested

The game's `anim.rs`, `limbs.rs`, `spring.rs` and `climb.rs` ran in a small program with a flat floor. It tried all 32 changes of one limb that change the gait and leave the bear at least one limb, standing, walking and running, each at 24 moments of the stride.

## Where the jump comes from

1. **A forgotten spring.** Each paw hangs on a spring. While the bear crawls, the arm stands on the ground and nobody updates that spring. When the bear stands up again, the arm is aimed at the place where the spring was left long ago, and flies there and back.
2. **Planting at once.** A limb that starts to carry the bear is put on the ground in the same step.
3. **The lean** of a hop and the sway of a walk switch on and off in one step.

The cure for each: start the spring from where the paw is, let a limb that takes over take a normal step to its new place (the code for a step is there already), and let the lean and the sway follow with a short delay.

## Results

| | Now | Offset that fades, 0.2 s | Cure at the source |
|---|---|---|---|
| Limb turn in a step, worst | 151° | 52° | 45° |
| Limb turn in a step, middle of 96 cases | 41° | 20° | 13° |
| The same from crawling to one leg | 134° to 151° | 19° to 26° | 8° to 14° |
| Body turn in a step, middle | 9.8° | 2.3° | 3.6° |
| Deepest foot below the ground, worst | 50 mm | 75 mm | 50 mm |
| Standing foot off its place, middle | 32 mm | 89 mm | 35 mm |
| Time of a pose (2.2 µs) | 1 | 1.4 to 1.6 | 1.00 to 1.03 |

The 45° that are left belong to a running bear, whose legs turn by up to 37° in a step in any case.

**The lesson.** The fade treats every jump the same and hides its cause. The offset is correct mathematics ([[Motion matching|Background/Motion matching]]), but this pose is made from targets and springs, so the start of the springs can be set right instead.

## For the game

A clean patch is ready: `lab/motion/limbs/ready/1-limb-change.patch`, with a test of its own. [[Patches for the bear|Broken Friends/Patches for the bear]] says how to take it. The lab's version with a switch is `lab/motion/limbs/anim.patch`. Nobody has seen the jump or the cure in the running game. Most limbs come off in a tumble, where the ragdoll is shown, so the place to look is a leg that is sewn on while the bear crawls.

## Repeat it

`lab/setup.sh`, then `lab/motion/limbs/run.sh`. The output is in `lab/results/m3-limbs.txt`.

## Related pages

- [[Lab]]
- [[New methods for movement|Broken Friends/New methods for movement]]
- [[The bear|Broken Friends/The bear]]
- [[Gaits for a body with missing limbs|Background/Gaits for a body with missing limbs]]

## Sources

- The runs of December 27, 2026, with rustc 1.99.0 for Ballad Falls and 1.100.1 for Broken Friends.
