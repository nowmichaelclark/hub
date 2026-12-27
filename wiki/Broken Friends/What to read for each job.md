# What to read for each job

**What to read for each job** is the way into this wiki for a session that is about to change Broken Friends. It lists the parts of the game, the code files of each part, and the pages that answer the questions that come up there. The pages of the game are in the folder `wiki/Broken Friends/`. The general methods, with their outside sources, are in `wiki/Background/`, and a search of the game's folder alone does not find them.

## How to use it

1. Find the section of the part that you will change. The files are named so that a search for one, such as `follow_camera.rs`, lands here.
2. Read the pages in bold first. They say how the game does it now, and which faults came before.
3. Then open only the background pages whose question is yours. Each one starts with a paragraph that says what it covers.
4. The live state is in the game's repo: the rows in `plan/rows.md` and what each part does today in `game/systems/`. Where a page here and the code disagree, the code is right.

## Any change

- **[[How the game is built|Broken Friends/How the game is built]]:** the two crates, the builds and the rules for speed.
- **[[Faults in the running game|Broken Friends/Faults in the running game]]** and **[[Faults in generated zones|Broken Friends/Faults in generated zones]]:** the kinds of fault that came back, with their causes.
- **[[Findings for the game's sessions|Broken Friends/Findings for the game's sessions]]:** things to fix or test, ideas that do nothing, and documents that are behind the code.
- **[[New methods for the generator|Broken Friends/New methods for the generator]]:** ideas from new research for the ground, the caves and the props, each with a first test or a test to run.
- **[[Expert guide to procedural generation|Hub/Expert guide to procedural generation]]:** read this first when the change touches a generator: questions, choice of method, common faults, and how to judge the result.
- **[[Unverified lines of the plan|Broken Friends/Unverified lines of the plan]]:** answers to the lines that the plans and the code mark `[unverified]`.
- [[Parallel work in Git|Background/Parallel work in Git]]: how to find a merge that is clean but broken, and an ignore rule that hides a file.

## Ground, ledges and ground colors

Files: `highlands.rs`, `erosion_filter.rs`, `drainage.rs`, `crags.rs`, `looks.rs`, `ground_shade.rs`, `terrain.rs`, `terrain_light.gdshader`.

- **[[How a zone is made|Broken Friends/How a zone is made]]:** the order of the steps, and what moves when you change one.
- [[Erosion-like noise|Background/Erosion-like noise]]: how the filter in `erosion_filter.rs` makes its gullies, and what other methods do.
- [[Terrain erosion|Background/Terrain erosion]]: talus slopes, scree and the angles at which loose ground stays.
- [[Noise for terrain and placement|Background/Noise for terrain and placement]]: ridged noise, warping and layers.
- [[Landscape types and their sizes|Background/Landscape types and their sizes]]: heights, slopes and spacing of badlands, karst cones, canyons and volcanic fields, for the knobs in `highlands.rs`.
- [[Rock landforms in nature|Background/Rock landforms in nature]] and [[Soil and rock color|Background/Soil and rock color]]: what real layers, ledges and ground colors look like, and why.
- [[Terrain texturing by slope and height|Background/Terrain texturing by slope and height]] and [[Mipmaps and texture seams|Background/Mipmaps and texture seams]]: ground materials, repeats, and dotted lines in a texture.
- [[Geometry clipmaps|Background/Geometry clipmaps]]: how Terrain3D draws the ground, and faults between its rings.
- [[Height queries on terrain|Background/Height queries on terrain]]: why two questions about the same place give two heights.
- [[Changing terrain while a game runs|Background/Changing terrain while a game runs]]: which copies of the ground a crater or a hole has to update, and what each update sends.
- [[Dry lakes and salt flats|Background/Dry lakes and salt flats]] and [[Sand dunes and ripples|Background/Sand dunes and ripples]]: sizes of cracks, salt polygons, ripples and dunes, and what makes each pattern.
- [[Landscape evolution solvers|Background/Landscape evolution solvers]]: an erosion pass whose core is one line for each cell and that can use the receivers and the order from `drainage.rs`.
- [[Noise from waves and impulses|Background/Noise from waves and impulses]]: stripes, ripples and grain that follow the slope, from a formula.
- [[Paths and trails on terrain|Background/Paths and trails on terrain]]: trails that show the way, and a test of which places can be reached on foot.

## Lakes, rivers and falls

