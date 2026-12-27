# Changing terrain while a game runs

---

In game development, **changing terrain while a game runs** means that craters, tunnels, landslides or collapsing floors alter the ground during play and not only in the editor. Ground is usually stored as a height map, a grid with one height for each point, and several copies of that grid exist at once: one for the program, one for the graphics card and one for the physics engine.

A change therefore has several steps, and each copy that is forgotten gives a fault of its own. The cost depends less on the size of the crater than on the size of the piece that each system sends or builds again. Some games also limit where, how deep or how long the ground may change, and some collapses need no change of the terrain at all, because the hole was there from the start under a lid.

**Contents**

- 1 Copies of the ground
- 2 Unity
- 3 Terrain3D for Godot
  - 3.1 The picture
  - 3.2 The collision
  - 3.3 Holes
- 4 Physics engines
- 5 Limits in games
- 6 Lids over holes
- 7 See also
- 8 References

## Copies of the ground

A program that lowers one point of the ground has to bring at least three things up to date. The first is the stored grid. The second is the texture from which the graphics card draws the mesh, together with the bounding boxes that decide what is drawn. The third is the collision shape. Data that was derived from the ground comes on top: normals, baked shadows, positions of plants and rocks, paths for characters and the water level.

If only the picture changes, a character stands on air over a crater. If only the collision changes, it sinks into ground that still looks whole.

## Unity

Unity's `TerrainData` has two functions for this. `SetHeights` writes the heights and works out all levels of detail and plants again at each call, which can be slow.[1] `SetHeightsDelayLOD` writes them but leaves out the levels of detail and the plants, so the terrain may for a while be drawn with more triangles than it needs. Unity describes it as fast enough for interactive editing. When the change is over, for example when a player lets go of the button, a call to `SyncHeightmap` does the rest.[2]

## Terrain3D for Godot

Terrain3D is an add-on that draws large terrains in the Godot engine. It splits the ground into square regions, and each region has a height map, a control map and a color map. The facts below are for version 1.1.0.

### The picture

`set_height` changes one point of the stored map, and the picture stays the same until `update_maps` is called. Without arguments, that function builds all three kinds of map again for all regions.[3] In the source code, the old texture array is freed, and a new one is made from every region.[4] The class reference recommends another way for frequent changes. The program sets the `edited` flag of the region, calls `update_maps` with the kind of map and with `all_regions` off, and then clears the flag.[3] Only the marked regions are then sent.[4]

The flag has to be set by hand. `set_height` sets another flag, `modified`, which marks the region to be saved to disk.[5] As long as no region was added or removed, a call with `all_regions` off and no `edited` flag therefore changes nothing on the screen.[4]

The smallest piece that is sent is still a whole region. Godot's function for this replaces one full layer of the texture and refuses an image of another size.[6] A height map stores four bytes for each point, so a region of 512 by 512 points is about one megabyte, and one of 1,024 by 1,024 is about four.[5] The amount is the same for a footprint and for a landslide, and several changes in one region cost one upload if they are sent together. The color map can have smaller copies of itself for the distance, called [[mipmaps|Background/Mipmaps and texture seams]], and `update_maps` makes these again only when its third argument asks for it.[3]

### The collision

By default, Terrain3D keeps collision shapes only around the camera, in squares of 16 points within a radius of 64, and they move along with it.[7] The project can also choose another target than the camera. The update runs in each physics step, but it returns at once while the target stays in the same square of this grid. When the target moves on, shapes that are still inside the radius are kept as they were. A crater near the character thus appears in the picture and not in the physics, until its shape has left the radius and is made again.[8]

The method `update` of the collision object takes a second argument, `rebuild`, that makes all shapes in the radius again. The class reference calls this "very fast" and says that it can run 60 times a second "for little cost", without giving a measurement. In the other mode, one shape covers each region, and the reference warns that a full update can be slow.[7]

### Holes

A point of the control map can be marked as a hole. The collision code then stores a NaN, the floating-point value for "not a number", for that point.[8] Godot's Jolt module passes it on as a point without collision, and every triangle that touches the point drops out, up to six around one point.[9] The gap in the collision therefore reaches one step beyond the marked points. Terrain3D's own shader reads the same mark and throws away the vertex, so near the camera the picture and the physics agree.[10] In a project whose own shader ignores the mark, the hole exists only for the physics.

## Physics engines

The Jolt physics engine can change a part of a height field in place. Its function `SetHeights` works on whole blocks, needs heights inside the range that the shape can store, and loses a little precision at the border of the block. It must not run while other threads ask the shape for collisions.[11]

Godot's Jolt module does not use it. When new heights arrive, the module throws the old shape away and builds a new one, and the body that owns it gets a new combined shape. The code that builds a shape goes through all of its points, so a small square is less work than one that covers a region.[9]

## Limits in games

*PUBG: Battlegrounds* added ground that can be destroyed on one of its maps, Rondo, in 2024. Grenades, mortars, explosive charges, exploding vehicles and a pickaxe dig into it. The holes are at most 1.3 meters (4 ft) deep, and ground made of rock, stone or concrete stays whole.[12]

