# Changing terrain while a game runs

---

In game development, **changing terrain while a game runs** means that craters, tunnels, landslides or collapsing floors alter the ground during play and not only in the editor. Ground is usually stored as a height map, a grid with one height for each point, and several copies of that grid exist at once: one for the program, one for the graphics card and one for the physics engine.

A change therefore has several steps, and each copy that is forgotten gives a fault of its own. The cost depends less on the size of the crater than on the size of the piece that each system sends or builds again. Many games also limit where, how deep or how long the ground may change, and some collapses need no change of the terrain at all, because the hole was there from the start under a lid.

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

Unity's `TerrainData` has two functions for this. `SetHeights` writes the heights and brings everything up to date. `SetHeightsDelayLOD` writes them but leaves out the levels of detail and the plants, so the terrain may for a while be drawn with more triangles than it needs. Unity describes it as fast enough for interactive editing. When the change is over, for example when a player lets go of the button, a call to `SyncHeightmap` does the rest.[1] The pattern is a cheap write in each frame and one expensive cleanup at the end.

## Terrain3D for Godot

Terrain3D is an add-on that draws large terrains in the Godot engine. It splits the ground into square regions, and each region has a height map, a control map and a color map. The facts below are for version 1.1.0.

### The picture

`set_height` changes one point of the stored map, and the picture stays the same until `update_maps` is called.[2] Without arguments, that function builds all three kinds of map again for all regions.[2] The source code shows what this means: the old texture array is freed, and a new one is made from every region.[3] The class reference recommends another way for frequent changes. The program sets the `edited` flag of the region, calls `update_maps` with the kind of map and with `all_regions` off, and then clears the flag.[2] Only the marked regions are then sent.[3]

The flag has to be set by hand. `set_height` sets another flag, `modified`, which only decides whether the region is saved to disk.[3] A call with `all_regions` off and no `edited` flag therefore changes nothing on the screen.

The smallest piece that is sent is still a whole region. Godot's function for this replaces one full layer of the texture and refuses an image of another size.[4] A region of 512 by 512 points with four bytes each is one megabyte, and one of 1,024 by 1,024 is four. The size is the same for a footprint and for a landslide, so it pays to collect the changes of a moment and to send them together. The color map can have smaller copies of itself for the distance, called [[mipmaps|Background/Mipmaps and texture seams]], and these are made again only when the third argument asks for it.[2]

### The collision

By default, Terrain3D keeps collision shapes only near the camera or another chosen target, in squares of 16 points within a radius of 64.[5] They move along as the target moves. The update runs in each physics step, but it returns at once while the target stays in the same square of this grid.[6] A crater under a character who stands still thus appears in the picture and not in the physics.

The method `update` of the collision object takes a second argument, `rebuild`, that makes all shapes in the radius again. The class reference calls this "very fast" and says that it can run 60 times a second "for little cost".[5] No measurement comes with that statement. In the other mode, one shape covers each region, and the reference warns that a full update can be slow.[5]

### Holes

A point of the control map can be marked as a hole. The collision code then stores a NaN, the floating-point value for "not a number", for that point.[6] Godot's Jolt module leaves out every triangle that touches such a point, up to six around one point.[7] The hole in the collision is therefore always one step wider than the marked points. Terrain3D's own shader hides the marked points. A project with a shader of its own that cuts the ground in another way has to change that data too, or the hole exists only for the physics.

## Physics engines

The Jolt physics engine can change a part of a height field in place. Its function `SetHeights` works on whole blocks, needs heights inside the range that the shape can store, and loses a little precision at the border of the block. It must not run while other threads ask the shape for collisions.[8]

Godot's Jolt module does not use it. When new heights arrive, the module throws the old shape away and builds a new one, and the body that owns it gets a new combined shape.[7] The cost follows the number of points in the shape, so many small squares near the player are cheaper to change than one square that covers a region.

## Limits in games

