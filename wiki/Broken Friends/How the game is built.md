# How the game is built

**How the game is built** describes the technical frame of Broken Friends: a Godot 4 project for the screen, the physics and the menus, and a Rust library that holds the world generation and nearly all of the game logic. Mikey chose Godot and Rust and asked for as much as possible in Rust from the start (decision R2), after he decided to start again as a 3D game for PC (decision R1). As of December 2026, a few of the choices below are still marked as proposed and wait for his yes.

## Two crates and a Godot project

The Rust code is one Cargo workspace in `rust/` with two crates:

- **`bf-worldgen`** makes the world and does not use Godot at all: noise, the height functions of the biome, erosion, drainage, water bodies, the cave graph, obstacle places and scatter places. It has unit tests and a preview tool that writes PNG images of a zone without starting the game.
- **`bf-game`** is a GDExtension, a library that Godot loads. It holds the bear, the camera, the bridge to the terrain, the scatter, the obstacles, the water and caves of demo 2, and the debug tools.

Because the generator is its own crate, a change to the gameplay compiles only `bf-game` ([[Rust compile times|Background/Rust compile times]]). The Godot project in `game/` uses Godot 4.7.1 with the Mobile renderer and [[Jolt Physics|Background/Jolt Physics in Godot]]. The workspace pins the `godot` crate at version 0.5.5 with the Godot 4.7 API, and `rust/rust-toolchain.toml` pins the Rust version.

## The terrain

The world is a set of finite zones, not an endless map (decision R4). Rust makes each zone as a heightmap, a grid of ground heights, and the Terrain3D addon draws it as a [[clipmap|Background/Geometry clipmaps]], a set of rings around the camera with the most detail near it. godot-rust has typed bindings only for Godot's own classes, so Rust calls Terrain3D methods by name. It hands over the heights as a 32-bit float image, and in demo 2 it marks the cave mouths with the hole bit of Terrain3D's control map. Terrain3D is not stored in git; a script downloads a pinned version. If Terrain3D ever fails, the plan names a fallback: a small clipmap that Rust owns. [[Cave mouths|Broken Friends/Cave mouths]] has the details of the holes.

## Fast changes

Each tuning value, such as walk speed, jump height or fog density, is an exported field that shows in Godot's Inspector, so most changes need no compile. For code changes, the library is marked as reloadable, and a watcher rebuilds it when a file is saved, so the editor loads the new code without a restart. Mikey does not build the game himself: he plays the builds that GitHub makes, and Claude sessions change the tuning values from his notes (decision R10).

## Builds

Each push to `main` runs the game build workflow (`.github/workflows/game-build.yml`). It builds the Rust library on Linux and Windows, exports the Godot project with the official templates, runs a short autoplay tour, and puts the two zip files on the repo's "game-latest" release. The [[Playtest recorder and autoplay|Broken Friends/Playtest recorder and autoplay]] page explains the tour.

## Rules for speed

The game must run at 60 frames per second at 1080p on a laptop with integrated graphics (decision R5). It renders at full 1080p, but it does not need to look better than a PS1 game upscaled to that size, which is a budget for detail and not a style (decision R15). From that, `plan/tech.md` sets these rules:

- **Frame budget:** 16.6 ms in total, with at most 4 ms for the terrain, 4 ms for the scatter and 5 ms for all other work. Demo 2 adds targets for water, waterfalls and caves.
- **Renderer:** Mobile, which is lighter than Forward+ on integrated graphics, with Compatibility as the fallback. It has no depth prepass, so every transparent layer is shaded in full and these layers stay few.
- **No screen or depth textures** in the water shaders. Rust bakes the water depth into the vertices instead.
- **Draw calls:** a few hundred at most. Repeated props are drawn with MultiMesh, as on [[Ground scatter|Broken Friends/Ground scatter]].
- **Shadows:** one sun with 2 [[cascades|Background/Shadow maps]] to about 100 m and a 2048-pixel map. A 4096-pixel map cost about 5 ms more on Intel UHD Graphics. Since December 2026 the large shadows of the hills come from a map that is made with the zone.
- **Terrain shader:** a light shader of the game's own. The default Terrain3D shader cost about 25 ms more at 1080p on the same GPU.

[[Integrated GPU speed|Broken Friends/Integrated GPU speed]] tells how the game got from 80 ms to 12 ms a frame on that GPU.

## Still proposed

The decisions file lists the choices that Mikey has not yet signed: the Mobile renderer, Terrain3D as the terrain renderer, and the pinned versions of Godot and the `godot` crate. The build already uses all three.

## Sources

The game repo `nowmichaelclark/brokenfriends`: decisions R1, R2, R4, R5, R10 and R15 and the list "Proposed, Mikey must decide" in `plan/decisions.md`; `plan/tech.md`; `game/systems/world.md`; `game/project.godot`; `rust/Cargo.toml` and `rust/rust-toolchain.toml`; and `.github/workflows/game-build.yml`.

## See also

- [[What to read for each job|Broken Friends/What to read for each job]]
- [[How a zone is made|Broken Friends/How a zone is made]]
- [[Faults in the running game|Broken Friends/Faults in the running game]]
- [[Rust inside Godot|Background/Rust inside Godot]]
- [[Procedural meshes in Godot|Background/Procedural meshes in Godot]]
- [[Zone recipe|Broken Friends/Zone recipe]]
- [[Integrated GPU speed|Broken Friends/Integrated GPU speed]]
- [[Playtest recorder and autoplay|Broken Friends/Playtest recorder and autoplay]]
