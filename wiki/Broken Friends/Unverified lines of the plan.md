# Unverified lines of the plan

**Unverified lines of the plan** are the places where the plans, notes and code of Broken Friends say `[unverified]`, because the session that wrote them had no source or no measurement. This page goes through all of them as of December 26, 2026 (commit aeb43d1). It gives an answer where a source or the source code of the engine has one, and says who can settle the rest.

A session of the game can take an answer from here, change the line in the game's repo and drop the mark. The answers about the engine were read in the source code of Godot 4.7.1, Terrain3D 1.1.0 and Broken Friends. Nothing was run or measured for this page. "Computed" means arithmetic from numbers in the code, and "likely" marks a conclusion that nobody has tested.

## Answers in one table

| Line | Where | Answer |
|---|---|---|
| Cost of collision updates | `plan/vision.md` | Terrain3D calls a rebuild near the camera cheap enough for 60 a second, with no measured time |
| `terrain_lods()` | `game/systems/world.md`, `view_distance.rs` | the formula is right |
| Shadow filter reads 2 × 2 pixels | `atmosphere.rs` | right, with hard shadows |
| A shadow pixel is about 2 cm near the bear | `atmosphere.rs` | right for one direction only, about 1.6 × 3.2 cm (computed) |
| Shadow moves more on a slope | `terrain_light.gdshader` | right |
| Gray patch in the sky, `fog_sky_affect` | `plan/rows.md` | likely not the cause of a strong patch |
| The bear floats low under a fall | `plan/rows.md` | the push of the fall is large enough |
| Put-back of 0.26 m on seed 7 | `game/assumed.md` | the same fault was explained and fixed on seed 42 in commit 8148b10; nobody went back to the place on seed 7 |
| Replay on another computer | `game/systems/replay.md` | exactness cannot be expected |
| Two runs of one seed differ | `game/assumed.md` | four more causes were found and fixed |
| Mineral names, crystal shapes, chimneys, blades | `plan/mineral-worlds.md` | see [[Mineral worlds|Broken Friends/Mineral worlds]] |
| Hang Son Doong, Deep Rock Galactic | `plan/giant-places.md` | sources for the cave and for shapes and tunnels, not for the parts per biome or the noise |
| Move to Godot 4.8 | `plan/inbox.md` | news to act on, not a question: the note itself links the release pages |
| The noreply address | `plan/local-setup.md` | the form depends on the age of the account |

## The ground

### Opening a hole while the game runs

This matters for S-172, the floor that breaks under the bear. `plan/tech.md` says to call `set_control_hole` and then `update_maps`. For the game's present code that is not enough, for four reasons.

1. **The picture does not follow the hole bit.** `terrain_light.gdshader` leaves out a pixel where the alpha of the color map is under 0.5. That alpha comes from `caves/mouths.rs`. No part of the shader reads the hole bit, though `tech.md` says so. A new hole in play needs a change in the color map too, or the ground still looks whole. Terrain3D's `set_color` keeps the old alpha, so the call is `set_roughness` or `set_pixel`. The shader also reads the smaller copies (mipmaps) of that map, and `update_maps` makes them again only when its third argument is true.
2. **`update_maps` with no arguments sends everything.** A call for one kind of map, with only the changed region marked as edited, sends less. The mark has to be set by hand with `set_edited(true)`. Still, the smallest piece is a whole region. The game uses regions of 512 × 512 samples, four by four (`terrain.rs`), and not 1024 as `tech.md` says, so one region is about 1 MB for each map.
3. **The collision waits.** Near-camera collision is built again only when its center moves to another square of 16 m. The bear stands still on a breaking floor, so the hole can stay solid. `collision.update` with its second argument, `rebuild`, set to true builds it at once.
4. **The bear is put back.** `stay_above_ground` in `bear.rs` lifts a bear that is 0.25 m or more under the floor. It takes the floor from the heights and the caves that Rust holds, not from Terrain3D. A bear that falls through a hole that only Terrain3D knows is likely put back on top.

The steps and their sources are on [[Changing terrain while a game runs|Background/Changing terrain while a game runs]].

