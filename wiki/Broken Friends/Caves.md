# Caves

**Caves** in Broken Friends are a separate volumetric layer under the heightmap surface: Rust makes a [[seeded|Background/Seeded randomness]] graph of chambers and tunnels for each zone, turns it into a signed distance field, and meshes the parts near the bear with surface nets. Mikey asked for very large caves, deeper and larger than Minecraft's (decision R3), in a separate volumetric layer in finite zones (decision R4). This page explains the cave layer that demo 2 builds. The joins with the surface are in [[Cave mouths|Broken Friends/Cave mouths]], and the lighting in [[Cave light|Broken Friends/Cave light]].

This page holds the plan and the first build of November 2026. As of December 25, 2026, the caves have larger caverns, rock forms, special rooms and far walls. [[Cave shapes in code|Broken Friends/Cave shapes in code]] describes the present field and meshes.

## How big

Minecraft's Caves & Cliffs update of 2021 lets players dig down to y = −64 and build up to y = 320, and it added spacious "cheese" caves, long winding "spaghetti" caves and narrow "noodle" caves, with aquifers that make local underground water. In Minecraft one block is 1 m, so the whole world is 384 m from bottom to top.

A Broken Friends zone is 2 × 2 km, and its peaks stand 300 to 600 m above the valley floors. Demo 2 aims for:

- two to five cave systems in each zone;
- chambers 40 to 250 m across and 20 to 120 m high;
- tunnels 3 to 25 m wide;
- systems that go down 250 to 400 m below their highest mouth.

For a 0.40 m bear, a 3 m tunnel is like a wide road and a 200 m chamber is like a stadium. The cave layer also goes up inside the mountains, not only down.

## The cave graph

Each cave system is a graph. Its nodes are points with a radius, placed by the seed; its edges join nodes. A node can be a **chamber**: a large, flattened ball whose surface is bent by low-frequency noise. An edge is a **tunnel**: a capsule from one node to the next, with a radius that changes along it and a path bent by noise. Smooth union joins them, so chambers and tunnels flow into each other without sharp seams.

The graph stays inside the safe part of the zone, away from the [[smoke edge|Broken Friends/Smog and the smoke edge]], and its nodes avoid places where a cave would come so close to the surface that the ground above becomes a thin shell. Mouths are where the graph meets the surface on purpose.

The same graph gives cheap answers to questions the game asks often: is this point in a cave, how far is it from the nearest mouth along the tunnels, and which chamber is it in. These answers do not need a mesh.

## The signed distance field

A signed distance field (SDF) gives, for each point, the distance to the nearest surface: negative inside air, positive inside rock, or the other way around. The cave SDF is the distance to the cave graph's shapes. The final solid is the terrain with the caves cut out of it: the larger of the terrain's distance and the negative cave distance.

The field is not stored. Rust computes it when a chunk needs it, from the graph and from the noise of `bf-worldgen`, which gives [[the same bits on every computer|Background/Floating-point determinism]]. Thus the same seed makes the same caves everywhere. A spatial grid lists which capsules and chambers touch each block of the zone, so a chunk evaluates only the shapes near it.

The research run of November 14, 2026 proposed run-length columns that store the air spans of each column: each column keeps its surface height and a short list of air spans, and most columns have none. With a graph that can answer queries directly, demo 2 does not need them. They stay an option for caves that change while the game runs, such as dug or collapsed rock.

## Meshes

The meshes come from the `fast-surface-nets` crate (MIT or Apache-2.0), which the bear model already uses ([[Surface nets|Background/Surface nets]]). The cave chunks are 32 m cubes with 1 m voxels, so each chunk samples 34 × 34 × 34 points with its padding. Meshes of neighboring chunks fit together without gaps.

Most of the zone is solid rock or open air, and those chunks need no mesh. Before a chunk is sampled, a bound check asks the spatial grid whether any cave shape comes near it. If none does, the chunk is solid and is skipped. Only chunks with a change of sign get a mesh.

Meshing runs on Rust worker threads (`rayon`). The main thread only takes finished vertex arrays and makes Godot meshes from them, a few chunks for each frame, so a large chamber appears over a short time and does not cause a hitch ([[Loading worlds in the background|Background/Loading worlds in the background]], [[Procedural meshes in Godot|Background/Procedural meshes in Godot]]).

## Streaming

The game keeps meshes for the cave chunks within about 96 m of the camera, and frees the ones that are farther away. Inside a chamber of 200 m, the far walls are then missing; the cave fog and the dark hide that at first ([[Cave light|Broken Friends/Cave light]]). A later step adds a coarser level of detail, with 2 m voxels, for chunks from about 48 m out, and hides the seams between the two levels.

Each chunk is one mesh and one draw call. Demo 2 gives the caves at most 80 draw calls. Cave meshes do not cast sun shadows, because the sun does not reach inside.

## Collision

Only the chunks within about 16 to 24 m of the bear get collision. Their triangles go into a concave polygon shape, built from a flat list of triangles that worker threads prepare. A chunk near the bear gets its collision before its mesh, so the bear can never stand where the game has a mesh but no floor. The recorder writes an event if the bear is ever near a cave chunk that has no collision.

