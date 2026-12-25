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

Earlier programs chose the triangles of a terrain from its shape, with many triangles on rough ground and few on flat ground. Losasso and Hoppe argued in 2004 that such fine choices were no longer needed, because graphics cards drew regular grids from their own memory so fast. They showed a height map of the United States, 40.4 gigabytes in size, compressed to 355 megabytes and drawn at 120 frames per second.[1]

In that first version, the processor filled the grids with heights. In 2005, Arul Asirvatham and Hoppe moved nearly all of the work to the graphics card, with the heights in textures that the vertex shader reads.[2] Most later versions follow this form. The Terrain3D documentation names *The Witcher 3* as a game that uses a clipmap.[3]

## Structure

### Levels and rings

Each level is a square grid with the same number of points on each side, usually 255 in the 2005 version. The spacing of the points doubles from one level to the next.[1][2] Only the finest level is drawn as a full square. The others are hollow rings, because the level inside covers their middle.[2]

The reach follows from this doubling. If the finest level reaches 100 meters (330 ft) from the viewer, four levels reach 800 meters (2,600 ft) and seven reach 6.4 kilometers (4 mi). Each new level adds about the same number of triangles, so the reach doubles for a fixed cost. When fog hides the distance, the outer levels can be left out.

The rings are put together from a few reused pieces. The 2005 version uses 12 square blocks for each ring, four narrow strips that fill the gaps in the middle of the sides, and an L-shaped strip on the inside. Each block can be skipped if it lies outside the view, with a box that covers the lowest and highest ground in it. For a view 90 degrees wide, this cuts the triangles by a factor of two to three.[2]

### Movement

A grid does not slide smoothly. It jumps by whole steps, so that its points always land on the same places of the height map. If it moved by a part of a step, the points would read different heights in each frame, and the ground would seem to swim. The L-shaped strip exists because of these jumps: a coarse grid moves in larger steps than the one inside, so the gap between them changes sides.[2]

The textures work in the same way. When a level moves, only a thin strip of new heights must be loaded, and it overwrites the strip that left the area on the other side. The rest stays where it is, because the shader wraps around the edge of the texture.[2]

### Borders between levels

At a border, a fine grid has a point in the middle of each edge of the coarse grid. If the two heights differ there, a crack opens. Losasso and Hoppe solved this with a transition zone, one tenth of the grid wide, near the outer edge of each level. In this zone, the shader blends from the fine height to the coarse height, so that the two agree exactly at the border. A row of triangles with no area closes the last gaps that rounding can leave.[1][2] This gradual change is also called geomorphing. It removes the sudden pop when ground passes from one level to the next.

## Cost

The number of triangles is nearly the same in every frame. The paper gives this as the main advantage: rough ground does not slow the game down.[1] The disadvantage is the other side of the same rule, since the method always pays for the worst case. The grid draws a flat plain with as many triangles as a mountain range.[1]

The work for each vertex is small, but each one reads a texture. In 2005, these reads were the slowest part, and without them the frame rate rose from about 130 to 185 frames per second.[2] When the viewer flies high above the ground, the finest levels add nothing. The 2005 version turns off a level when its grid is narrower than 2.5 times the height of the viewer.[2]

The pixels of the ground cost time as well, and [[Terrain texturing by slope and height|Background/Terrain texturing by slope and height]] covers that side.

## Faults

A tall and thin feature, such as a needle of rock, can appear too late, because a coarse level skips over it. The authors name this limit themselves.[1] The coarse levels should hold a smoothed version of the map, as the published method does, rather than single samples of it.[2]

Light can look wrong far away, because normals from widely spaced points do not fit the real slope. Terrain3D therefore works out the normals in the pixel shader, from the full height map.[4]

Whole pieces can vanish at some view angles. The grids are flat until the shader lifts them, so the engine cannot know their true height. Their bounding boxes must include the lowest and highest ground.[5]

A height map has one height for each place, so overhangs and caves cannot be part of it. They need holes in the terrain and meshes of their own.[6]

## Other methods

A common older method cuts the terrain into square chunks, each with meshes of its own. Meshes far behind the camera are thrown away and new ones are made ahead of it.[3] This suits worlds that are generated in pieces, but the program has to build meshes all the time, and borders between chunks of different detail need stitches or skirts.

