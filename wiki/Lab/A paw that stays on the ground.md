# A paw that stays on the ground

**A paw that stays on the ground** is an experiment on the crawl of the bear in Broken Friends (December 28, 2026). A bear with no legs pulls itself on its arms. Its paw goes 19 mm into a flat floor and slides 14 mm while it should hold still. The cause is one number. The arm may not get shorter than 0.8 of its length, but the body passes so close over the paw that it would have to. A limit of 0.58 cures it on flat ground. On slopes a second cause remains: a lying bear leans only 40 percent as much as the ground. With a body that lies along the slope, the paw stays in place on 10 to 30 degrees too.

## The cause

The arm turns at the shoulder and stretches toward its paw. The game allows 0.8 to 1.2 times its length. The shoulder of a lying bear is 9.1 cm above the ground and the arm is 17.2 cm long. So the paw can reach the ground only from 10.3 to 18.5 cm in front of the shoulder.

The paw lands about 18 cm in front and stays down while the body moves 11 cm. At the end it is 7 cm in front of the shoulder, and only 11.5 cm away from it. The arm wants 0.67 of its length and gets 0.8, so it pushes the paw through the floor and past its place.

## The test

The yes was fixed beforehand, for half, normal and twice the speed of the crawl, with two arms and with one. The paw is at most 3 mm under a flat floor and slides at most 3 mm. No limb turns more in a step, and the arms step no more often. The game's own tests pass.

Three changes were tried alone and together: a shorter arm, a landing in the middle of the reach, and a stand no longer than the reach. The game's own `anim.rs` ran for 6 s in each case.

| Worst of all speeds | Under the floor | Slide |
|---|---|---|
| Now, two arms | 30 mm | 18 mm |
| Now, one arm | 24 mm | 16 mm |
| Another landing place | 19 mm | 17 mm |
| A shorter stand | 23 mm | 16 mm |
| **Arm down to 0.58, two arms** | **0 mm** | **0 mm** |
| **Arm down to 0.58, one arm** | **0 mm** | **1.8 mm** |

- **One number is enough.** The two other changes add nothing once the arm may get short.
- **Nothing else changes** at the normal speed: the same steps and the same turns. At twice the speed a limb turns 26.4° in a step at most, where it was 25.1°. That misses the strict goal by a little.
- **On slopes** it is never worse, and better uphill: 11 mm under the ground at 20 degrees, 38 now. Downhill on one arm the slide of 31 mm stays. The next section cures the slopes.
- **Friends with other arms** (0.6 to 1.6 times) are cured too.
- The game's tests of the animation pass, with the change on and off.

## On slopes

The game leans the bear by 0.4 of the slope (`slope_lean`). That suits a bear that stands. A bear that lies should lie along the ground. With 0.4, its shoulder is only 4 cm over a rising slope of 30 degrees, not 9. The arm then has no room.

Four small changes, all only for a bear that lies:

1. It leans with the whole slope.
2. Its hips keep the distance to the slope that they have to a floor.
3. Its paws land as far along the slope as they do on a floor.
4. A stride is measured along the slope and not on the map.

Together with the 0.58, a crawl on a slope is the crawl on a floor, turned. The yes was fixed beforehand: at most 5 mm under the ground and 5 mm of slide. It had to hold on 10, 20 and 30 degrees, up, down and across, with two arms and with one.

| Worst case at the normal speed | Under the ground | Slide | Shoulder over the ground |
|---|---|---|---|
| Flat, now | 19 mm | 14 mm | 8.0 to 9.9 cm |
| Slopes of 10 to 30 degrees, now | 38 mm | 53 mm | 3.4 to 12.3 cm |
| The same with only 0.58 | 12 mm | 50 mm | 3.4 to 12.3 cm |
| **The same with all changes** | **0 mm** | **0 mm** | **8.0 to 9.9 cm** |

- **At twice the speed** the worst is 2 mm under and 3 mm of slide, where today has 55 and 61 mm.
- **Flat ground** stays as it is with 0.58 alone, to the last digit.
- **Rolling hills** 4 m long with up to 20 degrees: 1.5 mm under and 6.5 mm of slide at the normal speed. Now it is 36 mm for both. At twice the speed 13 and 16 mm are left, because the bear feels the slope only after a moment.
- **One goal was missed.** No limb was to turn over 10 percent more in a step. Downhill at 30 degrees with two arms it is 10.0 degrees a step, 7.4 now. Today the arm hangs at its longest there and the paw slides, so it turns less. On flat ground the same arm turns 13 degrees.
- No ray is cast more than before, and the game's 48 tests of the animation pass.

## For the game

A patch is ready: `lab/motion/limbs/ready/2-crawl.patch`, with a test of its own. [[Patches for the bear|Broken Friends/Patches for the bear]] says how to take it.

What is left for the eye: a soft arm that gets 42 percent shorter for a moment as the body passes over it. On a teddy bear this may look right. Nobody has seen it in the running game.

## Repeat it

`lab/setup.sh`, then `lab/motion/limbs/run.sh`. The programs are `src/bin/crawl.rs` and, for the slopes, `src/bin/slopes.rs`. The output is in `lab/results/`, in `m9-crawl.txt` and `m11-slopes.txt`.

## Related pages

- [[Lab]]
- [[One walk for many bodies|Lab/One walk for many bodies]]
- [[Losing a limb without a jump|Lab/Losing a limb without a jump]]
- [[The bear|Broken Friends/The bear]]
- [[New methods for movement|Broken Friends/New methods for movement]]

## Sources

- The runs of December 28, 2026, with Broken Friends at commit 4dfe215. Its `anim.rs` is the same at d218014, of December 27.