Files: `water.rs`, `rivers.rs`, `channel.rs`, `water_mesh.rs`, `fall_shape.rs`, `fall_site.rs`, `waterfalls.rs`, `waterfall_mesh.rs`, `joins.rs`, `mineral_water.rs`, `water.gdshader`, `waterfall.gdshader`.

- **[[Rivers and falls as one shape|Broken Friends/Rivers and falls as one shape]]:** the present code: the channel, the course of a fall, the sheet and the checks.
- **[[Water rendering|Broken Friends/Water rendering]]:** the shader, its costs on the Intel GPU and the cuts.
- [[Water bodies|Broken Friends/Water bodies]] and [[Waterfalls|Broken Friends/Waterfalls]]: the plan of demo 2, with the reasons behind it.
- [[Depression filling|Background/Depression filling]] and [[Flow accumulation|Background/Flow accumulation]]: how the basins and the rivers are found.
- [[Procedural rivers and lakes|Background/Procedural rivers and lakes]]: the size of a channel from its flow, the shape of beds and banks, and the place where two waters meet.
- [[Procedural waterfalls|Background/Procedural waterfalls]]: kinds of fall, the path and the break-up of the water, and the depth of a pool.
- [[River channel patterns|Background/River channel patterns]] and [[Waterfalls in nature|Background/Waterfalls in nature]]: new kinds of river and fall to copy from nature.
- [[Marching squares and marching cubes|Background/Marching squares and marching cubes]]: a smooth shore from a grid, and thin triangles along it.
- [[Real-time water rendering|Background/Real-time water rendering]] and [[Color and transparency|Background/Color and transparency]]: color with depth, foam, reflections, and colors that turn out too pale.
- [[Colored lakes and rivers|Background/Colored lakes and rivers]] and [[Geysers and hot springs|Background/Geysers and hot springs]]: which minerals and living things give water a color, and how pools, terraces and eruptions work.
- [[Tar seeps and asphalt lakes|Background/Tar seeps and asphalt lakes]]: a pitch lake that one can walk on, and how little tar holds an animal.
- [[River network laws|Background/River network laws]]: a test of the river system in numbers: length, area, slope and branching of real rivers.
- [[Divergence-free noise|Background/Divergence-free noise]]: a flow field between two banks from one noise function.

## Caves

Files: `caves/`, `cave_mesh.rs`, `cave_light.rs`, `cave_water.rs`, `cave_shore.rs`, `caves.rs`, `mouth_caps.rs`, `cave.gdshader`.

- **[[Cave shapes in code|Broken Friends/Cave shapes in code]]:** how the field is joined and meshed now, and where the field and the mesh differ.
- **[[Cave mouths|Broken Friends/Cave mouths]]** and **[[Cave light|Broken Friends/Cave light]]:** the joint with the ground, the darkness and the sources of light.
- [[Caves|Broken Friends/Caves]]: the plan, the sizes and the first build.
- **[[A way back from each place|Lab/A way back from each place]]:** which caves hold the bear, how high a shaft can be, and a cure.
- [[Procedural caves|Background/Procedural caves]] and [[Caves in nature|Background/Caves in nature]]: other ways to lay out rooms and passages, and real kinds of cave, dripstone and cave water.
- [[Surface nets|Background/Surface nets]], [[Smooth blending of distance fields|Background/Smooth blending of distance fields]] and [[Gyroids|Background/Gyroids]]: the mesh, the joins and the sponge rooms.
- [[Cracks and seams in generated meshes|Background/Cracks and seams in generated meshes]]: gaps between chunks, near and far walls, and sheets that touch.
- [[Light shafts and volumetric light|Background/Light shafts and volumetric light]] and [[Horizon maps and sky visibility|Background/Horizon maps and sky visibility]]: beams under a hole, and light that is stored in the mesh.
- [[Loading worlds in the background|Background/Loading worlds in the background]]: chunks from worker threads with no long frame.
- [[Natural light in dark places|Background/Natural light in dark places]]: what glows in real caves and at night, and in which colors.
- [[Lipschitz bounds for distance fields|Background/Lipschitz bounds for distance fields]]: the slope of a field with bumps, faster rays and blocks, and how thin a tunnel the mesh can hold.
- [[Percolation in random fields|Background/Percolation in random fields]]: sponge rooms from noise that surely connect, and the exact level that joins two mouths.

## Rock forms, stones and plants

Files: `rocks/`, `scatter.rs`, `props.rs`, `rocks.rs`, `rock.gdshader`, `caves/forms.rs`.

