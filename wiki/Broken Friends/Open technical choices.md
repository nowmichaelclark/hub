# Open technical choices

**Open technical choices** are three choices about how Broken Friends is built that the decisions file still lists as proposed: the renderer, the terrain renderer and the pinned versions of Godot and godot-rust (`plan/decisions.md`, "Proposed, Mikey must decide"). The build already uses all three, so signing them changes no code. This page sets out what the repo and outside sources say about each, as of December 13, 2026, and gives Claude's recommendation. The choices are Mikey's.

## Renderer

**Proposed:** the Mobile renderer, with Compatibility if Mobile fails.

Godot 4 has three renderers. Godot's documentation describes Mobile as a RenderingDevice renderer that needs Vulkan, Direct3D 12 or Metal, with a limit of 8 omni and 8 spot lights per mesh. It leaves out volumetric fog, screen-space reflections, SSAO, SDFGI, VoxelGI and TAA. The game's speed rules already rule out SDFGI, volumetric fog and screen-space reflections. Compatibility uses OpenGL, runs on the widest range of hardware, including hardware without Vulkan, and is described as cheap to start but costly as a scene grows. It also lacks compute shaders and, before Godot 4.8, decals.

The strongest evidence is the game's own. Under Mobile, row S-139 cut the GPU time on Mikey's Intel UHD laptop from about 75 to 80 ms to about 12 ms a frame, inside the 16.6 ms budget ([[Integrated GPU speed|Broken Friends/Integrated GPU speed]]). The cloud tests already use Compatibility for screenshots, and `plan/tech.md` notes that it looks different from Mobile.

**Recommendation:** sign Mobile. Keep Compatibility as the named fallback for a computer whose Vulkan driver fails, and treat a switch as its own row with a look review, because the picture would change.

## Terrain renderer

**Proposed:** the Terrain3D addon, with a [[clipmap|Background/Geometry clipmaps]] of the game's own if Terrain3D fails.

The game uses Terrain3D v1.1.0, installed by `tools/install-terrain3d.sh` with a checked SHA-256. Rust hands it the heights as an image and calls its methods by name, and the cave mouths depend on its hole bit and on the holes reaching Jolt's collision (`plan/tech.md`). Godot's Asset Library lists Terrain3D 1.1.0, dated October 30, 2026, and its description says that the build works on Godot 4.5 to 4.8 and later, on Windows, Linux, macOS and mobile.

The cost of Terrain3D is that it is a C++ dependency called by name, so a renamed method shows up at run time and not when the Rust code compiles. The light terrain shader of the game's own replaced Terrain3D's default shader, which cost about 25 ms more at 1080p on Intel UHD (S-139).

**Recommendation:** sign Terrain3D, pinned at v1.1.0. Keep the clipmap of the game's own only as the fallback that the plan already names, since caves, holes and collision now rest on Terrain3D.

## Version pins

**Proposed:** Godot 4.7.1 and the `godot` crate 0.5.x, both pinned.

The build pins Godot 4.7.1 in `game-build.yml`, `godot = "=0.5.5"` with the Godot 4.7 API in `rust/Cargo.toml`, and Rust 1.97.0 in `rust/rust-toolchain.toml`. Newer versions exist:

- **Godot:** 4.7.2 came out on August 18, 2026, and 4.8 on December 10, 2026, per Godot's download archive. The 4.8 release page points to a migration guide before an upgrade.
- **godot-rust:** 0.5.6 came out on November 22, 2026. On crates.io, both 0.5.5 and 0.5.6 offer API features up to `api-4-7` and need Rust 1.94 or newer.

godot-rust's compatibility rule is that a library built for one Godot API loads in that version or any newer one, but not an older one. So the current library, built for 4.7, would load in Godot 4.8 without a rebuild. The repo's inbox already lists 4.7.2 and godot-rust 0.5.6 as upgrades to measure, and notes that 0.5.6 lists faster Variant marshalling.

**Recommendation:** sign the rule "exact pins, raised only in a row that measures before and after", rather than the exact numbers. As the next step, move to Godot 4.7.2 and godot-rust 0.5.6 in one Speed row on the Intel laptop. Leave Godot 4.8 for a later row, after a 4.8.x patch release and once godot-rust offers an `api-4-8` feature. [[Building a Rust GDExtension in CI|Background/Building a Rust GDExtension in CI]] explains the pins and the API rule in general.

## Not technical: the visual style

`plan/decisions.md` also lists the visual style as open, with a session to come that proposes options inside the speed budget. It is Mikey's choice, and this page makes no pick. [[Visual styles for small teams|Background/Visual styles for small teams]] tells what makers of other games left out and what they had to put back. Three facts of the game limit the options:

- **Haze is already the base.** The smog, the painted ground colors and the shapes with few details are close to the looks that rest on flat color and fog. The makers of *Sable* found that fog and cast shadows give back the depth that flat color takes away.
- **Outlines over the whole picture need the depth of the picture.** The game avoids reading that texture ([[Water rendering|Broken Friends/Water rendering]]); what the read would cost on the laptop is not measured. The bear already has a soft rim of light. A stronger one, as in *Team Fortress 2*, needs no such read.
- **Large pixels go against decision R15,** which asks for the full 1080p.

A direction that no page of the plan names yet is the material of the hero: this teddy bear is mohair, felt, thread and stuffing, and players know how these feel. Games made of yarn and cloth built whole worlds on that.

## Sources

The game repo `nowmichaelclark/brokenfriends`: `plan/decisions.md`, `plan/tech.md`, `plan/inbox.md`, `tools/install-terrain3d.sh`, `rust/Cargo.toml`, `rust/rust-toolchain.toml` and `.github/workflows/game-build.yml`.

Outside sources, read on December 13, 2026:

- Godot Engine documentation, [Overview of renderers](https://docs.godotengine.org/en/4.4/tutorials/rendering/renderers.html), read in its 4.4 version.
- Godot Engine, [download archive](https://godotengine.org/download/archive/) and the [Godot 4.8 release page](https://godotengine.org/releases/4.8/).
- Godot Asset Library, [Terrain3D](https://godotengine.org/asset-library/asset/5572).
- The godot-rust book, [Compatibility and stability](https://godot-rust.github.io/book/toolchain/compatibility.html).
- crates.io, [godot](https://crates.io/crates/godot), version data for 0.5.5 and 0.5.6.

## See also

- [[Cave mouths|Broken Friends/Cave mouths]]
- [[Smog and the smoke edge|Broken Friends/Smog and the smoke edge]]
