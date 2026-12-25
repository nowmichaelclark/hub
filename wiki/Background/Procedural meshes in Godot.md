# Procedural meshes in Godot

---

**Procedural meshes in Godot** are 3D shapes that a program builds while a game runs, instead of loading them from a file made by an artist. A mesh is a set of surfaces, and each surface is a group of arrays that hold the positions, normals, colors and texture coordinates of its vertices, plus an optional list of indices that joins the vertices into triangles. Godot has four tools for this work. One of them, `ArrayMesh`, takes the finished arrays directly.

Some visible faults come straight from the data. Triangles listed in the wrong direction are invisible from the front, wrong normals change the light on the surface, and a bounding box that does not match a shader makes objects vanish at the edge of the screen. The data also has a cost: indices take two or four bytes depending on the number of vertices, positions can be compressed, and automatic levels of detail are made for imported scenes but not for meshes from code.

**Contents**

- 1 Tools
- 2 Surface arrays
  - 2.1 Winding order
  - 2.2 Indices
  - 2.3 Memory for each vertex
- 3 Normals
- 4 Bounding boxes
- 5 Changing a mesh
- 6 Levels of detail
- 7 Order of the triangles
- 8 Threads
- 9 Collision shapes
- 10 See also
- 11 References

## Tools

All of Godot's tools for making geometry run on the processor, not on the graphics card. The documentation describes four of them.[1]

*Godot's tools for building meshes.[1]*

| Tool | Style | Suited to |
|---|---|---|
| ArrayMesh | Whole arrays at once | Static meshes; slightly faster than SurfaceTool |
| SurfaceTool | One vertex at a time | Static meshes; can make normals and indices |
| ImmediateMesh | One vertex at a time | Simple shapes that change every frame, such as debug lines |
| MeshDataTool | Vertices, edges and faces | Algorithms that need the edges or faces; not fast |

A program can also skip the resource and call the RenderingServer directly, which [[Godot's servers from Rust|Background/Godot's servers from Rust]] describes. For many copies of one mesh, a MultiMesh draws them together, with one material for each surface.[1]

## Surface arrays

A surface is an array with a fixed number of slots, and each slot holds one kind of data. The vertex array is required and the others are optional. Apart from the index array, every array must have as many entries as there are vertices, or an exact multiple, such as four numbers for each tangent.[2] Each surface has one material.[1]

### Winding order

The winding order is the direction in which the corners of a triangle are listed. In Godot, the front of a triangle is the side from which the corners run clockwise.[2] Shaders hide the back of each triangle by default, and the render mode `cull_disabled` shows both sides.[3] A closed mesh with the wrong order therefore looks inside out: its near walls are missing and its far walls show. Swapping two corners of a triangle turns its front to the other side.

### Indices

Without an index array, each group of three vertices is one triangle, and a corner shared by six triangles is stored six times. With an index array, the vertices are stored once and the indices name them, which is usually faster.[1] A vertex carries one normal and one color, so an edge that should look sharp, or that separates two colors, still needs its vertices twice.[4]

Godot chooses the size of the indices by itself. The 4.7.1 source code uses two bytes for each index when the surface has at most 65,536 vertices, and four bytes above that.[5] A terrain piece of 256 by 256 points has exactly 65,536 vertices and stays within the small size.

### Memory for each vertex

In the same source, a position takes 12 bytes, a normal 4, a tangent 4 and a color 4. A surface that has normals but no tangents still gets the space for tangents. A set of texture coordinates takes 8 bytes. Four custom channels can each hold 4 to 16 bytes of other data.[5] Two of the custom formats store four numbers in one byte each, so the values move in coarse steps.[4]

The flag `ARRAY_FLAG_COMPRESS_ATTRIBUTES` reduces this. It stores positions as 16-bit numbers, packs the normal and tangent together, and halves the texture coordinates.[4] A position then takes 8 bytes, and the tangent no space of its own.[5] The class reference says that such a mesh must have positions alone, or positions with both normals and tangents. Importers turn the flag on when they can,[4] while a mesh from code must ask for it.[2] The 4.7.1 source refuses tangents without normals, but it fills in missing tangents by itself. In the same source, each compressed position is rounded to one of 65,536 values along each side of the bounding box of its surface.[5] Two pieces with different boxes round the same point differently, so they may no longer meet exactly at a shared border.

## Normals