- **[[Rock forms|Broken Friends/Rock forms]]** and **[[Ground scatter|Broken Friends/Ground scatter]]:** the methods, the limits and the costs.
- [[Procedural rock formations|Background/Procedural rock formations]] and [[Rock landforms in nature|Background/Rock landforms in nature]]: arches, hoodoos, cliffs and rock piles, and how real ones form.
- [[Voronoi diagrams|Background/Voronoi diagrams]]: joints, columns and even spacing.
- [[Procedural plants|Background/Procedural plants]]: skeletons for the dead shrubs, and branch thickness.
- [[Hysteresis|Background/Hysteresis]]: props that flicker at the end of their range, and why a fade setting does nothing in the Mobile renderer.
- **[[Mineral worlds|Broken Friends/Mineral worlds]]:** which minerals, crystals, chimneys and blades fit each mineral world.
- [[Crystal shapes|Background/Crystal shapes]]: the usual form, color and largest size of the minerals in the mineral-worlds plan.
- [[Mineral chimneys|Background/Mineral chimneys]] and [[Penitentes|Background/Penitentes]]: the real towers and blades behind `chimneys` and `blades`, with heights and spacing.
- [[Meshes from distance samples|Background/Meshes from distance samples]]: sharper edges and thinner walls from the same samples, for rock that is made in advance.
- [[Blue noise and hyperuniformity|Background/Blue noise and hyperuniformity]]: a small tile that keeps props evenly spread at every density, in place of a coin toss for each cell.
- [[Self-organized ground patterns|Background/Self-organized ground patterns]]: how plants and stones arrange themselves by water, frost and slope.
- [[Plant communities by program|Background/Plant communities by program]]: groups of plants with gaps, thickets and seedlings, grown ahead of time as tiles.
- [[Cracks, fragments and soft cells|Background/Cracks, fragments and soft cells]]: broken stones with the right number of faces, and cracks that show their age.

## Smog, sky, sun and the smoke wall

Files: `atmosphere.rs`, `view_distance.rs`, `smoke.rs`, `smoke_edge.rs`, `smoke_dose.rs`, `sun_map.rs`.

- **[[Smog and the smoke edge|Broken Friends/Smog and the smoke edge]]:** the fog, the wall and its rule.
- [[Fog and aerial perspective|Background/Fog and aerial perspective]]: why haze has its color, and height fog.
- [[Shadow maps|Background/Shadow maps]] and [[Horizon maps and sky visibility|Background/Horizon maps and sky visibility]]: teeth in a shadow, the reach of the cascades, and shadows of far hills.
- [[Depth testing and overdraw|Background/Depth testing and overdraw]]: the draw order of see-through layers and their cost.
- [[Boundaries of game worlds|Background/Boundaries of game worlds]] and [[Failure and respawning in games|Background/Failure and respawning in games]]: edges that feel fair, and what a death costs the player.
- [[Divergence-free noise|Background/Divergence-free noise]]: dust and mist that swirl without a fluid simulation.

## Obstacles

Files: `obstacles.rs` (in both crates), `obstacle_sim.rs`.

- **[[Obstacles|Broken Friends/Obstacles]]:** the eleven types, their places and their timing.
- [[Changing terrain while a game runs|Background/Changing terrain while a game runs]]: a floor that breaks under the bear, with a hole made in play or under a lid.
- [[Telegraphing hazards|Background/Telegraphing hazards]]: how long a warning has to be, and cues for the eye and the ear.
- [[Obstacle courses in games|Background/Obstacle courses in games]] and [[Difficulty and flow in games|Background/Difficulty and flow in games]]: rhythm, rest, order, and how hard is right.
- [[Fairness in physics games|Background/Fairness in physics games]] and [[Teaching without words|Background/Teaching without words]]: funny failure that still feels fair, and a first, easy example of each idea.
- [[Launching a character|Background/Launching a character]]: how to compute the push of a launch vent or a catapult so that the bear lands on the ledge.
- [[Small characters in large worlds|Background/Small characters in large worlds]]: how to make everyday things read as huge beside a bear of 0.40 m.
- [[Particles on a budget|Background/Particles on a budget]]: dust and steam that cost little.
- [[Quicksand|Background/Quicksand]] and [[Geysers and hot springs|Background/Geysers and hot springs]]: how real sinking sand and real eruptions behave, with depths, forces and timing.

## The bear on land: walk, jump, climb, camera

