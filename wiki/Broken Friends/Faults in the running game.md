# Faults in the running game

**Faults in the running game** of Broken Friends are the ones that the engine, the physics and the build of the game caused between November 15 and December 25, 2026. This page groups them by cause, with the fix that worked and the commit that has the details, so that a session can recognize one early. The faults of the generated world itself are on [[Faults in generated zones|Broken Friends/Faults in generated zones]]. The page was written from the commit messages and the code at commit aeb43d1. Open faults are in `plan/rows.md`.

## Heights that do not agree

The game asks for the height of the ground and of the water in many places. It got at least three different answers: the nearest sample (for the level of a river), the smooth blend of four samples, and the triangles that the physics engine uses. [[Height queries on terrain|Background/Height queries on terrain]] explains why they differ.

| What went wrong | Cause | Fix |
|---|---|---|
| The bear was put back on the ground while it stood on it | The collision was 0.27 m under the blended height on a twisted bank | The safety net reads the lowest triangle of the cell (8148b10) |
| The camera went into the ground on steep walls | It kept above the highest corner of a cell, meters above the real ground | It keeps above the triangles within 0.12 m (559d0e0) |
| Swimming started and stopped at each step along a river | The level came from the nearest river sample, with steps of about 0.3 m | The bear reads a blend of the samples, 36 changes became 1 (54488f2) |
| The camera went into cave walls | Rays used the cave field, but the mesh is not exactly the field | The camera also tests the cave meshes (PR 56) |

Before a new check of the ground, choose which surface the check is about: the drawn one, the collision or the data. A check that must never fail in one direction takes a bound, and not the blended height.

## Rules that forget the caves

The surface came first and the caves later, so old rules treat a place as two numbers, x and z. Rock teeth on the surface took a leg off a bear in a cave, because "at most 0.3 m above the ground" is also true 100 m below it (249f1b1). A list of cells that have water kept no height, so a stream in one cave cut a dry strip into a lake far under it (S-261, 98f191f). A new rule about the ground needs a lower limit as well as an upper one, and a list of used cells needs a height.

## Runs that were not the same

The test bot has to play the same tour on each run, or its numbers mean nothing. That took three commits in four days, December 20 to 23. Each one removed a cause or two, and the next cause then showed.

1. Parts of the world were made within a budget of real milliseconds, so a slow computer had another world at the same moment (548d14d).
2. The bear played for a while before the first zone was ready, which takes a different time in each run (26ddc05).
3. The code of the rocks and the scatter looked for `--fixed-fps` in `OS.get_cmdline_args`, and Godot takes its own options out of that list. Their repeatable mode was never on (26ddc05).
4. Cave pieces came from worker threads in another order each time, and a hash map freed bodies in another order. Jolt then gave another result (734b0cf).

The option `--bf-autoplay-trace` writes the bear and the node counts of each step to a file, so that `cmp` finds the first step that differs. Two different computers can still give a different run (734b0cf). [[Deterministic replays|Background/Deterministic replays]] has the general rules.

## Crashes when the game closes

The game ended with exit code 139 in some of the runs, after all its work was saved. The first two fixes waited for the running jobs of the caves (1e812e6) and of the rocks (7fab784). The crash came back, because the threads of Rayon still looked for work after the last job, and Godot had already taken the game's library out of memory. A core dump showed a thread at an address that belonged to no library. The third fix keeps the library loaded until the process ends, except in the editor, which must be able to load a new build (61958a3, `rust/game/src/keep_loaded.rs`). `tools/check.sh` tests for it on Linux. The Windows part had only been compiled, and not run, when the commit was made.

The lesson is about the order. Two fixes treated the parts that crashed, and only the dump showed the common cause. See [[Unloading native libraries|Background/Unloading native libraries]] and [[Native crashes|Background/Native crashes]]. The release profile in `rust/Cargo.toml` has `strip = true`, so a crash on Mikey's laptop gives addresses without names. No row plans a copy with names.

## Values that the renderer changes

| What was seen | Cause | Fix |
|---|---|---|
| Pale gray rim around cave mouths | Fog colors went to the cave shader as sRGB, but the shader works in linear light | Convert them first (1d129ec) |
| Dark ragged patches at far cave mouths, seen toward the sun | The copy of the fog in the cave shader left out the factor pi of the sun | One number in the shader (PR 80) |
| Mist of the falls was 2 m wide at most | The size was stored in a vertex color, which cannot hold more than 1 | The size went to the UV (PR 80) |
| Foam and streams drew over the smoke wall | See-through objects are sorted by the distance to their middle, and the middle of the wall is the middle of the zone | Fixed draw order with `render_priority` (4866472) |
| Two seeds crashed in the cloud pictures | The shader read an array before it checked the index | Clamp the index first (9d59f98). Only the software renderer of the cloud crashed |

