# A paw that stays on the ground

**A paw that stays on the ground** is an experiment on the crawl of the bear in Broken Friends (December 28, 2026). A bear with no legs pulls itself on its arms. Its paw goes 19 mm into a flat floor and slides 14 mm while it should hold still. The cause is one number. The arm may not get shorter than 0.8 of its length, but the body passes so close over the paw that it would have to. A limit of 0.58 cures it on flat ground.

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
- **On slopes** it is never worse, and better uphill: 11 mm under the ground at 20 degrees, 38 now. Downhill on one arm the slide of 31 mm stays, because there the arm is too short and not too long.
- **Friends with other arms** (0.6 to 1.6 times) are cured too.
- The game's tests of the animation pass, with the change on and off.

## For the game

In `anim.rs`, where the limbs aim at their targets, the arms of a crawl have the limits `(0.8, 1.2)`. Make the first `0.58`. The legs already go down to 0.72.

What is left for the eye: a soft arm that gets 42 percent shorter for a moment as the body passes over it. On a teddy bear this may look right. Nobody has seen it in the running game.

## Repeat it

`lab/setup.sh`, then `lab/motion/limbs/run.sh`. The program is `src/bin/crawl.rs`, and the output is in `lab/results/m9-crawl.txt`.

## Related pages

- [[Lab]]
- [[One walk for many bodies|Lab/One walk for many bodies]]
- [[Losing a limb without a jump|Lab/Losing a limb without a jump]]
- [[The bear|Broken Friends/The bear]]
- [[New methods for movement|Broken Friends/New methods for movement]]

## Sources

- The runs of December 28, 2026, with Broken Friends at commit 4dfe215.