*No Man's Sky* lets players dig into the ground of its planets. Players who came back to a planet often found that it had forgotten such changes. An update of November 2019 protected the edits inside a player's base from this and added a way to undo them.[13] Its notes also mention that a base has a limited number of terrain edits, and that some bases had run out too early because protected edits were spent on things that needed no protection.[14]

## Lids over holes

A floor that breaks under a character does not have to change the ground. The pit or the shaft can be part of the world from the start, covered by a separate object that looks like the ground around it. When the floor breaks, the object goes away or falls in pieces. Nothing has to be sent again, the shape below has been checked with the rest of the world, and the same [[seed|Background/Seeded randomness]] still gives the same terrain. The price is that every place where the floor can break is fixed in advance.

The lid needs an edge that hides the seam, and a sign that it is weak. [[Telegraphing hazards|Background/Telegraphing hazards]] covers such warnings.

## See also

- [[Height queries on terrain|Background/Height queries on terrain]]
- [[Geometry clipmaps|Background/Geometry clipmaps]]
- [[Jolt Physics in Godot|Background/Jolt Physics in Godot]]
- [[Terrain erosion|Background/Terrain erosion]]
- [[Loading worlds in the background|Background/Loading worlds in the background]]

## References

1. ["TerrainData.SetHeights"](https://docs.unity.com/en-us/engine/6000.7/script-reference/unityengine/terraindata/setheights). *Unity Scripting Reference*. Retrieved December 26, 2026.
2. ["TerrainData.SetHeightsDelayLOD"](https://docs.unity.com/en-us/engine/6000.7/script-reference/unityengine/terraindata/setheightsdelaylod). *Unity Scripting Reference*. Retrieved December 26, 2026.
3. ["Terrain3DData.xml"](https://github.com/TokisanGames/Terrain3D/blob/v1.1.0-stable/doc/doc_classes/Terrain3DData.xml). *Terrain3D* class reference (1.1.0). GitHub. Retrieved December 26, 2026.
4. ["terrain_3d_data.cpp"](https://github.com/TokisanGames/Terrain3D/blob/v1.1.0-stable/src/terrain_3d_data.cpp) and ["generated_texture.cpp"](https://github.com/TokisanGames/Terrain3D/blob/v1.1.0-stable/src/generated_texture.cpp). *Terrain3D* source (1.1.0). GitHub. Retrieved December 26, 2026.
5. ["Terrain3DRegion.xml"](https://github.com/TokisanGames/Terrain3D/blob/v1.1.0-stable/doc/doc_classes/Terrain3DRegion.xml). *Terrain3D* class reference (1.1.0). GitHub. Retrieved December 26, 2026.
6. ["texture_storage.cpp"](https://github.com/godotengine/godot/blob/4.7.1-stable/servers/rendering/renderer_rd/storage_rd/texture_storage.cpp). *Godot* source (4.7.1-stable). GitHub. Retrieved December 26, 2026.
7. ["Terrain3DCollision.xml"](https://github.com/TokisanGames/Terrain3D/blob/v1.1.0-stable/doc/doc_classes/Terrain3DCollision.xml). *Terrain3D* class reference (1.1.0). GitHub. Retrieved December 26, 2026.
8. ["terrain_3d_collision.cpp"](https://github.com/TokisanGames/Terrain3D/blob/v1.1.0-stable/src/terrain_3d_collision.cpp) and ["terrain_3d.cpp"](https://github.com/TokisanGames/Terrain3D/blob/v1.1.0-stable/src/terrain_3d.cpp). *Terrain3D* source (1.1.0). GitHub. Retrieved December 26, 2026.
9. ["jolt_height_map_shape_3d.cpp"](https://github.com/godotengine/godot/blob/4.7.1-stable/modules/jolt_physics/shapes/jolt_height_map_shape_3d.cpp) and ["jolt_shaped_object_3d.cpp"](https://github.com/godotengine/godot/blob/4.7.1-stable/modules/jolt_physics/objects/jolt_shaped_object_3d.cpp). *Godot* source (4.7.1-stable). GitHub. Retrieved December 26, 2026.
10. ["main.glsl"](https://github.com/TokisanGames/Terrain3D/blob/v1.1.0-stable/src/shaders/main.glsl). *Terrain3D* source (1.1.0). GitHub. Retrieved December 26, 2026.
11. ["HeightFieldShape.h"](https://github.com/godotengine/godot/blob/4.7.1-stable/thirdparty/jolt_physics/Jolt/Physics/Collision/Shape/HeightFieldShape.h). *Jolt Physics* source, as bundled with Godot 4.7.1-stable. GitHub. Retrieved December 26, 2026.
12. ["Patch Notes - Update 29.1"](https://pubg.com/en/news/7172). *PUBG: Battlegrounds*. Krafton. April 8, 2024. Retrieved December 26, 2026.
13. Livingston, Christopher (November 27, 2019). ["No Man's Sky update will let players increase ship inventory and permanently edit terrain"](https://pcgamer.com/no-mans-sky-synthesis-update). *PC Gamer*. Retrieved December 26, 2026.
14. Tuffcub (November 29, 2019). ["No Man's Sky Synthesis Patch 2.22 notes are here"](https://www.thesixthaxis.com/2019/11/29/no-mans-sky-synthesis-patch-2-22-notes-pc-222-xb1-ps4-release/). *TheSixthAxis*. Retrieved December 26, 2026.
