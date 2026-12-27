# A bear moved by physics

**A bear moved by physics** is an experiment for Broken Friends (December 27, 2026). Today the bear is moved by code and becomes a ragdoll only after a hard hit. Could it be a physics body all the time? It can: it is quick enough, cheap enough, and walks with any limbs. But a hidden hand does the walking, so the limbs stop mattering and the feet slide. The same test showed something more useful. A bear that tumbles could be back in the player's hands after 0.3 s, not after 2.

## The questions

1. Physics all the time is worth it if the bear walks 20 m of ground up to 30° in 95% of the tries, reaches 90% of its speed within 0.25 s, does so with one leg too and no new numbers, and costs under 0.1 ms a step.
2. Rolling out of a tumble is worth it if it halves the middle time without control.

## How it was tested

The six bodies of the game's ragdoll (`tumble.rs`) ran in the Rapier engine at 60 steps a second, and not in Jolt, which the game uses. Motors held the joints on the pose of a walk. A soft hand kept the body upright and pushed it along, with one set of numbers for every set of limbs. The ground came from 24 seeded zones.

## Physics all the time

| | All limbs | One leg | No legs |
|---|---|---|---|
| Arrives, 192 walks at a jog | 100% | 100% | 100% |
| Seconds to 90% of its speed, middle | 0.22 | 0.18 | 0.22 |
| Time for 20 m at a jog | 6.5 s | 6.5 s | 6.4 s |
| Standing feet slide at this part of its speed | 90% | 83% | no feet |

A step took about 0.03 ms. By the written rule this is a yes, but the rule had missed two things.

- **The limbs stop mattering.** A bear with no legs is as fast as a whole one, because the hand carries both. R12 wants the loss of a limb to be felt, so the speeds would have to be written by hand again, as today.
- **The feet slide.** Stiff legs with one joint at the hip cannot be lifted over the ground, so they are dragged. The answer would be to hide the real legs and draw others, which is the present design with more parts.

## A way out of a tumble

*Overgrowth* lets the player roll out of a fall as soon as there is ground below that is flat enough. The lab threw the ragdoll 240 times at the foot of a face, at 8 to 14 m/s.

| | Middle | Slowest tenth |
|---|---|---|
| Comes to rest by itself | 1.92 s | 4.50 s |
| Could roll out | 0.30 s | 0.80 s |
| Could roll out, once under 4.5 m/s | 0.37 s | 1.97 s |

After the rest, the game adds the time to stand up. In Mikey's playtests a tumble took 3.1 s on average. So rolling out more than halves the time without control, which is a yes.

R21 already has a button to let go. The same button could end the tumble: press it near the ground and the bear rolls onto its feet and keeps a part of its speed. A player who does nothing gets the whole tumble, with all its comedy.

## Repeat it

`lab/setup.sh`, `cargo run --release` in `lab/motion/ground`, then in `lab/motion/physics`. The output is in `lab/results/m6-physics.txt`.

## Related pages

- [[Lab]]
- [[Approaches to movement|Broken Friends/Approaches to movement]]
- [[A rope with a spike|Lab/A rope with a spike]]
- [[Coming apart|Broken Friends/Coming apart]]
- [[Active ragdolls|Background/Active ragdolls]]
- [[Getting up after a fall|Background/Getting up after a fall]]

## Sources

- The runs of December 27, 2026, with rapier3d 0.36.1 and the numbers of `rust/game/src/tumble.rs` at commit 4dfe215.
- The rule for rolling out: [`aschar.as`](https://github.com/WolfireGames/overgrowth/blob/main/Data/Scripts/aschar.as) in the source code of *Overgrowth*.
