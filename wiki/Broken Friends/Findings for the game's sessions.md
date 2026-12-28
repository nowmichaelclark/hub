# Findings for the game's sessions

**Findings for the game's sessions** are things in Broken Friends that the research sessions of this wiki noticed and that a session of the game can act on. The wiki's sessions do not change the game's repo, so they are kept here in one place. Each one was checked again on December 27, 2026 against the game at commit 4dfe215 (pull request 85), and all of them still stand there. What was already fixed is left out. The most useful ones come first.

"Read" means that the code or the documentation says it. "Computed" means arithmetic from numbers in the code, with no run of the game. A session that fixes one takes it off this page or adds the commit.

## To fix or test

### One seed may give two worlds

- **Where:** `powf`, `exp` and `ln` in `channel.rs`, `rivers.rs` and `recipe.rs`, and `hypot` in 33 files of `rust/worldgen/src/`, such as `highlands.rs`, `fall_site.rs`, `caves/` and the new `landform/`, `dunes.rs` and `karst.rs`. It was 17 files on December 25.
- **What was seen:** `detmath.rs` exists because the last bits of such functions can differ between Linux and Windows. These calls use the standard library all the same. The documentation of Rust says of `hypot`, `powf`, `exp` and `ln` that the precision varies by platform. Only `sqrt` is promised to be exact.[1] `channel.rs`, `rivers.rs` and `highlands.rs` shape the ground, and `recipe.rs` sets the wildness of a world.
- **How sure:** the calls are read. Nobody has seen two different worlds yet, because nobody has compared them.
- **What to do:** the fingerprint test in `fingerprint.rs` has stored numbers for seeds 1, 7 and 42, but only `ci.yml` runs it, on Linux. `game-build.yml` already builds on `windows-latest`. A run of that test there answers the question with no laptop, and it names the part of the zone that differs. The test covers plain zones only, so it does not see `recipe.rs`. `detmath.rs` already has its own `pow`, `exp` and `ln` for the first three. For `hypot`, the root of `x*x + z*z` is exact enough and the same everywhere.
- **Measured on December 27, 2026:** with another math library, all 15 worlds tried got other fingerprints, and one had a place 4.8 m apart. Nearly all of it came from `hypot`. A ready patch cures it and leaves the worlds where they are: [[One seed on two systems|Lab/One seed on two systems]].
- **More:** [[Floating-point determinism|Background/Floating-point determinism]] and [[How a zone is made|Broken Friends/How a zone is made]].

### The bear cannot leave many caves

- **Where:** `drop_in`, `pit` and `shaft` in `caves/kinds/dig.rs`, and the kinds that call them. For the plain zones, the great halls in `caves/build.rs`.
- **What was seen:** in 99 of 100 seeded worlds there are caves that the bear can fall into and not climb out of, 7 in the middle world. Nearly all have only holes in the ground as mouths, over a shaft of more than the 21 m that one full stamina climbs, or over the middle of a wide roof. The code means it otherwise ("Straight walls: the bear climbs out again"), but nothing compares the depth with the stamina.
- **How sure:** measured on the game's own cave mesh. The game's `climb.rs`, let loose in 56 of them, got out of none. Not tried in the running game.
- **What to do:** a patch that adds a crack, ledges and, in the great halls, stairs of stone is ready. Together with the patch for sealed rooms it leaves 14 of 349 such places in 48 new worlds, and none of 24 stuck halls in 24 new plain zones. It changes the caves of each seed. A check for the audit is ready too. See [[A way back from each place|Lab/A way back from each place]].

### The cave field costs more than it has to

- **Where:** `fill_air` and `split_saddles` in `cave_mesh.rs`, and `Duct::lip` in `caves/duct.rs`.
- **What was seen:** the field of the cave chunks can be made 2.5 to 6.5 times as fast with the same mesh bits. On the way, the bound of a duct turned out up to 14 percent too small at the round edge of a roof. No chunk was lost through it in 16 worlds of the older commit. At commit d218014 (pull request 91) one is: seeded world 9 misses a piece of a cave wall.
- **How sure:** measured in the cloud on 12 worlds, not on the laptop.
- **What to do:** a patch is ready. See [[Cave walls in a band|Lab/Cave walls in a band]].

### A zone can be made in about half the time

