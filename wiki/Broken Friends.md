# Broken Friends

**Broken Friends** is a 3D game for PC in which the player is a small, old teddy bear that explores a procedurally generated world: hot, post-apocalyptic and full of smog. The bear walks, jumps and climbs, and it can tear and lose limbs and sew them back on. The game is made with Godot 4 and Rust, it is open source under the MIT license, and it must run at 60 frames per second at 1080p on a laptop with integrated graphics.

- Code, plans and builds: <https://github.com/nowmichaelclark/brokenfriends>

## Status

As of November 2026, demo 1 is built and being tuned: one zone of 2 × 2 km of scorched highlands, made from a [[seed|Background/Seeded randomness]], with the bear's procedural animation, climbing, ragdoll tumbles, seeded obstacles and a wall of dark smoke at the zone's edge. Demo 2 adds water and caves, and its plan is in `plan/demo-2.md`. The 3D game was started from zero in November 2026; the older 2D creature-care version is kept in the repo's `archive/2d/` folder and on its `2d-concept` branch.

## Open choices

- [[Open technical choices|Broken Friends/Open technical choices]]: the renderer, Terrain3D and the version pins, with a recommendation for each.

## Where to read more

The repo holds the live state: the agenda in `plan/QUEUE.md`, Mikey's decisions in `plan/decisions.md`, the specs in `plan/demo-1.md` and `plan/demo-2.md`, and how the game is built in `plan/tech.md`. As decided in November 2026 (decision R26), research goes in this wiki, and the pages below explain how the systems work and why.

## Demo 2: water and caves

- [[Water bodies|Broken Friends/Water bodies]]: lakes, ponds and rivers from the drainage of the heightmap.
- [[Water rendering|Broken Friends/Water rendering]]: cheap water in Godot's Mobile renderer.
- [[Waterfalls|Broken Friends/Waterfalls]]: tall and wide falls, and their cost.
- [[Swimming|Broken Friends/Swimming]]: floating, thick water, banks and wet fur.
- [[Caves|Broken Friends/Caves]]: the cave graph, the signed distance field and the meshes.
- [[Cave mouths|Broken Friends/Cave mouths]]: holes in Terrain3D and the rim meshes.
- [[Cave light|Broken Friends/Cave light]]: darkness, light sources and water underground.
- [[Rivers and falls as one shape|Broken Friends/Rivers and falls as one shape]]: how the code of December 2026 shapes ground and water from one curve.
- [[Cave shapes in code|Broken Friends/Cave shapes in code]]: how the cave field is joined, meshed and read.

## Demo 1: the bear and the frame

- [[The bear|Broken Friends/The bear]]: the bear's shape, fur and procedural animation, made in code.
- [[Coming apart|Broken Friends/Coming apart]]: seams that tear, the tumble, lost limbs, sewing and gaits with fewer limbs.
- [[Climbing|Broken Friends/Climbing]]: the wall-climbing state of the controller.
- [[Obstacles|Broken Friends/Obstacles]]: seeded dangers and helps, from crumbling crust to thorns that tear seams.
- [[Ground scatter|Broken Friends/Ground scatter]]: rocks, pebbles and dead shrubs from a hash grid, drawn with MultiMesh.
- [[Smog and the smoke edge|Broken Friends/Smog and the smoke edge]]: fog, the smoke wall and the detail budget.
- [[Integrated GPU speed|Broken Friends/Integrated GPU speed]]: from 80 ms to 12 ms on an Intel GPU.
- [[Desktop freezes|Broken Friends/Desktop freezes]]: long stops that come from the compositor.

## The world from a seed

- [[Zone recipe|Broken Friends/Zone recipe]]: how a seed chooses the character of a zone with dials, heroes and knobs.
- [[How a zone is made|Broken Friends/How a zone is made]]: the order of the generator's steps, and what a change moves.
- [[Rock forms|Broken Friends/Rock forms]]: arches, hoodoos, columns and stranger shapes from distance fields.
- [[Faults in generated zones|Broken Friends/Faults in generated zones]]: the fault families of the generator, with their causes and cures.

## How it is made

- [[How the game is built|Broken Friends/How the game is built]]: Godot and Rust, the two crates, the builds and the rules for speed.
- [[Playtest recorder and autoplay|Broken Friends/Playtest recorder and autoplay]]: what the game records, and the bot that plays it.
- [[Faults in the running game|Broken Friends/Faults in the running game]]: engine, physics and build faults of the first six weeks, with their causes and fixes.

## Plans for later

- [[Cutout cutscenes|Broken Friends/Cutout cutscenes]]: paper cutout scenes from the Bent Fables files.
- [[World simulations|Broken Friends/World simulations]]: the planned sand, rock, water, lava and weather that change while the game runs.

## Background reading

- [[Depression filling|Background/Depression filling]]
- [[Flow accumulation|Background/Flow accumulation]]
- [[Surface nets|Background/Surface nets]]
- [[Seeded randomness|Background/Seeded randomness]]
- [[Floating-point determinism|Background/Floating-point determinism]]

## See also

- [[Ballad Falls]]: the procedural music engine that the game hosts.
- [[Bent Fables]]: the cutout animation app whose files the cutscenes will use.
- [[Hub]]: the repo that holds this wiki and the shared setup of the projects.
- [[How Mikey works with the projects]]: the workflow that the game shares with the other projects.
