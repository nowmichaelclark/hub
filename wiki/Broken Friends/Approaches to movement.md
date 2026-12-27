# Approaches to movement

**Approaches to movement** compares four ways to build how the bear of Broken Friends moves, from the research and the lab tests of December 27, 2026. Mikey asked for it to narrow down the choice, and added that the bear may soon get a rope with a spike. The recommendation is the second way: keep the bear's quick controls and its procedural pose, and let the speed that it already has count for more. The choice is Mikey's. Nothing on this page is built.

| | A. Today, with repairs | B. Today, plus speed that lasts | C. A physics body all the time | D. A skeleton with clips |
|---|---|---|---|---|
| Who moves the bear | Code, from the stick | Code, from the stick and from the speed it has | The physics engine, with motors | Code, or the clip itself |
| Known example | The present game | *Overgrowth*, *Super Mario 64* | an [[active ragdoll|Background/Active ragdolls]] | *Uncharted*, *Horizon Zero Dawn* |
| Tumbles in a walk over steep land | 0.56 | 0.04 | not tested | as A |
| Works with every set of limbs | yes | yes | yes, but the limbs stop mattering | needs clips for each set |
| Work | small | medium, in steps | large | large, with no clips to start from |
| The rope | hangs, but does not swing well | hangs and swings | natural to hang, hard to keep steady | hangs and swings, with clips for each pose |

## What the bear needs

- **R11:** climbing like *Breath of the Wild*, and a slide that can keep its speed and end in a tumble.
- **R12 and R18:** a bear that loses limbs and goes on, with movement made from the surface and from the limbs that are left.
- **R21:** a button to let go.
- **R33:** land that is interesting to move, climb and swim in.
- **R5:** 60 frames a second on integrated graphics.

Mikey found the walk, the climb and the stamina good enough and liked the camera least, so nothing here should make the walk slower to answer. Experiments agree: players with a slow character do worse, also when they do not notice the delay ([[Responsiveness of game controls|Background/Responsiveness of game controls]]).

## A. Today, with repairs

**What it is.** The bear stays as [[The bear|Broken Friends/The bear]] describes: a capsule that code moves, and a pose made of layers on top. Only the known faults go: the model that floats on slopes ([[Stiff legs on real ground|Lab/Stiff legs on real ground]]) and the arm that jumps when a limb is lost ([[Losing a limb without a jump|Lab/Losing a limb without a jump]]).

**What it gets.** The safest way. The controls are quick: 0.17 s to full speed, against 0.12 to 1.07 s in the other games of the test.

**What it costs.** The land stays scenery for the walk. A hill changes the speed by a tenth or two, a face of more than 50° is a fall, and a tumble takes the game out of the player's hands for about 3 s.

**The rope.** The bear can hang and climb. A swing loses its speed as soon as the bear lets go, because the air pulls it back to the speed of the stick.

## B. Today, plus speed that lasts

**What it is.** The same body, the same stick and the same pose. Four parts are added, each one useful alone and each with a switch:

1. **A seat slide.** Over a steep edge the bear sits down and slides, and its paws hold it back. A tuck makes it faster and riskier.
2. **A way out of a tumble.** After about 0.3 s, near ground that is flat enough, the let-go button turns the tumble into a roll, and the bear keeps a part of its speed.
3. **Air that keeps speed.** Above the speed of a run, the stick can brake and turn but no longer cuts the speed.
4. **A lean of the speed by the slope,** mild and only if Mikey likes it.

**What it gets.** On the game's own land, tumbles fall from 0.56 to 0.04 in a walk, and a way down of 10 m or more takes 22 s and not 26 ([[Hills that matter to the walk|Lab/Hills that matter to the walk]]). The hard tumble stays for real mistakes, with its comedy and its torn seams. It fits R11 almost word for word, gives R21 a second use, and makes steep land something to play with, as R33 asks.

**What it costs.** New states that touch climbing, tumbling and the camera, and a pose for the seat slide with each set of limbs. In the lab, 13% of the tries to reach a point failed, against 11% today, so the climb after a slide needs a look. On gentle ground it changes little: no detour became worth it.

**The rope.** The best fit. A rope is one more rule on the speed that the bear already has: in each step, take away the part that leads off the end of the rope. It costs under 0.1 µs, the swing keeps its speed into the air, and the roll catches the landing.