- **Where:** the gullies in `erosion_filter.rs`, `fill_basins` in `drainage.rs`, `make_water`, `add_rivers` and the riverbeds in `highlands.rs`.
- **What was seen:** with the patches a plain zone is made 2.3 to 2.7 times as fast on four threads, and a seeded one 1.5 to 1.8 times. All 40 zones of the test keep their bits.
- **How sure:** measured in the cloud, and the game's tests pass with it. At commit d218014 the ratio is 2.3 for plain zones and 1.5 for planets, because the game has got more steps. Not run on the laptop.
- **What to do:** four patches are ready, 2, 3 and 6 for the ground and 1 before them. [[Patches for the worlds|Broken Friends/Patches for the worlds]] says how to take them, with the check. See [[Gullies sixteen at a time|Lab/Gullies sixteen at a time]] and [[Water that finds its way faster|Lab/Water that finds its way faster]].

### Some worlds start on a small shelf

- **Where:** `start_point` in `obstacles.rs`, seen at commit d218014.
- **What was seen:** the start is the flattest place near the middle, and that is often a shelf or the top of a tower. In 14 of 40 seeded worlds the bear reaches less than a tenth of the ground on foot from there, so the first act of a player is a climb.
- **How sure:** measured on the land of the seeds 301 to 340, with the walls of 50 degrees and the water of the game. Not tried in the running game.
- **What to do:** a patch is ready, `lab/land/patches/21-start-on-foot.patch`. It moves 15 of the 40 starts by 22 to 270 m, and 2 worlds keep a small shelf. See [[Ways over the land|Lab/Ways over the land]].

### Rings, bands and kelp are only in the plan

- **Where:** `plan/living-worlds.md`, the parts on circles, bands, the crust and the smog kelp.
- **What was seen:** no branch of the repo had code for them on December 27, 2026, though the plan reads as if they were there.
- **How sure:** searched in all branches.
- **What to do:** a patch for the rings, the bands and the crust is ready, `lab/land/patches/22-plant-rings.patch`. The kelp is open. See [[Plants in rings and bands|Lab/Plants in rings and bands]].

### Salt, ripples and lava show their squares

- **Where:** `salt_map`, `ripple_map` and `lava_map` in `terrain_light.gdshader`.
- **What was seen:** each is one tile of 8 to 16 m side by side, so from a hill a grid shows. A slow bend of up to 2.2 m hides it with one read of the texture.
- **How sure:** measured on the salt tile outside the game. The shader change is not compiled in Godot yet.
- **What to do:** try `lab/patches/today/7-bent-tiles.patch`, 13 lines, see [[Patches for the worlds|Broken Friends/Patches for the worlds]]. See [[Tiles that never line up|Lab/Tiles that never line up]].

### Halls, dens and tunnels that no one can reach

- **Where:** `add_lobes` in `caves/build.rs`, the mounds in `caves/forms.rs`, `free_the_ways` in `caves/kinds/dig.rs`, and `audit/ways.rs`.
- **What was seen:** in 96 seeded worlds, two halls about 100 m wide under the floor of another hall (seed 52), a den closed by its own rubble (seed 15), nine tunnels closed by the sponge of a neighbor cave (seed 94), a deep tunnel closed by a lake island (seed 5) and a block of a neighbor cave in a tunnel (seed 12). The rule `cave_way_closed` sees the tunnels, but not the halls and the den.
- **How sure:** seen in cuts through the game's own cave field at 0.1 to 0.7 m, not in the running game.
- **What to do:** a patch with four cures and a new rule is ready, and the game's cave tests pass with it. See [[Rooms that no one can reach|Lab/Rooms that no one can reach]].

### A sponge room can shut its alcoves

- **Where:** `sponge` in `caves/forms.rs`, which takes its doors from the tunnels only.
- **What was seen:** an alcove in the wall of a room has no tunnel and gets no lane. With the chance of a sponge room set to 1, the sponge shut an alcove on seed 34 and one on seed 83, 9 and 12 m wide.
- **How sure:** seen by the rule `cave_room_shut` of the lab, not in the running game. By nature these rooms are rare.
- **What to do:** count the alcoves (`Inside` edges to a small chamber) as doors. Patch 14 does it for its own rooms. See [[Sponge rooms that join themselves|Lab/Sponge rooms that join themselves]].

### The camera alarm sees rock that nobody sees