Filip Strugar's CDLOD method, published in 2010, puts regular grids in a quadtree, a tree in which each square splits into four. It picks the detail from the true 3D distance to the viewer, so that height counts as well, and it blends between levels without stitching.[7] Activision's terrain, shown at SIGGRAPH in 2023, also uses a quadtree. Its distant squares are meshes that were simplified in advance to keep the outline of the hills, about 27 megabytes for a large map, and their points slide toward the coarser mesh before the change.[8] Both methods adapt more closely to the ground, and both need more preparation than a clipmap.

## Terrain3D

Terrain3D is a terrain add-on for Godot 4, written in C++. Its documentation calls it a geomorphing clipmap.[9] The meshes are made once, at the start, and are centered again on the camera at intervals.[3] One pixel of the height map is one vertex of the finest level, and `vertex_spacing` stretches both together.[3]

*Settings of Terrain3D that change the grids.[5]*

| Setting | Default | Meaning |
|---|---|---|
| mesh_size | 48 | The finest level has 4 x mesh_size + 2 squares on each side |
| mesh_lods | 7 | Number of levels |
| vertex_spacing | 1.0 | Distance between the points |
| cull_margin | 0.0 | Extra height for the bounding boxes |
| region_size | 256 | Points on each side of one stored tile |

With the default size, the finest level has 194 squares on each side and so reaches 97 meters (318 ft) from the center at a spacing of one meter. If each level reaches twice as far as the last, as in the published method, four levels reach 776 meters (2,550 ft).

The performance page of the add-on lists what makes it faster: fewer levels, a smaller mesh size, a wider spacing, a nearer far plane for the camera, and no shadows from the terrain. It warns against a cull margin that is not needed. It also says that the default shader is complex and made for desktop graphics cards, and it includes a lightweight and a minimum shader as starting points for weaker ones.[10]

## Collision and height queries

A clipmap exists only on the graphics card. Physics needs a shape of its own, built from the same height map. Terrain3D makes it only near the camera by default, in tiles of 16 points within a radius of 64, and can also build it for the whole map at the start, which takes much memory.[5][11] The two surfaces match at the finest level. Farther away, the drawn ground is coarser than the collision, so a distant object may seem to float or sink a little.

Many questions about the ground need no physics. The documentation of Terrain3D says that a ray cast is only needed when the horizontal position of the hit is unknown. For a known position, `get_height` reads the map and blends between the points, and it returns NaN in a hole.[11] For thousands of lookups, it is faster to read the image directly, but without the blending.[11] A program must then blend in the same way as the mesh, or objects stand slightly off the ground.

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
4. ["Shader Design"](https://github.com/TokisanGames/Terrain3D/blob/main/doc/docs/shader_design.md). *Terrain3D documentation*. Tokisan Games. Retrieved December 25, 2026.
5. ["Terrain3D.xml"](https://github.com/TokisanGames/Terrain3D/blob/main/doc/doc_classes/Terrain3D.xml). *Terrain3D class reference*. Tokisan Games. Retrieved December 25, 2026.
6. ["HeightMapShape3D.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/HeightMapShape3D.xml). *Godot Engine class reference* (4.7.1). Retrieved December 25, 2026.
7. Strugar, Filip (2010). ["CDLOD"](https://github.com/fstrugar/CDLOD). GitHub. Retrieved December 25, 2026. The author's page for the paper "Continuous Distance-Dependent Level of Detail for Rendering Heightmaps".
8. Etienne (2023). ["Large Scale Terrain Rendering"](https://advances.realtimerendering.com/s2023/Etienne%28ATVI%29-Large%20Scale%20Terrain%20Rendering%20with%20notes%20%28Advances%202023%29.pdf). *Advances in Real-Time Rendering in Games*, SIGGRAPH 2023. Activision. Retrieved December 25, 2026.
9. ["Introduction"](https://github.com/TokisanGames/Terrain3D/blob/main/doc/docs/introduction.md). *Terrain3D documentation*. Tokisan Games. Retrieved December 25, 2026.
10. ["Performance"](https://github.com/TokisanGames/Terrain3D/blob/main/doc/docs/performance.md). *Terrain3D documentation*. Tokisan Games. Retrieved December 25, 2026.
11. ["Collision"](https://github.com/TokisanGames/Terrain3D/blob/main/doc/docs/collision.md). *Terrain3D documentation*. Tokisan Games. Retrieved December 25, 2026.

*Categories: Terrain rendering | Level of detail | Computer graphics*
