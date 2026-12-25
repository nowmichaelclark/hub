# Unverified lines of the plan

**Unverified lines of the plan** are the places where the plans, notes and code of Broken Friends say `[unverified]`, because the session that wrote them had no source or no measurement. This page goes through all of them as of December 26, 2026 (commit aeb43d1). It gives an answer where a source or the source code of the engine has one, and says who can settle the rest.

A session of the game can take an answer from here, change the line in the game's repo and drop the mark. The answers about the engine were read in the source code of Godot 4.7.1, Terrain3D 1.1.0 and Broken Friends. Nothing was run or measured for this page. "Computed" means arithmetic from numbers in the code, and "likely" marks a conclusion that nobody has tested.

## Answers in one table

| Line | Where | Answer |
|---|---|---|
| Cost of collision updates | `plan/vision.md` | Terrain3D calls a rebuild near the camera cheap enough for 60 a second, with no number |
| `terrain_lods()` | `game/systems/world.md` | the formula is right |
| Shadow filter reads 2 × 2 pixels | `atmosphere.rs` | right, with hard shadows |
| A shadow pixel is about 2 cm near the bear | `atmosphere.rs` | right for one direction only, about 1.6 × 3.2 cm (computed) |
| Shadow moves more on a slope | `terrain_light.gdshader` | right |
| Gray patch in the sky, `fog_sky_affect` | `plan/rows.md` | likely not the cause of a strong patch |
| The bear floats low under a fall | `plan/rows.md` | the push of the fall is large enough |
| Put-back of 0.26 m on seed 7 | `game/assumed.md` | explained and fixed in commit 8148b10 |
| Replay on another computer | `game/systems/replay.md` | exactness cannot be expected |
| Two runs of one seed differ | `game/assumed.md` | four more causes were found and fixed |
| Mineral names, crystal shapes, chimneys, blades | `plan/mineral-worlds.md` | see [[Mineral worlds|Broken Friends/Mineral worlds]] |
| Hang Son Doong, Deep Rock Galactic | `plan/giant-places.md` | both have sources now |
| The noreply address | `plan/local-setup.md` | the form depends on the age of the account |

## The ground

### Opening a hole while the game runs

This matters for S-172, the floor that breaks under the bear. `plan/tech.md` says to call `set_control_hole` and then `update_maps`. For the game's present code that is not enough, for three reasons.

1. **The picture does not follow the hole bit.** `terrain_light.gdshader` leaves out a pixel where the alpha of the color map is under 0.5. That alpha comes from `caves/mouths.rs`. A new hole in play needs a change in the color map too, or the ground still looks whole.
2. **`update_maps` with no arguments sends everything.** A call for one kind of map, with only the changed region marked as edited, sends less. The mark has to be set by hand with `set_edited(true)`. Still, the smallest piece is a whole region. The game uses regions of 512 × 512 samples, four by four (`terrain.rs`), and not 1024 as `tech.md` says, so one region is about 1 MB for each map.
3. **The collision waits.** Near-camera collision is built again only when its center moves to another square of 16 m. The bear stands still on a breaking floor, so the hole can stay solid. `collision.update` with its second argument, `rebuild`, set to true builds it at once.

The steps and their sources are on [[Changing terrain while a game runs|Background/Changing terrain while a game runs]].

**A simpler way.** The hole can be there from the start, under a lid. The ash crust in `obstacles.rs` works like this now: `dig_pit` lowers the heights when the world is made, and a lid hides the pit. A shaft into a cave made in the same way needs no change to the terrain in play. The mouth code already makes such openings, and the audit can check them. What is missing is a lid that covers a cave opening, and that has not been tried.

### The rings of Terrain3D

`terrain_lods()` takes each ring to reach twice as far as the one before. `terrain_3d_mesher.cpp` agrees: the innermost level is four by four tiles of `mesh_size`, and each further level doubles the reach. With the default of 48 and a spacing of 1 m, four rings reach 768 m. See [[Geometry clipmaps|Background/Geometry clipmaps]].

## Shadows and sky

### The normal bias of 9

Both marked notes in `atmosphere.rs` hold, with one correction. The size that Godot uses for the bias is the short side of a shadow pixel. The near cascade, from 0 to 10 m, has pixels of about 1.6 × 3.2 cm. The far one, from 10 to 100 m, has about 16 × 32 cm. Both are computed for a field of view of 75 degrees and a map of 2048 × 2048 that two cascades share. A pixel is twice as long in one direction, and the bias counts only the short one. That explains why the usual value of 2 left stripes.

A bias of 9 therefore moves the test by up to about 14 cm near the bear and up to about 1.4 m far away. The full amount applies only where the sun grazes the surface. On ground that faces the sun it is close to zero. The price is that small things more than 10 m away can lose their shadow on a slope. If that shows, the reach of the near cascade is the setting to try. [[Shadow maps|Background/Shadow maps]] has the background.

