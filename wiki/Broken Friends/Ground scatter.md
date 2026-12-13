# Ground scatter

**Ground scatter** is the layer of rocks, pebbles and dead shrubs that Broken Friends places on the ground of each zone. The same seed always gives the same props, they are made in code with no imported art, and the whole layer has at most 4 ms of the 16.6 ms frame. Row S-108 built it in November 2026.

## Placement from a hash grid

Each class of prop has its own global grid of cells, and a cell holds at most one prop (`rust/worldgen/src/scatter.rs`). A hash of the cell number and the zone seed gives the prop's size, its place inside the cell and the chance that it exists at all. Because nothing else is needed, no list of props is stored, and any part of the zone can be made on its own. The ground changes the chance: rocks like steep rock and clumps and avoid lake beds, pebbles like riverbeds and rocky ground, and shrubs stand in patches on gentle soil. No prop stands near the start point or where an [[obstacle|Broken Friends/Obstacles]] is. A rock sits on the lowest ground under it and sinks a little into the slope. The [[zone recipe|Broken Friends/Zone recipe]] gives each zone its own scatter values.

| Class | Cell | Draw range | Chance on average ground | Size |
|---|---|---|---|---|
| Rock | 5 m | 320 m | 0.35 | 0.18 to 3.2 m wide |
| Pebble | 0.9 m | 50 m | 0.90 | 2.5 to 10 cm wide |
| Shrub | 4 m | 110 m | 0.22 | 0.3 to 1.1 m high |

## Shapes made in code

- **Rock:** an icosphere with one subdivision, 80 triangles, with random bumps. One variant is a round boulder and the other a flat slab.
- **Pebble:** an icosahedron of 20 triangles with bumps.
- **Dead shrub:** about 100 to 200 triangles. Its skeleton grows by space colonization: a cloud of attractor points fills the crown, and each branch tip grows one step toward the points nearest to it. Each branch is as thick as the branches above it together, and each is a three-sided prism.

All shapes use flat shading and a darker foot (`props.rs`). The code is about 100 lines. The research looked at a plant generator by TanTan that also uses space colonization, but did not use it, because its license was unclear.

## Chunks and draw calls

The game makes chunks of cells near the camera, a few each frame within a time budget, and frees the far ones (`rust/game/src/scatter.rs`). A chunk does not need its neighbors, because each prop stays inside its own cell. Each chunk draws each shape with one MultiMesh, which draws many copies of one mesh in a single draw call, so a whole chunk is one node that Godot's visibility range can hide at once. Each chunk node sits in the middle of its chunk, and its range gets half the chunk's diagonal as a margin. The draw distance from the smog can shorten the ranges further ([[Smog and the smoke edge|Broken Friends/Smog and the smoke edge]]).

## Collision only near the bear

Thousands of physics bodies for the whole zone would cost memory and start time, so a pool of 80 bodies moves to the rocks that are within 16 m of the bear and wider than 0.25 m. Each uses the convex hull of the rock's mesh and has a grip of 0.9, so the bear can climb a rock. Pebbles and shrubs have no collision.

## Cost

A hand count gave about 40 draw calls for rocks, 40 for shrubs and 20 for pebbles at full range in open ground, with about 2,000 pebbles in range. These numbers were counted by hand, not measured, and the cloud container cannot measure frame time, so the real cost comes from Mikey's laptop: the debug overlay has a `scatter:` line with the chunks, props, bodies and build time, and the last item of the dev menu turns the scatter off to measure the difference. In an earlier cloud run at the start of seed 1, with an older pebble setting, a chunk took about 0.45 ms to make.

## Sources

The game repo `nowmichaelclark/brokenfriends`: `plan/research/scatter.md`; `plan/tech.md`; `game/systems/world.md`; and the code in `rust/worldgen/src/scatter.rs`, `rust/worldgen/src/props.rs` and `rust/game/src/scatter.rs`.

The research notes cite these outside sources:

- Adam Runions and others, "Modeling trees with a space colonization algorithm", 2007.
- TanTan, [shrubbery](https://github.com/TanTanDev/shrubbery), studied only.
- Godot documentation on MultiMesh and visibility ranges.

## See also

- [[How the game is built|Broken Friends/How the game is built]]
- [[Zone recipe|Broken Friends/Zone recipe]]
- [[Seeded randomness|Background/Seeded randomness]]