Files: `bear.rs`, `motion.rs`, `anim.rs`, `spring.rs`, `limbs.rs`, `climb.rs`, `stamina.rs`, `follow_camera.rs`, `bear_model.rs`, `bear_shape.rs`.

- **[[The bear|Broken Friends/The bear]]** and **[[Climbing|Broken Friends/Climbing]]:** the model, the animation, the holds on a wall and the climb rules.
- **[[Approaches to movement|Broken Friends/Approaches to movement]]:** four ways to build the movement, tested in the lab, with a pick.
- **[[New methods for movement|Broken Friends/New methods for movement]]:** a change of limbs without a jump, and other ideas from research with a verdict.
- [[Third-person character movement|Background/Third-person character movement]] and [[Momentum in player movement|Background/Momentum in player movement]]: how known games move a character, and the numbers behind slopes, slides and speed in the air.
- [[Swinging and grappling in games|Background/Swinging and grappling in games]] and [[Rope simulation|Background/Rope simulation]]: a rope that the bear hangs from, how it is aimed, and how it bends around corners. The tests are in [[A rope with a spike|Lab/A rope with a spike]].
- [[Skeletal animation|Background/Skeletal animation]] and [[Responsiveness of game controls|Background/Responsiveness of game controls]]: what clips and state machines would bring, and what a slow answer costs the player.
- [[Procedural animation|Background/Procedural animation]] and [[Springs and smoothing|Background/Springs and smoothing]]: feet on uneven ground, and springs that stay stable.
- [[Body size and gait|Background/Body size and gait]]: at which speed short legs run, and how many steps a small body takes, for the tuning of the walk.
- [[Gaits for a body with missing limbs|Background/Gaits for a body with missing limbs]]: how animals and robots move with fewer legs.
- [[Motion matching|Background/Motion matching]], [[Gaits from oscillators|Background/Gaits from oscillators]] and [[Timing of natural movement|Background/Timing of natural movement]]: a cut to another gait without a pop, legs that find their own rhythm, and small movements at rest.
- [[Character controllers|Background/Character controllers]] and [[Platformer controllers|Background/Platformer controllers]]: slopes, steps, catching on edges, and forgiving jumps.
- [[Climbing in games|Background/Climbing in games]] and [[Traversal in games|Background/Traversal in games]]: stamina, places to rest, and routes that the player can read.
- [[Wayfinding in games|Background/Wayfinding in games]]: landmarks, light and wind that show the way, also out of a cave or the smoke.
- [[Third-person cameras|Background/Third-person cameras]] and [[Motion sickness in games|Background/Motion sickness in games]]: walls behind the bear, casts that start inside a shape, and turns that make people sick.
- [[Gamepad-first controls|Background/Gamepad-first controls]] and [[Game feel and juice|Background/Game feel and juice]]: dead zones, and small effects that make a move feel good.
- [[Cuteness in character design|Background/Cuteness in character design]], [[Teddy bear|Background/Teddy bear]] and [[Plush squish and secondary motion|Background/Plush squish and secondary motion]]: a bear that looks and moves like a stuffed one.

## Tumbles, lost limbs and sewing

Files: `tumble.rs`, `ragdoll.rs`, `tear.rs`, `verlet.rs`, `lost_limb.rs`.

- **[[Coming apart|Broken Friends/Coming apart]]:** seams, tumbles, threads and the facts about Jolt that the ragdoll relies on.
- [[Jolt Physics in Godot|Background/Jolt Physics in Godot]]: settings that do nothing, ground that is only a thin surface, and limits that drop contacts.
- [[Ragdoll joints and solver stability|Background/Ragdoll joints and solver stability]] and [[Tunneling and CCD|Background/Tunneling and CCD]]: joints that shake, and small parts that go through things.
- [[Getting up after a fall|Background/Getting up after a fall]]: the way from the ragdoll back to the animation.
- [[Verlet and position-based dynamics|Background/Verlet and position-based dynamics]] and [[Cloth, thread and seams|Background/Cloth, thread and seams]]: the thread, and seams that tear.
- [[Health and injury in games|Background/Health and injury in games]]: heroes who lose limbs, and how a game shows harm.
- [[Repair as play|Background/Repair as play]]: how other games turn sewing and repair into something for the hands, and which steps they leave out.

## The bear in water

Files: `swim.rs`, `wetness.rs`, `swim_check.rs`, and the ragdoll files above.