*PUBG: Battlegrounds* added ground that can be destroyed on one of its maps in 2024. Grenades, mortars, explosive charges, exploding vehicles and a pickaxe dig into it. The holes are at most 1.3 meters (4 ft) deep, and ground made of rock, stone or concrete stays whole.[9] The material tells a player in advance where digging works, and the depth keeps the hole within what the rest of the map can bear.

*No Man's Sky* lets players dig through whole planets. For years the planets seemed to forget such changes after the player had left. An update of 2019 protected the edits inside a player's base from this and added a way to undo them.[10] Its notes also mention that a base has a budget of protected edits, and that things which needed no protection had used it up.[11]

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

1. ["TerrainData.SetHeightsDelayLOD"](https://docs.unity.com/en-us/engine/6000.7/script-reference/unityengine/terraindata/setheightsdelaylod). *Unity Scripting Reference*. Retrieved December 26, 2026.
2. ["Terrain3DData.xml"](https://github.com/TokisanGames/Terrain3D/blob/v1.1.0-stable/doc/doc_classes/Terrain3DData.xml). *Terrain3D* class reference (1.1.0). GitHub. Retrieved December 26, 2026.
3. ["terrain_3d_data.cpp"](https://github.com/TokisanGames/Terrain3D/blob/v1.1.0-stable/src/terrain_3d_data.cpp) and ["generated_texture.cpp"](https://github.com/TokisanGames/Terrain3D/blob/v1.1.0-stable/src/generated_texture.cpp). *Terrain3D* source (1.1.0). GitHub. Retrieved December 26, 2026.
4. ["texture_storage.cpp"](https://github.com/godotengine/godot/blob/4.7.1-stable/servers/rendering/renderer_rd/storage_rd/texture_storage.cpp). *Godot* source (4.7.1-stable). GitHub. Retrieved December 26, 2026.
5. ["Terrain3DCollision.xml"](https://github.com/TokisanGames/Terrain3D/blob/v1.1.0-stable/doc/doc_classes/Terrain3DCollision.xml). *Terrain3D* class reference (1.1.0). GitHub. Retrieved December 26, 2026.
6. ["terrain_3d_collision.cpp"](https://github.com/TokisanGames/Terrain3D/blob/v1.1.0-stable/src/terrain_3d_collision.cpp) and ["terrain_3d.cpp"](https://github.com/TokisanGames/Terrain3D/blob/v1.1.0-stable/src/terrain_3d.cpp). *Terrain3D* source (1.1.0). GitHub. Retrieved December 26, 2026.
7. ["jolt_height_map_shape_3d.cpp"](https://github.com/godotengine/godot/blob/4.7.1-stable/modules/jolt_physics/shapes/jolt_height_map_shape_3d.cpp) and ["jolt_shaped_object_3d.cpp"](https://github.com/godotengine/godot/blob/4.7.1-stable/modules/jolt_physics/objects/jolt_shaped_object_3d.cpp). *Godot* source (4.7.1-stable). GitHub. Retrieved December 26, 2026.
8. ["HeightFieldShape.h"](https://github.com/jrouwe/JoltPhysics/blob/master/Jolt/Physics/Collision/Shape/HeightFieldShape.h). *Jolt Physics* source. GitHub. Retrieved December 26, 2026.
9. ["Patch Notes - Update 29.1"](https://pubg.com/en/news/7172). *PUBG: Battlegrounds*. Krafton. Retrieved December 26, 2026.
10. ["No Man's Sky update will let players increase ship inventory and permanently edit terrain"](https://pcgamer.com/no-mans-sky-synthesis-update). *PC Gamer*. Retrieved December 26, 2026.
11. ["No Man's Sky Synthesis Patch 2.22 notes are here"](https://www.thesixthaxis.com/2019/11/29/no-mans-sky-synthesis-patch-2-22-notes-pc-222-xb1-ps4-release/). *TheSixthAxis*. November 29, 2019. Retrieved December 26, 2026.
