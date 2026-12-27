# Broken Friends

**Broken Friends** is a 3D game for PC in which the player is a small, old teddy bear that explores a procedurally generated world: hot, post-apocalyptic and full of smog. The bear walks, jumps and climbs, and it can tear and lose limbs and sew them back on. The game is made with Godot 4 and Rust, it is open source under the MIT license, and it must run at 60 frames per second at 1080p on a laptop with integrated graphics.

- Code, plans and builds: <https://github.com/nowmichaelclark/brokenfriends>
- For a session that is about to change the game: [[What to read for each job|Broken Friends/What to read for each job]] lists the pages for each part of the game and its code files.

## Status

As of December 25, 2026, demo 1 is built: one zone of 2 × 2 km of scorched highlands, made from a [[seed|Background/Seeded randomness]], with the bear's procedural animation, climbing, ragdoll tumbles, seeded obstacles and a wall of dark smoke at the zone's edge. The main parts of demo 2 are built too: lakes, rivers, waterfalls, swimming, large caves with water and light, rock forms, and worlds with different colors, minerals and amounts of everything. Both wait for Mikey to play them and say how they feel, and their speed on the Intel laptop has not been measured since November 15. The 3D game was started from zero in November 2026; the older 2D creature-care version is kept in the repo's `archive/2d/` folder and on its `2d-concept` branch.

## Open choices

- [[Findings for the game's sessions|Broken Friends/Findings for the game's sessions]]: what the wiki's sessions noticed in the game's repo and a session of the game can act on, the most useful first.
- [[New methods for the generator|Broken Friends/New methods for the generator]]: ideas from new research for the generator, each with a first test or a test to run.
- [[Approaches to movement|Broken Friends/Approaches to movement]]: four ways to build the bear's movement, with lab tests, a pick, and how each one takes a rope.
- [[New methods for movement|Broken Friends/New methods for movement]]: ideas from research on animation for the bear and later friends, with a verdict for each.
- [[Open technical choices|Broken Friends/Open technical choices]]: the renderer, Terrain3D and the version pins, with a recommendation for each.
- [[Unverified lines of the plan|Broken Friends/Unverified lines of the plan]]: the lines that the plans and the code mark as unverified, with an answer or with who can settle them.

## Where to read more

The repo holds the live state: the agenda in `plan/QUEUE.md`, Mikey's decisions in `plan/decisions.md`, the specs in `plan/demo-1.md` and `plan/demo-2.md`, how the game is built in `plan/tech.md`, and what each part does today in `game/systems/`. As decided in November 2026 (decision R26), research goes in this wiki, and the pages below explain how the systems work and why.

## Demo 2: water and caves

- [[Water bodies|Broken Friends/Water bodies]]: lakes, ponds and rivers from the drainage of the heightmap.
- [[Water rendering|Broken Friends/Water rendering]]: cheap water in Godot's Mobile renderer, and what it cost.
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
- [[Expert guide to procedural generation|Hub/Expert guide to procedural generation]]: how to pick a method, test it and judge it, before a change to the generator.
- [[How a zone is made|Broken Friends/How a zone is made]]: the order of the generator's steps, and what a change moves.
- [[Rock forms|Broken Friends/Rock forms]]: arches, hoodoos, columns and stranger shapes from distance fields.
- [[Mineral worlds|Broken Friends/Mineral worlds]]: each mineral world held against sources: what is right, what nature does another way, and what is a guess.
- [[Faults in generated zones|Broken Friends/Faults in generated zones]]: the fault families of the generator, with their causes and cures.

## How it is made

- [[How the game is built|Broken Friends/How the game is built]]: Godot and Rust, the two crates, the builds and the rules for speed.
- [[Playtest recorder and autoplay|Broken Friends/Playtest recorder and autoplay]]: what the game records, and the bot that plays it.
- [[Faults in the running game|Broken Friends/Faults in the running game]]: engine, physics and build faults of the first six weeks, with their causes and fixes.

## Plans for later

- [[Cutout cutscenes|Broken Friends/Cutout cutscenes]]: paper cutout scenes from the Bent Fables files.
- [[World simulations|Broken Friends/World simulations]]: the planned sand, rock, water, lava and weather that change while the game runs.

## Background reading

More than 100 background articles serve this game. [[What to read for each job|Broken Friends/What to read for each job]] sorts them by the part of the game that they help with, from the ground and the water to the bear, the speed and the tests. The [[Map]] groups every page of the wiki by subject.

## See also

- [[Ballad Falls]]: the procedural music engine that the game hosts.
- [[Bent Fables]]: the cutout animation app whose files the cutscenes will use.
- [[Hub]]: the repo that holds this wiki and the shared setup of the projects.
- [[How Mikey works with the projects]]: the workflow that the game shares with the other projects.