**A simpler way.** The hole can be there from the start, under a lid. The ash crust in `obstacles.rs` works like this now: `dig_pit` lowers the heights when the world is made, and a lid hides the pit. A shaft into a cave made in the same way needs no change to the terrain in play. The mouth code already makes such openings, the audit can check them, and the enum in `caves/mod.rs` has a kind `CrumblingFloor` that nothing makes yet. What is missing is a lid that covers a cave opening, and that has not been tried.

### The rings of Terrain3D

`terrain_lods()` takes each ring to reach twice as far as the one before. `terrain_3d_mesher.cpp` agrees: the innermost level is four by four tiles of `mesh_size`, and each further level doubles the reach. With the default of 48 and a spacing of 1 m, four rings reach 768 m. See [[Geometry clipmaps|Background/Geometry clipmaps]].

## Shadows and sky

### The normal bias of 9

The first marked note in `atmosphere.rs` holds. The second, about the size of a pixel, needs corrections. The size that Godot uses for the bias is the short side of a shadow pixel. For the near cascade, from 0 to 10 m, Godot counts with pixels of about 1.6 × 3.2 cm. For the far one, from 10 to 100 m, they are about 16 × 32 cm. Both are computed for a field of view of 75 degrees and a map of 2048 × 2048 that two cascades share. The real pixels are about a tenth larger, because the sun has a size. A pixel is twice as long in one direction, and the bias counts only the short one. That likely explains why the usual value of 2 left stripes.

Godot moves the point that it tests along the normal of the surface, by nine times the short side, and then takes the part along the light out again (`scene_forward_mobile.glsl`). A factor in front of it makes the move smaller only on faces that are turned away from the sun, so all lit ground gets the full one. On flat ground a bias of 9 therefore tests the light as if the ground stood about 14 cm higher near the bear, and about 1.4 m higher more than 10 m away, at any height of the sun. The price follows from this. Beyond 10 m, a thing on flat ground that is lower than about 1.4 m likely has no shadow. The shadow of a taller one still starts at its foot, but it ends too early, by about 1.8 m with the usual sun at 38 degrees. A seeded world can have a sun between 20 and 52 degrees, which gives 3.9 m to 1.1 m (all computed, not looked at). If that shows in a picture, a nearer end of the far cascade, a larger map or a smaller bias are the values to try. The plain `shadow_bias` of 0.1 does nothing now: Godot multiplies it by the shadow blur (`light_storage.cpp`), and the game sets that to 0. The 10 m of the near cascade are also written into `terrain_light.gdshader` (`smoothstep(6.0, 9.5, …)`), so change both. [[Shadow maps|Background/Shadow maps]] has the background.

The note in `terrain_light.gdshader` is right as well. In Godot's shader the shift is the normal without its part along the light, so it is zero on ground that faces the sun and grows as the light comes in flatter.

### The gray patch on seed 19

`fog_sky_affect` is 0.85, so the sky takes 85% of the fog, while a mountain at the end of the view takes about 99%, and one at 500 m about 95%. The mountain and the sky behind it therefore differ a little. Computed with the color palettes of the game, the difference is a few steps of 255, about ten at most. That is a faint edge. A strong, ragged gray patch needs another cause. A test costs one run: set the value to 1.0 on seed 19, which makes the two nearly equal. If the patch stays, look elsewhere. It is a test only, because 1.0 also hides the disc of the sun.

## The bear in water

### Floating 6 to 20 cm low at a fall

The guess of the plan fits the numbers. The float spring in `swim.rs` pulls with 30 m/s² for each meter, and the water under a fall pushes with up to 16 m/s², of which 0.23 to 0.75 points down. The two balance at most about 40 cm under the normal line (computed). A reading of 6 to 20 cm is inside that range. The push covers the width of the fall and its whole path, and 1.5 m past the lip and the foot (`fall_push_at` in `rust/worldgen/src/waterfalls.rs`). The swim check needs a river spot where that function gives `None`.

### Fur that is not dry after 75 s