- **[[Swimming|Broken Friends/Swimming]]:** the states, the float line, the paddle, the bank and the wet fur.
- [[Buoyancy and drag in game physics|Background/Buoyancy and drag in game physics]]: lift and drag for each part of a floating ragdoll or a lost limb.
- [[Swimming in land mammals|Background/Swimming in land mammals]]: the dog paddle, paddling with two limbs, and how the body lies in the water.
- [[Wet fur, dirt and tears|Background/Wet fur, dirt and tears]]: why wet fur is darker, and ways to store a value for each part.

## Recipes, seeds and the world audit

Files: `recipe.rs`, `fingerprint.rs`, `detmath.rs`, `noise.rs`, `audit/`.

- **[[Zone recipe|Broken Friends/Zone recipe]]:** dials, heroes, knobs, wildness and what each system reads.
- [[Procedural generation|Background/Procedural generation]]: all families of methods on one page, with links.
- [[A shelf of the best seeds|Lab/A shelf of the best seeds]]: a cheap score of how different two worlds look, and how far to trust it.
- [[Seeded variety that stays good|Background/Seeded variety that stays good]]: weights, templates, and a measure of how different the worlds are.
- [[Measuring variety|Background/Measuring variety]]: which measures of difference agree with people, and why more random parts make worlds more alike.
- [[Constraint-based generation|Background/Constraint-based generation]]: worlds that obey stated rules, such as no place where the player gets stuck, and what that costs.
- [[Curiosity and exploration in games|Background/Curiosity and exploration in games]]: what makes a player walk to the next hill, and why many worlds can feel the same.
- [[Dreamlike game worlds|Background/Dreamlike game worlds]]: ideas for the `strange` dial.
- [[Visual styles for small teams|Background/Visual styles for small teams]]: looks that leave things out, and what each one had to put back, for the open choice of a visual style.
- [[Color palettes for game worlds|Background/Color palettes for game worlds]]: choosing and mixing the colors of a new kind of world in `looks.rs`.
- **[[Mineral worlds|Broken Friends/Mineral worlds]]:** each mineral world in `looks.rs` and `mineral_water.rs`, checked against sources.
- [[Rocks with unusual colors|Background/Rocks with unusual colors]] and [[Surfaces of other worlds|Background/Surfaces of other worlds]]: the real chemistry behind a world of copper, salt, sulfur or carbon.
- [[Layered world generation|Background/Layered world generation]]: the order of steps in other games.
- [[Seeded randomness|Background/Seeded randomness]] and [[Non-cryptographic hashing|Background/Non-cryptographic hashing]]: draws by name, so that a new draw moves no old one.
- [[Floating-point determinism|Background/Floating-point determinism]]: which functions can differ between Linux and Windows.
- [[Checking generated worlds|Background/Checking generated worlds]] and [[Property-based testing|Background/Property-based testing]]: rules over many seeds, limits, and a failure made small.
- [[Persistent homology|Background/Persistent homology]]: a measure for the audit: real peaks, lakes with their depth, and loops in a cave.
- [[Paths and trails on terrain|Background/Paths and trails on terrain]]: a search that says how hard the way between two places is.
- [[Measuring terrain realism|Background/Measuring terrain realism]]: ten numbers that say what kind of land a zone is, for the audit.

## Speed

- **[[Integrated GPU speed|Broken Friends/Integrated GPU speed]]:** what each part cost on the Intel GPU, the cuts, and how to measure.
- **[[Desktop freezes|Broken Friends/Desktop freezes]]:** long stops that do not come from the game.
- [[Measuring small speed changes|Background/Measuring small speed changes]]: the order of the runs, and when a difference means nothing.
- [[Profiling Godot on a laptop GPU|Background/Profiling Godot on a laptop GPU]]: the tools, and how to tell the processor from the graphics card.
- [[Integrated laptop GPUs|Background/Integrated laptop GPUs]] and [[Depth testing and overdraw|Background/Depth testing and overdraw]]: why large see-through layers cost most.
- [[Godot's Mobile renderer and draw calls|Background/Godot's Mobile renderer and draw calls]]: what the renderer leaves out, light limits and MultiMesh.
- [[Shadow maps|Background/Shadow maps]]: the shadow settings and what each one costs.
- [[Shader compilation stutter|Background/Shader compilation stutter]] and [[Frame pacing and hitches on PC|Background/Frame pacing and hitches on PC]]: the long frame at the first look, and uneven frames.
- [[Loading worlds in the background|Background/Loading worlds in the background]]: the freeze when a zone changes.
- [[Fast processor code in Rust|Background/Fast processor code in Rust]] and [[Data-oriented design|Background/Data-oriented design]]: a faster generator with the same bits.
- [[Cheap physics in a large 3D world|Background/Cheap physics in a large 3D world]]: bodies only near the bear.

