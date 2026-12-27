# How a zone is made

A **zone** in Broken Friends is a square of 2,048 by 2,048 meters that Rust makes from a [[seed|Background/Seeded randomness]] in a fixed order of steps. Each step reads the finished result of the steps before it. The order decides which parts of the world move when a session changes one rule, so it is the first thing to know before a change to world generation. This page describes the code of December 25, 2026 (commit aeb43d1). The general method is described in [[Layered world generation|Background/Layered world generation]].

## The order

The function `make_world` in `rust/game/src/terrain.rs` runs the steps on a worker thread. Steps 2 to 6 are inside `generate` in `highlands.rs`.

1. **Recipe.** The seed sets the wildness, seven dials and the palette, and from them the values of each system ([[Zone recipe|Broken Friends/Zone recipe]]).
2. **Base terrain** (`highlands.rs`). Noise bends the positions, and ridged noise makes the ranges and the valley floors.
3. **Erosion filter** (`erosion_filter.rs`). Layers of stripes down the slope cut gullies. The file is a port of Rune Skovbo Johansen's filter under the MPL-2.0 license ([[Erosion-like noise|Background/Erosion-like noise]]). Fine noise and `remove_spikes` follow.
4. **Drainage** (`drainage.rs`). On a grid with fewer samples (2 m), shallow hollows are filled, deep ones are partly filled, and rain is followed downhill. A full lake passes its water on, and a closed lake keeps it.
5. **Widths of the falls** (`fall_shape.rs`). Steep parts of the rivers get their width before the beds are cut, because a fall can only be as wide as its channel.
6. **Riverbeds, lakes, rivers and falls**, in that order. `highlands.rs` cuts the beds, `water.rs` fills the lakes and ponds, `rivers.rs` and `channel.rs` make the rivers, and `fall_site.rs` shapes the falls. All but the lake step change the ground so that it fits the water ([[Rivers and falls as one shape|Broken Friends/Rivers and falls as one shape]]).
7. **Caves** (`caves/`). They read the heights, the rivers and the smoke front ([[Cave shapes in code|Broken Friends/Cave shapes in code]]).
8. **Joins** (`joins.rs`). Streams run from some cave mouths and slopes down to a river, a lake or another stream, and cut small beds.
9. **Rock ledges** (`crags.rs`). Steep, dry slopes get cliffs and steps. The code keeps away from water, mouths and thin cave roofs.
10. **Obstacles** (`obstacles.rs`). Some of them dig pits.
11. **Settle.** `Water::settle` floods ground that is now lower than the water beside it, and dries ground that is now above it. A lake only floods a hollow that it can fill.

The [[rock forms|Broken Friends/Rock forms]] and the [[ground scatter|Broken Friends/Ground scatter]] come after that and change nothing in the ground.

## What moves what

A change in steps 2 to 4 moves every lake and river, and with them the falls, the caves near them, the obstacles and the props. `plan/variety.md` records what that costs. When the layout of the terrain was changed in a test of 30 seeds, 13 zones went over a gate of the world audit. The layout is not a knob of the recipe yet.

The ledges show the opposite choice. They came late, on December 24, 2026, and run after the water and the caves. No lake, river, fall or cave moved because of them. Only the obstacles, the props and the rock forms found new places.

A step that must come late but can touch water needs `settle` after it. `make_world` calls it twice, after the ledges (for the beds of the streams from step 8) and after the obstacles. Inside step 6, `rivers.rs` and `fall_site.rs` also call it once each.

## Keeping the caves in place

Before December 23, 2026, a small change of the ground could give a zone entirely different caves. Three changes in `caves/build.rs` made the layout steady:

- **Forked numbers.** Each step, try, room and tunnel takes its own random numbers (`Rng::fork`). A try that fails on changed ground no longer shifts the numbers of all later steps.
- **A key from the place.** The numbers of a cave system come from the position of its first mouth, not from its place in a list. A system that disappears does not renumber the others.
- **Rounded inputs.** Rooms under a thin roof go down in steps of 2 m, so a change of a few centimeters usually changes nothing.

