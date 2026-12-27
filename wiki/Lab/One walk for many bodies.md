# One walk for many bodies

**One walk for many bodies** is an experiment on the animation of Broken Friends (December 28, 2026). The plans name other friends made from the same code, with other sizes of head, arms and legs. The lab put 500 such bodies on today's walk. With all limbs, every one of them walks and runs as well as the bear. On one leg, 45 percent do not, because a friend with short legs hops too far. Two small changes to the hop repair every one.

## The question

`plan/inbox.md` has the idea of friends from a recipe. The bear has stiff limbs with no knees. The lengths in the animation are fixed numbers for the bear, such as a stand of 11 cm. Do they carry a friend with legs of 9 cm or of 23 cm?

Friends with four legs are not in the plans, so they were not tested.

The yes was fixed beforehand. In 95 percent of the bodies, three things stay within 1.5 times the bear's own: how far a planted foot slips, how deep a foot sinks for its leg, and how far a limb turns in a step.

## The method

The game's own `anim.rs` on the flat floor of its tests, for 500 random bodies. Legs, arms, hips and feet each have a size from 0.6 to 1.6 times the bear's. Each body stands, walks at 1.4 m/s and runs at 3.2 m/s. Then it does the same on one leg, at the lower speed that the game gives a bear on one leg.

The slip is measured along the ground. A first count also took the height of the sole, and blamed long feet for standing on their toes, which the walk does on purpose.

## Results

| | Bodies that pass | Fail by slip | Fail by turn |
|---|---|---|---|
| Whole: standing, walking, running | **100%** | 0% | 0% |
| **All cases, with one leg** | **55%** | 45% | 23% |
| Lengths and speeds from the leg, everywhere | 54 to 58% | 23 to 33% | 19 to 26% |
| Hop shorter | 73% | 0% | 27% |
| Foot down for a shorter part of the hop | 73% | 19% | 23% |
| **Both, only in the hop, only for short legs** | **100%** | 0% | 0% |

A second set of 500 bodies gave the same answer: 55 percent now, 100 with both changes.

- **Arms, hips and feet do no harm.** The leg alone decides.
- **Why the walk is safe:** a planted foot stays on its place in the world, and the leg turns and stretches to it. The walk takes short steps for its legs, so even a leg of 0.6 reaches.
- **Why the hop is not:** one leg has to carry the body over a long way. A short leg turns 20° in a step where the bear's turns 9°, and at the end it cannot reach its foot.
- **The textbook rule did not help.** Animals of all sizes move alike if steps grow with the leg and speed with its square root ([[Body size and gait|Background/Body size and gait]]). Here it made short legs turn faster at the walk and long legs slip in the hop. A friend moves at the speed of the bear, not at the speed that suits its size.

## For the game

When a friend gets legs shorter than the bear's, change three numbers of `AnimParams` in the hop alone: `stride_base`, `stride_per_speed` and `hop_duty`. Multiply each by the friend's leg over the bear's leg. Legs that are longer need nothing. The bear itself does not change.

**Also seen:** a bear that crawls on its arms has its own small faults on a flat floor. The paw goes up to 19 mm below the ground and slides up to 14 mm. This is the bear of today, not a friend. Nobody has looked at it in the running game.

Not tested: slopes, soft ground, climbing, the head and the ears of other sizes, and how it looks.

## Repeat it

`lab/setup.sh`, then `lab/motion/limbs/run.sh`. The program is `src/bin/bodies.rs`, and its output is in `lab/results/m8-bodies.txt`.

## Related pages

- [[Lab]]
- [[Losing a limb without a jump|Lab/Losing a limb without a jump]]
- [[Stiff legs on real ground|Lab/Stiff legs on real ground]]
- [[New methods for movement|Broken Friends/New methods for movement]]
- [[Body size and gait|Background/Body size and gait]]
- [[Gaits for a body with missing limbs|Background/Gaits for a body with missing limbs]]

## Sources

- The runs of December 28, 2026, with Broken Friends at commit 4dfe215.