The bear's [[climbing|Broken Friends/Climbing]] code finds walls with ray casts, so it works on cave walls without changes. The parts of the game that treat the heightmap as the ground must change: the code that puts the bear back on the ground, the "through the ground" event, the follow camera, the start point, the scatter and the obstacles ([[Cave mouths|Broken Friends/Cave mouths]]).

## Cost

Cave meshes are opaque and use a simple shader with vertex colors, so the expected cost is about 1.5 ms of GPU time inside a large chamber on [[Intel UHD Graphics|Broken Friends/Integrated GPU speed]]. From outside, only the mouth chunks show, about 0.3 ms. These are targets; the "Cave tour" test on the Tests page measures them.

## What the first build did

Rows S-161 and S-164 built the first cave layer on November 15, 2026 (`rust/worldgen/src/caves/`, `rust/game/src/caves.rs`). Later rows change the shapes, so this section records that first version.

- **Shapes.** A chamber is an ellipsoid with a flat floor plane. Its distance uses Inigo Quilez's estimate for an ellipsoid, which is only right near the surface, so the code clamps it between two simple bounds to keep the bound check safe. A tunnel is a chain of capsules whose radius changes in a straight line along it.
- **Smooth union.** The shapes join with Quilez's polynomial smooth minimum. A chain of joins never goes more than the blend width below the smallest distance.
- **Equal chunks.** A shape counts at a point only if its distance there is less than its reach: 6 m, plus twice the blend width, plus the bumps. The rule depends only on the point, so a chunk fill, the whole grid and a loop over every shape give the same bits, and a test checks this.
- **Bound check.** Each shape gives the lowest and highest distance it can have in a ball around a block, from how fast its distance can change. On the 32 m blocks of seeds 1, 7 and 42, about 92% had no cave at all, and about 35 to 40% of the rest had a wall on a 4 m grid.
- **Noise.** The bumps use the game's own 3D gradient noise, with the 12 cube-edge gradients of Ken Perlin's "Improving Noise" (2002), four octaves and a 40 m scale.
- **Sky visibility.** Dijkstra's shortest-path search on the graph gives each point its distance along the tunnels to the nearest mouth, and the light falls off exponentially with that distance. It is cheap and smooth, but it is not a ray cast ([[Cave light|Broken Friends/Cave light]]).
- **Seams.** `fast-surface-nets` makes no faces on the positive boundary of a chunk, so chunks of 32 voxels that sample 34 points, starting one voxel before the corner, fit together. A test welds eight chunks around a ball and finds each edge in exactly two triangles.
- **Ground in the field.** Near the surface the cave mesh would repeat the terrain, so a chunk drops each vertex that lies on the ground, unless it is in a cave mouth, its band or a ring two samples wide around it. The ring sinks 8 cm under the terrain edge so no gap shows ([[Cave mouths|Broken Friends/Cave mouths]]).
- **Holes in Terrain3D.** The hole bit in the control map works: in headless tests on seeds 1, 7 and 42, the bear fell through the ground at a hole and stood on the cave collision.

The first costs came from a laptop that was building Rust at the same time, so they are not valid speed results: a chunk took 2 to 6 ms on one thread and up to 50 ms under load, the Cave tour showed 16 to 80 cave meshes with 20,000 to 160,000 triangles, and the cave work on the main thread was 0.04 to 0.11 ms on average and 2.4 ms at most.

## Related pages

- [[Cave shapes in code|Broken Friends/Cave shapes in code]]
- [[Cave mouths|Broken Friends/Cave mouths]]
- [[Cave light|Broken Friends/Cave light]]
- [[Surface nets|Background/Surface nets]]
- [[Caves in nature|Background/Caves in nature]]
- [[Procedural caves|Background/Procedural caves]]
- [[Smooth blending of distance fields|Background/Smooth blending of distance fields]]

## Sources

The game repo `nowmichaelclark/brokenfriends`: decisions R3 and R4 in `plan/decisions.md`; `plan/demo-2.md`; `game/systems/world.md`; the code in `rust/worldgen/src/caves/` and `rust/game/src/caves.rs`; and the research note of November 14 and 15, 2026, which this page replaced in December 2026.

The research note cites these sources. The code is the game's own; only formulas came from the articles.

- Inigo Quilez, [distance functions and smooth minimum](https://iquilezles.org/articles/).
- Ken Perlin, "Improving Noise", SIGGRAPH 2002.
- [fast-surface-nets-rs](https://github.com/bonsairobo/fast-surface-nets-rs), MIT or Apache-2.0, the cave mesher.
- [feldspar](https://github.com/bonsairobo/feldspar), MIT, for chunk patterns, studied only.
- [transvoxel_rs](https://github.com/Gnurfos/transvoxel_rs), MIT or Apache-2.0, for seams between levels of detail if they are needed.
- Matt Keeter, [MPR](https://www.mattkeeter.com/research/mpr/), interval arithmetic to skip empty or full blocks.
- [godot_voxel](https://github.com/Zylann/godot_voxel), MIT, chunk streaming, collision and threads in Godot, read only.
- Veloren, [devblog 16](https://veloren.net/blog/devblog-16/), column storage, GPL-3.0, studied only.

Other sources:

- Minecraft.net (December 3, 2021), the article on the features of Caves & Cliffs: Part II. <https://www.minecraft.net/article/caves---cliffs-part-ii-the-features>
- fast-surface-nets documentation. <https://docs.rs/fast-surface-nets/latest/fast_surface_nets/>