The note in `terrain_light.gdshader` is right as well: in Godot's shader the shift is the normal times one minus the cosine of the angle to the sun, without the part that points along the light.

### The gray patch on seed 19

`fog_sky_affect` is 0.85, so the sky takes 85% of the fog, while a far mountain takes about 99%. The mountain and the sky behind it therefore differ a little. Computed with the colors of the game, the difference is about 4 to 11 steps of 255, and a little more near the sun. That is a faint edge. A strong, ragged gray patch needs another cause. A test costs one run: set the value to 1.0 on seed 19, which makes the two equal. If the patch stays, look elsewhere.

## The bear in water

### Floating 6 to 20 cm low at a fall

The guess of the plan fits the numbers. The float spring in `swim.rs` pulls with 30 m/s² for each meter, and the water under a fall pushes with up to 16 m/s², of which 0.2 to 0.8 points down. The two balance at most about 43 cm under the normal line (computed). A reading of 6 to 20 cm is inside that range. The push reaches from 1.5 m under to 2 m over the water level (`fall_push_at` in `waterfalls.rs`), so the swim check needs a river spot outside that box.

### Fur that is not dry after 75 s

Dry fur takes 60 s in the open and 180 s in a cave, and any contact of a part with water starts its time again (`wetness.rs`). So the check fails when the bear stands with its feet in the water, or when the place counts as a cave. That is likely what happened at the two lakes. The check could write the depth of the feet and the cave flag beside the result.

## Runs that repeat

A replay on another computer cannot be promised to be exact. Jolt has a build option for the same result on different systems, and Godot's build file for Jolt (`modules/jolt_physics/SCsub`) does not set it. Two computers of the same kind with the same build may still agree. For a report from Mikey's laptop, compare places and events and not bits. [[Deterministic replays|Background/Deterministic replays]] has the rules.

The "other causes" of two different runs are found: work limited by real milliseconds, a bear that moved before the zone was ready, an option that the game never saw, and cave pieces that came in another order. They are on [[Faults in the running game|Broken Friends/Faults in the running game]].

## Places and tools

- **Hang Son Doong:** [[Caves in nature|Background/Caves in nature]] gives its size and its openings to the sky.
- **Deep Rock Galactic:** [[Procedural caves|Background/Procedural caves]] cites how its caves are made. The plan rests on players only.
- **The noreply address:** GitHub uses `USERNAME@users.noreply.github.com` only for accounts made before July 18, 2017 that had turned on private email by then. Later accounts have an ID number and a plus sign before the name. The settings page of the account shows which one is right.[1]

## What only a run or Mikey can settle

These lines are not questions for a source. A session should not look for one.

- **The Intel laptop:** the cost of the streaks and foam of rivers, of obstacles, of the haze cards, of plants and of a new zone, and the time to build a cave. Nobody has measured there since November 15, 2026. [[Integrated GPU speed|Broken Friends/Integrated GPU speed]] tells how.
- **Mikey's eye:** the values of the smog, the look of the smoke wall, the arm swing and the squash of the bear, and the colors of the palettes.
- **First guesses for the ends of a dial or a knob** (`highlands.rs`, `scatter.rs`, `water.rs`, `recipe.rs`): the world audit shows which values break a zone, and play shows which are fun.
- **A test on Windows** that the same seed gives the same world. `detmath.rs` was made for this. Some standard math calls in `channel.rs`, `rivers.rs` and `recipe.rs` can still differ, and [[Floating-point determinism|Background/Floating-point determinism]] says which kinds.
- **The slow first part of the benchmark** (`plan/play-notes.md`): the pages on [[shader compilation|Background/Shader compilation stutter]] and [[uneven frames|Background/Frame pacing and hitches on PC]] name candidates, but only a trace on that laptop can choose.

## Sources

- Broken Friends at commit aeb43d1, with the files named above.
- Godot 4.7.1: `servers/rendering/renderer_rd/shaders/forward_mobile/scene_forward_mobile.glsl`, `servers/rendering/renderer_rd/shaders/environment/sky.glsl`, `modules/jolt_physics/SCsub`.
- Terrain3D 1.1.0: `src/terrain_3d_mesher.cpp`, `src/terrain_3d_data.cpp`, `src/terrain_3d_collision.cpp` and its class reference.
- [1] ["Email addresses reference"](https://docs.github.com/en/account-and-profile/reference/email-addresses-reference). *GitHub Docs*. Read December 26, 2026.

## Related pages

- [[What to read for each job|Broken Friends/What to read for each job]]
- [[Open technical choices|Broken Friends/Open technical choices]]
- [[Faults in the running game|Broken Friends/Faults in the running game]]
- [[Mineral worlds|Broken Friends/Mineral worlds]]
