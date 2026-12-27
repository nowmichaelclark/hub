# Geometry clipmaps

---

A **geometry clipmap** is a way to draw a large terrain from a height map with a set of square grids, one inside the other, that all move with the camera. The innermost grid has the smallest squares. Each grid around it covers twice the width with squares twice as large, so the ground near the viewer is fine and the ground far away is coarse. The grids themselves are flat and never change. A shader reads the height of each point from a texture as the grid slides over the world.

Frank Losasso and Hugues Hoppe described the method in 2004, and it has since been used in games such as *The Witcher 3* and in the Terrain3D add-on for Godot. Its cost is steady, because the number of triangles depends on the size of the grids and not on the shape of the land. The price is that flat ground gets as many triangles as a cliff, that borders between grids need care, and that distant peaks can change shape as the viewer comes closer.

**Contents**

- 1 History
- 2 Structure
  - 2.1 Levels and rings
  - 2.2 Movement
  - 2.3 Borders between levels
- 3 Cost
- 4 Faults
- 5 Other methods
- 6 Terrain3D
- 7 Collision and height queries
- 8 See also
- 9 References

## History

Earlier programs chose the triangles of a terrain from its shape, with many triangles on rough ground and few on flat ground. Losasso and Hoppe argued in 2004 that such fine choices were no longer needed, because graphics cards had become so fast, above all with grids kept in their own memory. They showed a height map of the United States, 40.4 gigabytes in size, compressed to 355 megabytes. Drawing alone ran at 120 frames per second, and the whole system held a nearly even 60.[1]

In that first version, the processor filled the grids with heights. In 2005, Arul Asirvatham and Hoppe moved nearly all of the work to the graphics card, with the heights in textures that the vertex shader reads.[2] The Terrain3D documentation names *The Witcher 3* as a game that uses a clipmap.[3]

## Structure

### Levels and rings

Each level is a square grid with the same number of points on each side, usually 255 in the 2005 version. The spacing of the points doubles from one level to the next.[1][2] Only the finest level is drawn as a full square. The others are hollow rings, because the level inside covers their middle.[2]

The reach follows from this doubling. If the finest level reaches 100 meters (330 ft) from the viewer, four levels reach 800 meters (2,600 ft) and seven reach 6.4 kilometers (4 mi). Each new level adds about the same number of triangles, so the reach doubles for a fixed cost.

The rings are put together from a few reused pieces. The 2005 version uses 12 square blocks for each ring, four narrow strips that fill the gaps in the middle of the sides, and an L-shaped strip on the inside. Each block can be skipped if it lies outside the view, with a box that covers the lowest and highest ground in it. For a view 90 degrees wide, this cuts the load by a factor of two to three, depending on the direction of the view.[2]

### Movement

A grid does not slide smoothly. Each of its points stands for exactly one stored height, so the grid moves in whole steps.[2] The ground then looks stable while the grid moves, because the heights stay fixed in place.[4] At a part of a step, a point would fall between two stored heights and read a mixed value, and the drawn surface would change shape as the viewer moved.

The outer edge of each level must also lie on the points of the next coarser one. For this reason the number of points on a side is odd, and a level is never exactly in the middle of the coarser level around it. A gap one square wide remains on two sides, and the L-shaped strip fills it. The strip can lie in any of four positions, depending on where the finer level sits.[2]

The textures work in the same way. When a level moves, only a small L-shaped area of new heights must be filled in, and it takes the place of the heights that left the level on the opposite sides. The rest stays where it is, because the shader wraps around the edge of the texture.[2]

### Borders between levels

At a border, a fine grid has a point in the middle of each edge of the coarse grid. If the two heights differ there, a crack opens. Losasso and Hoppe solved this with a transition zone, one tenth of the grid wide, near the outer edge of each level. In this zone, the shader blends from the fine height to the coarse height, so that the two agree exactly at the border. A row of triangles with no area closes the last gaps, where single pixels could still be missing along the border.[1][2] The gradual change, also called geomorphing, avoids a sudden pop when ground passes from one level to the next.[2]

## Cost