A normal is the direction that a surface faces at a vertex, and it decides how much light the surface receives. Microsoft's Direct3D guide explains this for Gouraud shading, which calculates the light at each vertex and blends it across the triangle. A normal that lies between the directions of two faces makes the edge between them look round. Separate normals for each face make it look sharp.[6]

`SurfaceTool.generate_normals` makes them from the triangles. Neighboring faces in the same smooth group are blended, and group -1 gives flat faces.[7] The source shows the method: it adds the unit normals of all faces at a point and scales the sum back to length one.[8] A tiny sliver of a triangle therefore counts as much as a large one. The tool also knows only the triangles that it was given. When a world is built in pieces, the normals along the border of a piece leave out the triangles of its neighbor, so the two sides can get different light at the same point. A chapter of *GPU Gems 3* on terrain avoids triangles for this step: it takes the normal from the gradient of the function that defines the shape, which is the direction in which the function changes fastest.[9]

Godot scales every normal that is not of length one, which the class reference warns can change the look.[4]

## Bounding boxes

Godot skips objects whose bounding box lies outside the view. The box comes from the vertex positions, so a shader that moves vertices, as for waves or for a terrain that takes its height from a texture, can leave the box. The object then vanishes while a part of it should still show. `ArrayMesh` has a `custom_aabb` for this case,[2] and each geometry node has `extra_cull_margin`, which makes the box larger, and a `custom_aabb` of its own.[10]

## Changing a mesh

A surface can be removed and added again, or parts of its buffers can be overwritten in place. `surface_update_vertex_region` takes raw bytes and an offset, and the size of one vertex can be read from the RenderingServer.[2] The positions stand together at the start of the buffer and take 12 bytes each, or 8 when they are compressed. The normals and tangents follow in a block of their own.[5]

When a mesh has several surfaces, the RenderingServer can create it from all of them in one call. The class reference says this is more efficient than to add the surfaces one by one.[11]

## Levels of detail

Imported 3D scenes get simpler versions of each mesh for use at a distance. The import step makes them with the open-source library meshoptimizer.[12] A mesh from code has none unless the program adds them. The function that adds a surface accepts a list of extra index arrays, each with a number that sets the distance at which it is used. All levels share the same vertices, so only the indices cost more memory.[2]

`ImporterMesh.generate_lods` makes the levels from code.[13] Meshes with very few vertices get no simpler version, and vertex colors can reduce the number of levels.[14] When a larger surface is cut into pieces and each is simplified alone, cracks can open between them. The meshoptimizer library has an option against this, which keeps the edges on the border of a mesh.[15] In the 4.7.1 source, `generate_lods` always turns this option on. It skips a surface that has no indices.[16]

Whole objects can also be swapped by distance with visibility ranges, which [[Godot's Mobile renderer and draw calls|Background/Godot's Mobile renderer and draw calls]] covers.

## Order of the triangles

A graphics card keeps the last few processed vertices, and it runs the vertex shader again for a vertex that has left this store. The documentation of meshoptimizer gives an order of work: remove duplicate vertices, sort the triangles so that they reuse recent vertices, optionally sort them to reduce overdraw, and last put the vertices in the order in which the indices use them.[15] `SurfaceTool.optimize_indices_for_cache` does the second step in Godot.[8]

Shadow maps need only positions. `ArrayMesh` accepts a `shadow_mesh`, a second mesh with merged vertices and no other data, which must have exactly the same positions.[2] It helps most when many vertices are doubled for sharp edges or for seams in the texture coordinates.[15]

## Threads

Building arrays is plain calculation and can run on any thread. The step that needs care is the hand-over. The documentation allows a program to load and change meshes on one thread and to add them to the active scene on the main thread. It warns that calls that touch the graphics card from another thread can stall, because they must wait for the rendering server.[17] A setting puts rendering on a thread of its own, but the class reference calls it experimental, with known bugs that can crash the game, and advises against it for finished products.[14]

Meshes that are all added in one frame make that frame longer. [[Frame pacing and hitches on PC|Background/Frame pacing and hitches on PC]] explains why a single long frame is easy to notice.

## Collision shapes

A mesh has no collision by itself. `create_trimesh_shape` makes a triangle shape from it,[4] and `ConcavePolygonShape3D` also takes a plain list of corners, three for each triangle.[18] That list has no indices, so an indexed mesh must be written out in full. The helper that adds a collision body to a mesh node is mainly meant for testing.[19] The limits of such shapes are described in [[Jolt Physics in Godot|Background/Jolt Physics in Godot]].