Wet fur takes 60 s to dry in the open and 180 s in a cave. A part that is under water for 0.3 s is fully wet again (`wetness.rs`). So the check fails when the bear stands with its feet in the water, or when the place counts as a cave. The first is likely at the two lakes: the check starts its clock as soon as the bear walks, also in shallow water, and then lets go of the stick (`swim_check.rs`). In that case the report already says so, with "wade" as the way out. The check could let the bear walk on until it is out of the water.

## Runs that repeat

A replay on another computer cannot be promised to be exact. Jolt has a build option for the same result on different systems, and Godot's build file for Jolt (`modules/jolt_physics/SCsub`) does not set it. Two computers of the same kind with the same build may still agree. For a report from Mikey's laptop, compare places and events and not bits. [[Deterministic replays|Background/Deterministic replays]] has the rules.

The "other causes" of two different runs are found: work limited by real milliseconds, a bear that moved before the zone was ready, an option that the game never saw, and cave pieces that came in another order. They are on [[Faults in the running game|Broken Friends/Faults in the running game]].

## Places and tools

- **Hang Son Doong:** [[Caves in nature|Background/Caves in nature]] gives its size and its openings to the sky.
- **Deep Rock Galactic:** [[Procedural caves|Background/Procedural caves]] cites how its caves are made. For the big parts of each biome and the noise, no source was found.
- **The noreply address:** GitHub uses `USERNAME@users.noreply.github.com` only for accounts made before July 18, 2017 that had turned on private email by then. Later accounts have an ID number and a plus sign before the name. The settings page of the account shows which one is right.[1]

## What only a run or Mikey can settle

These lines are not questions for a source. A session should not look for one.

- **The Intel laptop:** the cost of the bear's 10,000 triangles, of the triangles of the falls, of the streaks and foam of rivers, of obstacles and of the 96 cards of the smoke wall, and the time to make a new zone and its caves. No measurement there is recorded since November 15, 2026. [[Integrated GPU speed|Broken Friends/Integrated GPU speed]] tells how.
- **Mikey's eye:** the values of the smog, the look of the smoke wall, the arm swing, the squash and the fur of the bear, and the colors of the palettes.
- **First guesses for the ends of a dial or a knob** (`highlands.rs`, `scatter.rs`, `water.rs`, `recipe.rs`): the world audit shows which values break a zone, and play shows which are fun.
- **A test on Windows** that the same seed gives the same world. `detmath.rs` was made for this. Some standard math calls can still differ: `powf`, `exp` and `ln` in `channel.rs`, `rivers.rs` and `recipe.rs`, and `hypot` in many files. The fingerprint test could run on the Windows computer of the build ([[Findings for the game's sessions|Broken Friends/Findings for the game's sessions]]), and [[Floating-point determinism|Background/Floating-point determinism]] says which kinds.
- **The slow first part of the benchmark** (`plan/play-notes.md`): the pages on [[shader compilation|Background/Shader compilation stutter]] and [[uneven frames|Background/Frame pacing and hitches on PC]] name candidates, but only a trace on that laptop can choose.

## Sources

- Broken Friends at commit aeb43d1, with the files named above.
- Godot 4.7.1: `servers/rendering/renderer_rd/shaders/forward_mobile/scene_forward_mobile.glsl`, `servers/rendering/renderer_rd/shaders/environment/sky.glsl`, `servers/rendering/renderer_rd/storage_rd/light_storage.cpp`, `servers/rendering/renderer_scene_cull.cpp`, `modules/jolt_physics/SCsub`.
- Terrain3D 1.1.0: `src/terrain_3d_mesher.cpp`, `src/terrain_3d_data.cpp`, `src/terrain_3d_collision.cpp` and its class reference.
- [1] ["Email addresses reference"](https://docs.github.com/en/account-and-profile/reference/email-addresses-reference). *GitHub Docs*. Read December 26, 2026.

## Related pages

- [[What to read for each job|Broken Friends/What to read for each job]]
- [[Findings for the game's sessions|Broken Friends/Findings for the game's sessions]]
- [[Open technical choices|Broken Friends/Open technical choices]]
- [[Faults in the running game|Broken Friends/Faults in the running game]]
- [[Mineral worlds|Broken Friends/Mineral worlds]]