[[Color and transparency|Background/Color and transparency]] and [[Depth testing and overdraw|Background/Depth testing and overdraw]] have the rules for colors, vertex colors and draw order with their sources.

One idea in the inbox would run into the same kind of trap. It suggests a fade for pebbles that appear at 50 m. Godot's class reference says that the fade modes of the visibility range work only in the Forward+ renderer. In the Mobile renderer, which the game uses, a fade mode acts like the off setting with hysteresis turned off as well. [[Hysteresis|Background/Hysteresis]] has the details.

## Things that leave the physics world

The ground is a thin surface for Jolt, and it exists only near the bear or the camera. Both facts lost limbs of the bear. The third fault below is about the camera.

- A limb that came off while it was pushed into a slope started under the surface and fell out of the world. In a test, all 96 arms whose middle was at or below the surface fell through. A new limb is now lifted until it is 1 cm above the ground (924805e).
- A limb that still slid when the bear went far away lost the ground under it. It is now put back on the floor and made static (5070162).
- A camera sphere that touched a wall at its start got the answer "free" from `cast_motion` and went through the wall. The start now has its own test (97ddf92). [[Third-person cameras|Background/Third-person cameras]] explains the rule.

## Jumps to another place

Teleports of the bot and the dev menu, and falls into deep water, put the bear in places that the rules did not expect. Rules that were made for small distances then failed. The spring that lifts a swimming bear pulled it from the bed of a 190 m lake at 95 m/s, and it has a speed limit now (1a66b3c). A tumble into a lake ended on the bed, 17 m down, and the bear got up there (04defa9). The key for the next obstacle put the bear into the smoke, where it died at once (a18a457). Every new way to move the bear needs the same questions: is it under water, in the smoke, in rock, still swimming, and is there ground under it yet? [[Springs and smoothing|Background/Springs and smoothing]] covers the first case.

## Work on the main thread

Two kinds of freeze had known causes. Water meshes were built on the main thread at each change of zone and took 95 to 110 ms of a freeze of 150 to 250 ms. They now come from a worker thread (b109f8f). The first walk into the big cavern of seed 2 froze the game for 816 ms while shaders were compiled. A warm-up draws tiny shapes with the same materials when the zone shows, and it cut the compiles from 25 to 8 in a cloud test (9345844). The freeze itself has not been measured again. Row S-258 plans that on Mikey's laptop. The import of the terrain into Terrain3D still takes 150 to 290 ms on the main thread (`plan/inbox.md`). See [[Loading worlds in the background|Background/Loading worlds in the background]] and [[Shader compilation stutter|Background/Shader compilation stutter]].

## Files, branches and scripts

- An ignore rule hid files two times. The line `build/` also matched `.claude/skills/build/`, so the skill was missing in every clone (e050301). The line `preview/` hid a source file, and only the clean copy on the server showed it (77dece0).
- A merge with no conflict did not compile, because one branch had changed the arguments of `CaveWorld::new`, which a test on the other branch used (baa0213).
- A loop that waits with `pgrep -f` finds its own command line and never ends. It cost a session in Ballad Falls almost two hours (63d8f65).

[[Parallel work in Git|Background/Parallel work in Git]] has the commands that find the first two early.

## Habits that worked

1. Find the cause before the fix. Where the first fix treated a symptom, a second one followed within days.
2. Reproduce the fault in a test that fails, and then fix it. Several commits name a test that fails without the fix.
3. Ask where else the same rule is used. The same crash was fixed in the caves, and seven hours later in the rocks.
4. Write down what was not measured. About three of four commits whose title starts with "Fix" have a "Weak spots" part, and later rows came from it, such as S-253 and S-260.

## Related pages

- [[Findings for the game's sessions|Broken Friends/Findings for the game's sessions]]
- [[Playtest recorder and autoplay|Broken Friends/Playtest recorder and autoplay]]
- [[How the game is built|Broken Friends/How the game is built]]
- [[Desktop freezes|Broken Friends/Desktop freezes]]
- [[Cave mouths|Broken Friends/Cave mouths]]
- [[Measuring small speed changes|Background/Measuring small speed changes]]

## Sources

The game repo `nowmichaelclark/brokenfriends`: the commits and pull requests named above, `rust/game/src/keep_loaded.rs`, `rust/Cargo.toml`, `plan/inbox.md` and `plan/rows.md` at commit aeb43d1. The rule for the fade modes is in Godot's class reference, [`GeometryInstance3D.xml`](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/GeometryInstance3D.xml) (4.7.1-stable).