## See also

- [[Surface nets|Background/Surface nets]]
- [[Art without imported files in 3D|Background/Art without imported files in 3D]]
- [[Procedural plants|Background/Procedural plants]]
- [[Terrain texturing by slope and height|Background/Terrain texturing by slope and height]]
- [[godot-rust in depth|Background/godot-rust in depth]]
- [[Color and transparency|Background/Color and transparency]]
- [[Loading worlds in the background|Background/Loading worlds in the background]]

## References

1. ["Procedural geometry"](https://docs.godotengine.org/en/stable/tutorials/3d/procedural_geometry/index.html). *Godot Engine documentation*. Read from its source in the godot-docs repository, branch 4.7. Retrieved December 25, 2026.
2. ["ArrayMesh.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/ArrayMesh.xml). *Godot Engine class reference* (4.7.1). Retrieved December 25, 2026.
3. ["Spatial shaders"](https://docs.godotengine.org/en/stable/tutorials/shaders/shader_reference/spatial_shader.html). *Godot Engine documentation*. Read from its source in the godot-docs repository, branch 4.7. Retrieved December 25, 2026.
4. ["Mesh.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/Mesh.xml). *Godot Engine class reference* (4.7.1). Retrieved December 25, 2026.
5. ["rendering_server.cpp"](https://github.com/godotengine/godot/blob/4.7.1-stable/servers/rendering/rendering_server.cpp). *Godot Engine source code* (4.7.1). Retrieved December 25, 2026.
6. ["Face and Vertex Normal Vectors (Direct3D 9)"](https://learn.microsoft.com/en-us/windows/win32/direct3d9/face-and-vertex-normal-vectors). *Microsoft Learn*. January 6, 2021. Retrieved December 25, 2026.
7. ["SurfaceTool.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/SurfaceTool.xml). *Godot Engine class reference* (4.7.1). Retrieved December 25, 2026.
8. ["surface_tool.cpp"](https://github.com/godotengine/godot/blob/4.7.1-stable/scene/resources/surface_tool.cpp). *Godot Engine source code* (4.7.1). Retrieved December 25, 2026.
9. Geiss, Ryan. ["Chapter 1. Generating Complex Procedural Terrains Using the GPU"](https://developer.nvidia.com/gpugems/gpugems3/part-i-geometry/chapter-1-generating-complex-procedural-terrains-using-gpu). *GPU Gems 3*. NVIDIA. Retrieved December 25, 2026.
10. ["GeometryInstance3D.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/GeometryInstance3D.xml). *Godot Engine class reference* (4.7.1). Retrieved December 25, 2026.
11. ["RenderingServer.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/RenderingServer.xml). *Godot Engine class reference* (4.7.1). Retrieved December 25, 2026.
12. ["Mesh level of detail (LOD)"](https://docs.godotengine.org/en/stable/tutorials/3d/mesh_lod.html). *Godot Engine documentation*. Read from its source in the godot-docs repository, branch 4.7. Retrieved December 25, 2026.
13. ["ImporterMesh.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/ImporterMesh.xml). *Godot Engine class reference* (4.7.1). Retrieved December 25, 2026.
14. ["ProjectSettings.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/ProjectSettings.xml). *Godot Engine class reference* (4.7.1). Retrieved December 25, 2026.
15. ["README"](https://github.com/zeux/meshoptimizer). *meshoptimizer*. GitHub. Retrieved December 25, 2026.
16. ["importer_mesh.cpp"](https://github.com/godotengine/godot/blob/4.7.1-stable/scene/resources/3d/importer_mesh.cpp). *Godot Engine source code* (4.7.1). Retrieved December 25, 2026.
17. ["Thread-safe APIs"](https://docs.godotengine.org/en/stable/tutorials/performance/thread_safe_apis.html). *Godot Engine documentation*. Read from its source in the godot-docs repository, branch 4.7. Retrieved December 25, 2026.
18. ["ConcavePolygonShape3D.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/ConcavePolygonShape3D.xml). *Godot Engine class reference* (4.7.1). Retrieved December 25, 2026.
19. ["MeshInstance3D.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/MeshInstance3D.xml). *Godot Engine class reference* (4.7.1). Retrieved December 25, 2026.

*Categories: Computer graphics | Game engines | Procedural generation*