The number of triangles is nearly the same in every frame. The paper gives this as an advantage, because rough ground does not slow the drawing down. The disadvantage is the other side of the same rule: the method always assumes the worst case, so its mesh has more triangles than those of earlier methods.[1] A flat plain gets as many triangles as a mountain range.

The work for each vertex is small, but each one reads a texture. In 2005, these reads were a bottleneck, and without them the frame rate rose from about 130 to 185 frames per second.[2] When the viewer flies high above the ground, the finest levels are denser than the screen can show and make the picture worse. The 2005 version turns off a level when its grid is narrower than 2.5 times the height of the viewer.[2]

The pixels of the ground cost time as well, and [[Terrain texturing by slope and height|Background/Terrain texturing by slope and height]] covers that side.

## Faults

A tall and thin feature, such as a needle of rock, can appear a little too late as the viewer comes closer. The authors name this limit themselves, and add that real terrain rarely has such shapes. The coarse levels hold smoothed versions of the map, made with a filter, and not single samples of it.[1]

Light can look wrong far away, because normals from widely spaced points do not fit the real slope. Terrain3D therefore works out the normals in the pixel shader, from the height map.[5]

Whole pieces can vanish at some view angles. The grids are flat until the shader lifts them, so the box that the engine uses to decide what is in view must be set from the lowest and highest ground. If the shader lifts the ground out of this box, pieces of the terrain can be skipped although they are in view.[6]

A height map has one height for each place, so overhangs and caves cannot be part of it. They need holes in the terrain and meshes of their own.[7]

## Other methods

Some other systems cut the terrain into square chunks, each with a mesh of its own. As the camera moves forward, meshes far behind it are destroyed and new ones are made in front.[3] The program then has to build meshes for as long as the camera moves, while a clipmap builds its meshes only once.

Filip Strugar's CDLOD method, published in 2010, puts regular grids in a quadtree, a tree in which each square splits into four. It picks the detail from the true 3D distance to the viewer, so that height counts as well, and it blends between levels without stitching.[8] Activision's terrain, shown at SIGGRAPH in 2023, also uses a quadtree. Its coarser squares are meshes that were simplified in advance to keep the outline of the hills, about 27 megabytes for a large map, and their points slide toward the coarser mesh before the change.[9]

## Terrain3D

Terrain3D is a terrain add-on for Godot. Its documentation calls it a geomorphing clipmap.[4] The meshes are made once, at the start, and are centered again on the camera at intervals.[3] One pixel of the height map is one vertex of the finest level, and `vertex_spacing` stretches both together.[3]

*Settings of Terrain3D that change the grids.[6]*

| Setting | Default | Meaning |
|---|---|---|
| mesh_size | 48 | The finest level has 4 x mesh_size + 2 squares on each side, two of them for seams |
| mesh_lods | 7 | Number of levels |
| vertex_spacing | 1.0 | Distance between the points |
| cull_margin | 0.0 | Extra height for the bounding boxes |
| region_size | 256 | Points on each side of one stored tile |

With the default size, the finest level has 194 squares on each side and so reaches 97 meters (318 ft) from the center at a spacing of one meter. If each level reaches twice as far as the last, as in the published method, four levels reach 776 meters (2,550 ft).

The performance page of the add-on lists what makes it faster: fewer levels, a smaller mesh size, a wider spacing, a nearer far plane for the camera, and no shadows from the terrain, if the lighting allows it. It warns against the cull margin, which can cost time and is needed only with a noise background. It also says that the default shader is complex and made for desktop graphics cards, and it offers a lightweight shader for weaker ones and a minimum shader as a base for new ones.[10]

## Collision and height queries

The vertex shader of a clipmap lifts the ground on the graphics card, so physics needs a shape of its own. Terrain3D makes one only near the camera by default, in pieces of size 16 within a distance of 64.[6] It can also build the shape for the whole map at the start, which takes much memory on large terrains.[11] The physics shape has the detail of the height map, as the finest level does. Farther away, the drawn ground is coarser, so a distant object may seem to float or sink a little.