- **Where:** `ground_clip` in `playtest/camera.rs`, called from `camera_probe.rs` with `floor_at`.
- **What was seen:** when the bear hangs on a cave wall, `below_ground` starts in about 9 of 1,000 looks although the camera is 7 cm or more in front of the mesh. The cave field and its mesh are not quite the same wall, and the probe asks the field. It then reports the way up to the next air as the depth, for example 1.4 m. These clips count for the limit of the build.
- **How sure:** measured with the camera's rules in the lab at 13,400 places on walls. Not seen in the running game, but row S-171 of the plan has the same case on plain seed 12.
- **What to do:** in a cave, count the clip only if the mesh is between the bear and the camera or touches the near plane. The probe asks both already. See [[The camera in tight caves|Lab/The camera in tight caves]].

### Dunes end in blocks

- **Where:** `lay_dunes` in `dunes.rs`.
- **What was seen:** some dunes end in a square step, and others have a crease every 8 m. In 14 worlds 3 to 7 percent of the sand was steeper than 40 degrees, which loose sand never is.
- **How sure:** measured and seen from above in the lab, not in the running game.
- **What to do:** a patch is ready. It takes away the blocks and most of the creases, lets the sand slide to its angle of rest, and leaves 55 to 86 percent of the sandy area, so look at the plains before taking it. See [[Dunes made by the wind|Lab/Dunes made by the wind]].

### An arm jumps when the gait changes

- **Where:** `update` and `paw_target` in `anim.rs`.
- **What was seen:** when the set of limbs changes, an arm can turn by up to 151° in one step of 1/60 s, most of all when a crawling bear gets a leg back. The spring of a paw is not updated while the arm stands on the ground, and a limb that takes over is planted at once.
- **How sure:** measured with the game's own files on a flat floor, not seen in the running game.
- **What to do:** a patch is ready and the game's tests pass with it. [[Patches for the bear|Broken Friends/Patches for the bear]] says how to take it. More on [[Losing a limb without a jump|Lab/Losing a limb without a jump]].

### The paw of a crawling bear goes into the floor

- **Where:** `update` in `anim.rs`, where the limbs aim at their targets: the limits `(0.8, 1.2)` of an arm in a crawl.
- **What was seen:** a planted paw goes 19 mm under a flat floor and slides 14 mm, at the normal speed. The arm may not get shorter than 0.8 of its length, and the shoulder passes too close over the paw for that. On slopes of 10 to 30 degrees it is up to 38 mm under and slides up to 53 mm, because a lying bear leans only 0.4 as much as the ground.
- **How sure:** measured with the game's own files, not seen in the running game.
- **What to do:** a patch takes both faults to 0 at the normal speed, on flat ground and on slopes, and the game's tests pass. Look if the arm may squash that much. [[Patches for the bear|Broken Friends/Patches for the bear]] says how to take it. More on [[A paw that stays on the ground|Lab/A paw that stays on the ground]].

### The bear floats on a slope

- **Where:** the place where the model is set from the body, in `bear.rs` and `bear_model.rs`.
- **What was seen:** the round bottom of the capsule touches a slope at its side, so the middle of the bear stands off the ground by `0.11 * (1 / cos(slope) - 1)`: 1.7 cm at 30 degrees, 4.5 cm at 45. The model is drawn at that height, and on slopes of 35 to 50 degrees 37 percent of the standing feet are more than 1 cm off the ground.
- **How sure:** computed, and measured with the game's own `anim.rs` on the ground of 24 zones. Not seen in the running game.
- **What to do:** draw the model lower by that distance on a floor. In the lab, 14 percent of the feet were then off the ground, and 2 percent in place of 6 on slopes of 20 to 35 degrees. See [[Stiff legs on real ground|Lab/Stiff legs on real ground]].

### Speed is lost in the air

- **Where:** `walk` in `bear.rs`, `air_control` and `approach`.
- **What was seen:** in the air, the speed over the ground is pulled toward the speed of the stick, at most 3.2 m/s, at about 8 m/s each second. A bear that leaves a slide, a wind or later a rope at 7 m/s has lost the extra speed after half a second. Only a throw by an obstacle and the first moment after a wall keep it, and only with no stick.
- **How sure:** read, and measured in the lab: a swing carries the bear 48 to 93 percent as far as free flight.
- **What to do:** above the speed of a run, let the stick brake and turn but not cut the speed. Every normal jump stays as it is. See [[A rope with a spike|Lab/A rope with a spike]].

### Crash reports have no names