## Meshes, shaders and engine calls

- [[Procedural meshes in Godot|Background/Procedural meshes in Godot]]: arrays, normals, winding, bounding boxes and upload.
- [[Art without imported files in 3D|Background/Art without imported files in 3D]]: shapes and patterns that are made in code.
- [[Color and transparency|Background/Color and transparency]]: colors that go to a 3D shader, vertex colors and the factor pi of a light.
- [[godot-rust in depth|Background/godot-rust in depth]], [[Rust inside Godot|Background/Rust inside Godot]] and [[Godot's servers from Rust|Background/Godot's servers from Rust]]: borrow errors, threads, and work without nodes.
- [[Aperiodic tilings|Background/Aperiodic tilings]]: floors and walls of one stone that never repeat.
- [[Reaction-diffusion patterns|Background/Reaction-diffusion patterns]]: spots, stripes and crusts for skins and rocks, made once as a small tile.
- [[Cracks, fragments and soft cells|Background/Cracks, fragments and soft cells]]: floors and walls with bent edges that look sewn.

## Tests, playtests and tuning

Files: `recorder.rs`, `playtest/`, `autoplay.rs`, `replay.rs`, `look_tour.rs`, `tools/`.

- **[[Playtest recorder and autoplay|Broken Friends/Playtest recorder and autoplay]]:** what a playtest zip holds, the bot and the replay.
- [[Tuning games from feedback|Background/Tuning games from feedback]] and [[Playtesting|Background/Playtesting]]: from Mikey's words to the number behind them.
- [[Deterministic replays|Background/Deterministic replays]] and [[Fixed timesteps|Background/Fixed timesteps]]: runs that must be the same twice.
- [[Automated testing of 3D games|Background/Automated testing of 3D games]] and [[Gyms, sandboxes and debug tools|Background/Gyms, sandboxes and debug tools]]: kinds of test, and maps made for tuning.
- [[Software Vulkan drivers|Background/Software Vulkan drivers]] and [[Comparing rendered images|Background/Comparing rendered images]]: pictures in the cloud, and what they can prove.
- [[Fitting a generator to examples|Background/Fitting a generator to examples]]: letting a program find the settings that meet a list of wishes.

## Builds, crashes and upgrades

- **[[Open technical choices|Broken Friends/Open technical choices]]:** the renderer, Terrain3D and the pinned versions, as of December 13, 2026.
- [[Rust compile times|Background/Rust compile times]] and [[Building a Rust GDExtension in CI|Background/Building a Rust GDExtension in CI]]: slow builds, caches, and what a change builds again.
- [[Native crashes|Background/Native crashes]] and [[Unloading native libraries|Background/Unloading native libraries]]: exit codes, dumps with names, and crashes as the game closes.
- [[Godot 4 release history|Background/Godot 4 release history]]: what each version of Godot changed.

## Sound, scenes and later ideas

- [[In Broken Friends|Ballad Falls/In Broken Friends]]: how the game hosts the music of Ballad Falls.
- [[Silence in game music|Background/Silence in game music]] and [[Adaptive music|Background/Adaptive music]]: when to play nothing, and how to change a piece in play.
- [[Procedural sound effects|Background/Procedural sound effects]] and [[Sounds from physics|Background/Sounds from physics]]: footsteps, wind, water and hits with no recordings.
- [[Cutout cutscenes|Broken Friends/Cutout cutscenes]] and [[World simulations|Broken Friends/World simulations]]: plans for scenes, sand, lava and weather.
- [[Diegetic interfaces|Background/Diegetic interfaces]]: a game that shows its state with no bars on the screen.
- [[Virtual pets|Background/Virtual pets]] and [[AI for many simple agents|Background/AI for many simple agents]]: friends for the bear with needs of their own.
- [[Mini-games|Background/Mini-games]], [[Deliveries in games|Background/Deliveries in games]] and [[Opening minutes of a game|Background/Opening minutes of a game]]: ideas of the 2D version that can come back, and what a new player meets first.
- [[Save systems|Background/Save systems]]: what to keep when the player quits.

## Related pages

- [[Broken Friends]]
- [[Map]]: every page of the wiki, grouped by subject.