After this, 98 percent of the rooms stay after a small change of the ground (row S-262). The test `a_small_change_of_the_ground_keeps_the_caves` guards it. It fails if 93 percent or less of the rooms, the mouths or the rock forms stay.

## Real landscapes and the knobs

The rows S-221 and S-263 still plan new landscapes in `highlands.rs`. [[Landscape types and their sizes|Background/Landscape types and their sizes]] gives heights, slopes and distances of real ones. Held against the values of commit aeb43d1, four things stand out. Nothing here was tried in the game.

- **The spacing of the gullies is the same in every world.** The seeded values change the relief (300 to 560 m), the ridges, the strength of the erosion and some others, but not the size of the gullies. That size is `scale` in `erosion_filter.rs`, 0.15 of 2,048 m. The largest gullies are thus about 300 m apart, and four finer layers of about 150, 77, 38 and 19 m, each weaker than the last, cut their sides. In nature the smallest valleys that do not branch are 30 to 320 m apart, depending on rain and rock, so real hills differ in just this respect. The two measures compare only roughly. Still, a seeded `scale` may make two worlds look more different than another change of the relief, and it would move every river and lake.
- **What fits in 2 km.** About 60 to 80 hollows of cone karst as in Jamaica, with cones of 30 to 130 m. One to three cinder cones of 100 to 150 m. A canyon like the Black Canyon, 555 m deep and 335 m wide at the rim. A field of rock pillars of about 200 m. The Grand Canyon, 16 km wide and 1.6 km deep, does not fit, not even one side of it, so its steps would have to be scaled down. The Black Canyon would take nearly all of the relief of the most rugged world.
- **Cone karst fights the drainage.** Its hollows are closed and about 100 m deep, and the water leaves through the ground. As the code stands, every hollow deeper than `shallow_basin_m` gets a flat floor of a fifth of its depth and then a lake. In a plain world one lake in four is full to the rim, and in a seeded one 5 to 70 percent, by how wet it is. They need a rule that keeps them dry, and each is a natural place for a sinkhole mouth.
- **Slopes say what a hill is made of.** Loose cinders rest at 25 to 32 degrees, a gravel fan at the foot of a range at 4 to 8. The badlands change their angle from layer to layer. A gentle, even fan below a steep face is missing in the generator, and it is also easy ground to walk on.

## Rules for new code

These follow from the code and the plan.

- Put a new step as late as it can go, and let it keep away from what is finished.
- Give each random choice its own name or fork. A knob of the recipe uses `hash(zone seed, name)`.
- Use the functions of `detmath`, not `sin`, `cos`, `exp`, `powf` or `hypot` of the standard library, whose last bits can differ between systems ([[Floating-point determinism|Background/Floating-point determinism]]). Not all code follows this yet. `channel.rs` and `rivers.rs` still use `powf`, `exp` and `ln` of the standard library where they shape the ground, and `hypot` is in many files ([[Findings for the game's sessions|Broken Friends/Findings for the game's sessions]]).
- A sum over many threads must not depend on the order of the threads. The code writes each row of a map on its own.
- A change that must not move a zone keeps the numbers of the fingerprint test (`fingerprint.rs`), which stores one hash for each part of seeds 1, 7 and 42. A change that moves a zone on purpose stores the new numbers and says so in its commit.

## Related pages

- [[Zone recipe|Broken Friends/Zone recipe]]
- [[Faults in generated zones|Broken Friends/Faults in generated zones]]
- [[Depression filling|Background/Depression filling]]
- [[Flow accumulation|Background/Flow accumulation]]
- [[Checking generated worlds|Background/Checking generated worlds]]

## Sources

The game repo `nowmichaelclark/brokenfriends` at commit aeb43d1: `rust/game/src/terrain.rs`; the module comments of the files named above in `rust/worldgen/src/`; `game/systems/world.md` and `game/systems/cave-rooms.md`; `plan/variety.md`; row S-262 in `plan/rows.md`.