Many questions about the ground need no physics. The documentation of Terrain3D says that a ray cast is only needed when the horizontal position of the hit is unknown. For a known position, the guide points to `get_height`, which returns NaN outside the stored regions.[11] In version 1.1.0, however, that function reads one point without blending, and `get_surface_height` gives the blended height and NaN in a hole.[12] [[Height queries on terrain|Background/Height queries on terrain]] describes the difference. For thousands of lookups, it is faster to read the image directly, but without the blending.[11] Without it, an object that stands between two points can be slightly above or below the drawn ground.

## See also

- [[Noise for terrain and placement|Background/Noise for terrain and placement]]
- [[Terrain erosion|Background/Terrain erosion]]
- [[Jolt Physics in Godot|Background/Jolt Physics in Godot]]
- [[Procedural meshes in Godot|Background/Procedural meshes in Godot]]
- [[Fog and aerial perspective|Background/Fog and aerial perspective]]

## References

1. Losasso, Frank; Hoppe, Hugues (2004). ["Geometry clipmaps: terrain rendering using nested regular grids"](https://www.hhoppe.com/geomclipmap.pdf). *ACM Transactions on Graphics*. 23 (3).
2. Asirvatham, Arul; Hoppe, Hugues (2005). ["Terrain Rendering Using GPU-Based Geometry Clipmaps"](https://developer.nvidia.com/gpugems/gpugems2/part-i-geometric-complexity/chapter-2-terrain-rendering-using-gpu-based-geometry). *GPU Gems 2*. NVIDIA. Retrieved December 25, 2026.
3. ["System Architecture"](https://github.com/TokisanGames/Terrain3D/blob/main/doc/docs/system_architecture.md). *Terrain3D documentation*. Tokisan Games. Retrieved December 25, 2026.
4. ["Introduction"](https://github.com/TokisanGames/Terrain3D/blob/main/doc/docs/introduction.md). *Terrain3D documentation*. Tokisan Games. Retrieved December 25, 2026.
5. ["Shader Design"](https://github.com/TokisanGames/Terrain3D/blob/main/doc/docs/shader_design.md). *Terrain3D documentation*. Tokisan Games. Retrieved December 25, 2026.
6. ["Terrain3D.xml"](https://github.com/TokisanGames/Terrain3D/blob/main/doc/doc_classes/Terrain3D.xml). *Terrain3D class reference*. Tokisan Games. Retrieved December 25, 2026.
7. ["HeightMapShape3D.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/HeightMapShape3D.xml). *Godot Engine class reference* (4.7.1). Retrieved December 25, 2026.
8. Strugar, Filip (2010). ["CDLOD"](https://github.com/fstrugar/CDLOD). GitHub. Retrieved December 25, 2026. The author's page for the paper "Continuous Distance-Dependent Level of Detail for Rendering Heightmaps".
9. Etienne, Stephane (2023). ["Large Scale Terrain Rendering"](https://advances.realtimerendering.com/s2023/Etienne%28ATVI%29-Large%20Scale%20Terrain%20Rendering%20with%20notes%20%28Advances%202023%29.pdf). *Advances in Real-Time Rendering in Games*, SIGGRAPH 2023. Activision. Retrieved December 25, 2026.
10. ["Performance"](https://github.com/TokisanGames/Terrain3D/blob/main/doc/docs/performance.md). *Terrain3D documentation*. Tokisan Games. Retrieved December 25, 2026.
11. ["Collision"](https://github.com/TokisanGames/Terrain3D/blob/main/doc/docs/collision.md). *Terrain3D documentation*. Tokisan Games. Retrieved December 25, 2026.
12. ["terrain_3d_data.cpp"](https://github.com/TokisanGames/Terrain3D/blob/v1.1.0-stable/src/terrain_3d_data.cpp) and ["terrain_3d_data.h"](https://github.com/TokisanGames/Terrain3D/blob/v1.1.0-stable/src/terrain_3d_data.h). *Terrain3D* source (1.1.0). GitHub. Retrieved December 26, 2026.

*Categories: Terrain rendering | Level of detail | Computer graphics*