- **Where:** `strip = true` under `[profile.release]` in `rust/Cargo.toml`, and `game-build.yml`, which uploads only the library.
- **What was seen:** the names of the functions are taken out of the build that Mikey plays, and no copy with names is kept. A crash on his laptop gives addresses only.
- **How sure:** read.
- **What to do:** keep the debug information of each build as a separate file next to it, or leave the names in. [[Native crashes|Background/Native crashes]] tells how to do both.

### Low things may have no shadow past 10 m

- **Where:** `shadow_normal_bias` of 9 in `atmosphere.rs`.
- **What was seen:** the value counts in pixels of the shadow map, and a pixel of the far half of the map, from 10 to 100 m, is ten times as large as one of the near half. On flat ground the test there works as if the ground were about 1.4 m higher, at any height of the sun. So a thing lower than that has no shadow. The shadow of a taller one starts at its foot but ends too early, by about 1.8 m with the usual sun at 38 degrees. Nearer than 10 m it is a tenth of that.
- **How sure:** computed from Godot's source code, for a field of view of 75 degrees. Nobody looked at a picture for it. An earlier text of this section said 0.55 m, which was wrong.
- **What to do:** look at a pebble or a low rock 12 m away on flat ground. If the shadow is missing, try a nearer end of the far half, or a smaller bias together with the look at the stripes that the 9 was meant to cure.
- **More:** [[Unverified lines of the plan|Broken Friends/Unverified lines of the plan]] has the arithmetic, and [[Shadow maps|Background/Shadow maps]] the method.

### The breaking floor needs more than `tech.md` says

- **Where:** row S-172, and `plan/tech.md`, "Holes for cave mouths".
- **What was seen:** `tech.md` opens a hole in play with `set_control_hole` and `update_maps`. With the present code the hole would not show, because `terrain_light.gdshader` cuts by the alpha of the color map and reads no hole bit. The collision would stay while the bear stands still, because Terrain3D builds it again only when the bear reaches another square of 16 m. And `stay_above_ground` in `bear.rs` would lift the bear back up, because it reads the heights that Rust holds.
- **How sure:** read in the shader, in `bear.rs` and in the source code of Terrain3D 1.1.0. Not tried.
- **What to do:** the ash crust shows an easier way. Make the shaft with the world and put a lid on it, so that nothing changes in the terrain during play.
- **More:** [[Unverified lines of the plan|Broken Friends/Unverified lines of the plan]] lists the steps for both ways, and [[Changing terrain while a game runs|Background/Changing terrain while a game runs]] has the general rules.

### The speed is unknown since November 15

- **Where:** row S-258, and `plan/play-notes.md`.
- **What was seen:** the last times on the Intel laptop are from build 2e2d5f8. Since then came new falls with up to 42,000 triangles, large caverns, water in caves, rock forms, and on December 27 many new kinds of land and caves. Even in November, the lake and river views took 16.8 to 19.8 ms, more than the 16.6 ms of 60 frames a second.
- **How sure:** read.
- **What to do:** S-258 is ready and needs only the laptop. Until then, no session can say whether a new feature fits.
- **More:** [[Integrated GPU speed|Broken Friends/Integrated GPU speed]] tells how to measure, and [[Measuring small speed changes|Background/Measuring small speed changes]] how to trust the result.

### Yellow sulfur rings in worlds with no sulfur

- **Where:** `crust_of` in `mineral_water.rs`.
- **What was seen:** the crust on the shore follows the look of the water and not the world. Every `CraterBlue` lake gets a yellow ring, also in olivine, violet and teal salt worlds. The comment above the olivine water says that its springs are "clear or pale blue", and nature leaves white carbonate beside such springs.
- **How sure:** read in the code. The white crust has sources.
- **What to do:** give `crust_of` the name of the world, with a white ring for olivine.
- **More:** [[Mineral worlds|Broken Friends/Mineral worlds]].

### Blue vitriol as a crystal

- **Where:** `mineral_crystal` in `caves/forms.rs`, the copper world.
- **What was seen:** the crystals are short, thick prisms in a green for dioptase and a blue for blue vitriol. Dioptase grows like that. Blue vitriol mostly forms crusts and hanging, icicle-like shapes.
- **How sure:** the code is read, and the mineral has a source. It is a detail of realism and not a fault.
- **What to do:** keep the green for the crystals, and use the blue as a crust or as dripstone.
- **More:** [[Crystal shapes|Background/Crystal shapes]] and [[Mineral worlds|Broken Friends/Mineral worlds]], which has more such notes for each world.

## Before you start a planned job