## C. A physics body all the time

**What it is.** The ragdoll of the tumble, always on, with motors that hold the pose and a hand that keeps it upright.

**What it gets.** Every push, slope and collision answers by itself. In the lab it was quick enough, crossed all the ground up to 30°, and cost about 0.03 ms a step ([[A bear moved by physics|Lab/A bear moved by physics]]).

**What it costs.** What moves the bear is the hand, so a bear with no legs is as fast as a whole one, against R12. The standing feet slide at nearly the speed of the bear. Climbing, holds and swimming would have to be built again. Such bodies have to be tuned part by part.

**The rope.** It looks natural, since the body dangles by itself. But a chain of bodies stretches under the bear, and even good settings cost 164 µs a step in the test. One distance works here too, so the rope is no reason to choose C.

**A good part to keep:** the ragdoll for the tumble and for a hit on the rope, as today.

## D. A skeleton with clips

**What it is.** The usual way of large games: a skeleton, clips made by an artist or recorded, blend spaces and state machines, or [[Motion matching|Background/Motion matching]]. [[Skeletal animation|Background/Skeletal animation]] explains the parts.

**What it gets.** The richest poses, and ready tools in Godot.

**What it costs.** Clips for walking, climbing, swimming, falling and hanging, for each set of limbs that is left, from someone who draws them. A system that adapts clips to the ground could not change the number of legs during play. It goes against R18, and the classic bear has no knees or elbows for a skeleton to bend. Even the ground contact did not get better: a leg with a knee missed the ground more often than the stiff one.

**The rope.** It works as in B, since code would hold the rope, but each pose on it is another clip.

## Why B

It is the only way that makes the steep land worth more without giving up what already works. It can be built one part at a time, and each part can be judged by playing. It also prepares the rope: parts 2 and 3 are what a swing needs, whether or not the rope comes.

**The order that carries the least risk:** first the repairs of A, then the air that keeps speed, then the way out of a tumble, then the seat slide, and the lean last. After each one, a short play by Mikey.

## The rope with a spike

The full tests are on [[A rope with a spike|Lab/A rope with a spike]]. In short:

- **Where it works.** Caves are the place for it: with 10 m of rope, 84% of the places have a hook 5 m or more above the bear. On open ground it is a tool for faces.
- **How long.** 10 to 12 m. The game makes solid cave walls only within 20 m of the bear.
- **How it holds.** One exact distance to the last bend, and a new bend where the line meets rock. A straight rope would cut 2.4 m deep into the middle one of 600 real faces.
- **What the player does.** Open: a throw that is aimed, or one that finds the nearest good place, as in *Spider-Man 2* and *Flinthook*, where the game picks the point ([[Swinging and grappling in games|Background/Swinging and grappling in games]]).
- **What limbs do.** A natural rule from the game's own table: with one arm the bear hangs and climbs the rope slowly, with none it can only be tied to it.

## What is not known

- All tests are models of the rules, with no camera, no cave floor and no rock forms on the walks. Nobody has played any of this.
- The physics test used the Rapier engine. The game runs on Jolt.
- The times are from a cloud computer. Only the ratios count.
- The worlds are those of commit 4dfe215. On the same day the game got new cliffs with ledges, which may change how often a walk meets a steep face.
- No talk or paper about how the walking hero of *Death Stranding* works inside was found. What is known about it is on [[Traversal in games|Background/Traversal in games]] and [[Third-person character movement|Background/Third-person character movement]].

## Related pages

- [[New methods for movement|Broken Friends/New methods for movement]]
- [[Climbing|Broken Friends/Climbing]]
- [[Coming apart|Broken Friends/Coming apart]]
- [[Findings for the game's sessions|Broken Friends/Findings for the game's sessions]]
- [[Momentum in player movement|Background/Momentum in player movement]]

## Sources

- The lab tests M4 to M7 of December 27, 2026, in `lab/questions.md` and `lab/results/`.
- Broken Friends: `plan/decisions.md` (R5, R11, R12, R18, R21, R33), and `rust/game/src/bear.rs`, `anim.rs`, `limbs.rs`, `tumble.rs` and `verlet.rs` at commit 4dfe215.
- The background pages named above, with their outside sources.
