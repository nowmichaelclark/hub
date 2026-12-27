# A rope with a spike

**A rope with a spike** is a set of tests for an item that Mikey plans for the bear of Broken Friends (December 27, 2026): a rope with a spike that hooks into things like cave walls. The lab asked three things. What can a spike reach in the game's worlds? How should the rope be simulated? What do the rules of movement do to a swing? The answers: caves are full of places to hook, the rope should be one exact distance with bend points and not a chain of bodies, and today's rule for the air eats the speed of a swing.

## What a spike can reach

From places where the bear can stand in 24 seeded zones, the lab threw rays in 192 directions, 15 to 87° above level.

| Length of the rope | In caves: a hook 2 m up | In caves: a hook 5 m up | Near a steep face: a hook 2 m up | Other open ground: a hook 2 m up |
|---|---|---|---|---|
| 5 m | 68% | 13% | 29% | 3% |
| 8 m | 89% | 74% | 44% | 7% |
| 10 m | 92% | 84% | 48% | 9% |
| 15 m | 95% | 91% | 54% | 12% |
| 20 m | 97% | 93% | 59% | 13% |

- **Caves are the home of this item.** With 10 m of rope, the middle place in a cave has a hook 7.3 m above the bear, and most of the best ones hang over it, so that it can swing free.
- **Caves are narrow, though.** The nearest wall to the side is 2.2 m away in the middle case. Wide swings fit only in the large rooms.
- **On open ground** the spike is a tool for faces. Rocks and arches were not counted, so the true numbers are higher.
- **8 m is enough in caves**, and 15 m on steep land, by the rule written before the run. 10 to 12 m would serve both.

The game builds the solid walls of a cave only within 20 m of the bear, so no hook can hold beyond that, and a rope of 15 m stays inside.

## How to simulate the rope

A bear on 6 m of rope, let go at 60°, at 60 steps a second:

| Rope | Too long at worst | Height left after 10 s | Cost of a step |
|---|---|---|---|
| One distance, speed from the place | 0% | 70% | under 0.1 µs |
| One distance, and the height sets the speed | 0% | 100% | under 0.1 µs |
| 24 points, 10 passes, rope of 120 g | 127% | 39% | 5 µs |
| 24 points, 160 passes | 8% | 51% | 90 µs |
| 24 points, 10 small steps | 12% | 91% | 7 µs |
| 24 bodies in Rapier, 4 passes | 24% | 92% | 50 µs |
| 24 bodies in Rapier, 16 passes | 1.4% | 100% | 164 µs |

A light rope of 30 g makes every chain worse, up to an explosion with Rapier's usual four passes. Only the one distance whose height sets its speed meets all three marks: under 2% too long, 95% of the height, under 20 µs. [[Rope simulation|Background/Rope simulation]] explains the methods, and names the maker of *Spider-Man 2* who published this one.

**Losing height is no fault in itself.** The simple way loses a third of the height in 10 s, which feels like a real rope with drag. The other way loses nothing, so that the drag can be a number that is tuned.

**Bends.** The bear went 9 m down 600 real steep faces on a rope from the top. A straight rope cut through the rock on every one of them, 2.4 m deep in the middle case. With bend points, no rope was ever more than 5 cm inside the rock. It took five bends in the middle case and twelve at most, about 6 µs a step, and on the way back up all bends came off again on 99% of the faces. So a rope down a face needs bends from the first day, while a swing in the free air of a cave rarely does.

## What the air does to a swing

The bear lets go of a 6 m swing at the best moment. Free flight takes it 7.8 m past the hook, or 10.8 m if it lands 6 m lower.

| Rule for the air | Stick ahead | No stick |
|---|---|---|
| Today | 79 to 93% of the free flight | 48 to 67% |
| *Quake* | 100% | 100% |
| Keeps speed above the run, the stick can brake | 100% | 100% |

Today `walk` in `bear.rs` pulls the speed in the air toward the speed of the stick, at most 3.2 m/s. That is right for a jump and wrong for a swing, a launch or a slide off a ledge. The third rule leaves every normal jump as it is, because it acts only above the speed of a run.

## For the item

- The spike holds where a ray hits something with a grip. Ground, rocks and cave walls already carry a value for it, from 0.1 for sand to 1.0 for rust rock, so soft ground can let the spike slip.
- The physics of the bear: one distance to the last bend, taken off its velocity in the same step. No body and no joint in Jolt.
- The picture of the rope: the six-point thread in `verlet.rs` with more points, drawn between the bends, with no force on the bear.
- Climbing the rope and reeling in are the same act, a shorter distance. A swing gets wider when the rope gets shorter near the bottom.
- When a tumble starts on the rope, the ragdoll needs one joint from a paw to the last bend. That was not tested.

None of this is built, and nobody has decided how the bear throws, aims or holds the rope. [[Swinging and grappling in games|Background/Swinging and grappling in games]] shows how other games answered that.

## Repeat it

`lab/setup.sh`, then in `lab/motion/ground` `cargo run --release` and `cargo run --release --bin hooks`, and `cargo run --release` in `lab/motion/rope`. The rope of bodies is part of `lab/motion/physics`. The output is in `lab/results/m7-rope.txt` and `m6-physics.txt`.

## Related pages

- [[Lab]]
- [[Approaches to movement|Broken Friends/Approaches to movement]]
- [[Caves|Broken Friends/Caves]]
- [[Climbing|Broken Friends/Climbing]]
- [[Momentum in player movement|Background/Momentum in player movement]]

## Sources

- The runs of December 27, 2026, with Broken Friends at commit 4dfe215: the worlds of `rust/worldgen`, `rust/game/src/bear.rs` and `verlet.rs`.