- **Pebbles that pop in at 50 m.** The idea in `plan/inbox.md` to use `visibility_range_fade_mode` does nothing in this game. Godot's class reference says that the fade works only in the Forward+ renderer, and the game uses the Mobile one. The bear already fades with a dither in its own shader (`bear.md`, "The fade"), and that way does work in the Mobile renderer. See [[Hysteresis|Background/Hysteresis]].
- **Friends of other sizes.** Today's walk carries legs, arms, hips and feet from 0.6 to 1.6 times the bear's with no change. Only the hop on one leg fails, for legs shorter than the bear's. Three numbers cure it. See [[One walk for many bodies|Lab/One walk for many bodies]].
- **The terrain knobs of S-221.** Nearly every seeded world has gullies of the same size, about 300 m apart with finer ones between, because `scale` in `erosion_filter.rs` is not a knob. Only the new badlands have their own, about 170 m (`landform/mod.rs`). In nature this distance differs a lot between rainy and dry ground. It may set two worlds apart more than another change of the relief. It would move every river and lake, so it belongs with the layout knobs that the row still has open. See [[How a zone is made|Broken Friends/How a zone is made]].

## Documents behind the code

A session that trusts these lines works from a wrong number. All of them are read.

| File | What it says | What the code does |
|---|---|---|
| `.claude/skills/build/worker.md`, step 2 | read the wiki folder `Broken Friends/` | the general pages are in `wiki/Background/`. [[What to read for each job|Broken Friends/What to read for each job]] is the way in |
| `game/systems/bear.md`, tumble | a hit at 7 m/s, or a fall of 1.3 m; rest for 0.4 s; 6 s at most | 8 m/s, or about 1.6 m (computed); 0.3 s; 4.5 s |
| `game/systems/bear.md`, seams | damage above 7 m/s, 0.09 for each m/s; a fall of 6 m tears the legs; a thread lasts 8 m | above 11 m/s, 0.05; such a fall only weakens them (computed); about 25 m (computed) |
| `game/assumed.md`, tumble numbers | a tumble at 7 m/s | 8 m/s |
| `game/systems/rocks.md` | twelve audit rules, all with gate 0 | `rock_lost_part` and `rock_far_step` let one fault pass and `rock_foot_light` two, up to a limit |
| `game/systems/world.md`, recipe core | each system has an empty `KNOBS` | `highlands.rs`, `water.rs`, `scatter.rs` and `looks.rs` have filled ones; only the caves, the obstacles and the smoke are empty |
| `game/systems/water.md`, falls | a lip of 22 m or more is a horseshoe | every lip but that of a slide can curve, by a seeded part of its width (`fall_site.rs`) |
| `plan/tech.md`, Terrain3D | 2 × 2 regions of 1024; the terrain shader draws no ground at a hole bit | 4 × 4 regions of 512; the shader cuts by the color map |

One open point in row S-262 may be done. It lists a put-back of the bear on seed 7 near (-256, 201), "not looked at again". Commit 8148b10 of December 19 cured a put-back of the same size on seed 42, where the collision lay under the smooth height of a twisted cell. A walk over that place would tell.

## Checked, and no problem

- **`get_height` of Terrain3D 1.1.0** returns the stored value of one grid point and no blend. No code of the game calls it. The game reads its own heights, so this matters only for new code. See [[Height queries on terrain|Background/Height queries on terrain]].

## Sources

- Broken Friends at commit 4dfe215: the files named above, `rust/game/src/tumble.rs` and `tear.rs`, `rust/worldgen/src/audit/mod.rs`, `.github/workflows/ci.yml` and `game-build.yml`.
- Godot 4.7.1: `servers/rendering/renderer_scene_cull.cpp`, `servers/rendering/renderer_rd/shaders/forward_mobile/scene_forward_mobile.glsl` and `doc/classes/GeometryInstance3D.xml`.
- Terrain3D 1.1.0: `src/terrain_3d_data.h`, `src/terrain_3d_data.cpp` and `src/terrain_3d_collision.cpp`.
- [1] ["Primitive type f32"](https://doc.rust-lang.org/std/primitive.f32.html). *The Rust Standard Library*. Read December 26, 2026.

## Related pages

- [[Unverified lines of the plan|Broken Friends/Unverified lines of the plan]]
- [[Faults in the running game|Broken Friends/Faults in the running game]]
- [[Faults in generated zones|Broken Friends/Faults in generated zones]]
- [[What to read for each job|Broken Friends/What to read for each job]]
