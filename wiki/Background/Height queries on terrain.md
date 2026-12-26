# Height queries on terrain

---

In game development, a **height query on terrain** asks how high the ground is at one horizontal position. Games use the answer to place objects, to keep characters and cameras above the ground, and to decide whether something has fallen through the world.

A terrain stored as a height map has exact values only at the points of its grid. Between the points there are several answers. The nearest point, a smooth blend of four points and the two flat triangles that a physics engine or a graphics card uses can all give different heights at the same place. On gentle ground the differences are millimeters. On a steep or twisted square they can reach a large part of a meter, which is enough to put a small character inside the ground or to make a safety check report a fall that did not happen.

*Heights at the center of a square whose corners are 0, 0, 0 and 1 meter*

| Method | Height |
|---|---|
| Nearest point | 0 or 1 meter |
| Blend of four points | 0.25 meters |
| Triangles, split through the high corner | 0.5 meters |
| Triangles, split the other way | 0 meters |

**Contents**

- 1 Four answers for one place
  - 1.1 Nearest point
  - 1.2 Blend of four points
  - 1.3 Two triangles
- 2 Size of the difference
- 3 Physics engines
- 4 Terrain3D
- 5 Safe checks
- 6 Ground with caves
- 7 See also
- 8 References

## Four answers for one place

### Nearest point

The simplest query reads the grid point that is closest. The result jumps halfway between two points, so on a slope it is a staircase. A rule that compares such a value with a limit can switch on and off at each step of a character who walks along the slope, as described in [[Hysteresis|Background/Hysteresis]].

### Blend of four points

Bilinear interpolation blends the four corners of a square by their distance. The result is a bilinear patch, a curved surface that passes through all four corners. Alexander Reshetov of NVIDIA describes it as perhaps the simplest curved patch through four given points. It is doubly ruled, which means that it is made of straight lines in two directions.[1] The surface has no jumps, and no triangle mesh with one square per grid cell has exactly this shape unless the four corners lie in one plane.

### Two triangles

Graphics cards draw triangles, and physics engines usually test them. Each square is cut along one of its two diagonals. Four corners that do not lie in one plane give two different surfaces, one with a ridge along the cut and one with a valley. A renderer and a physics engine that choose different diagonals show and test different ground.

## Size of the difference

The difference depends on one number, the twist of the square: the sum of two opposite corners minus the sum of the other two. The two ways to cut the square differ most at its center, where one gives the average of the first pair of corners and the other gives the average of the second pair. The gap is half of the twist. The bilinear value at the center is the average of all four corners, so it lies in the middle, a quarter of the twist away from each.

A flat slope has no twist, however steep it is. Large values appear on curved banks, on ridges that cross the grid at an angle, and next to cuts such as river beds. If a square of one meter has corners at 0 and 4 meters on one diagonal and two corners at 1 meter on the other, the twist is 2 meters. The two cuts then differ by 1 meter at the center, and the blend is half a meter from each.

## Physics engines

NVIDIA's PhysX stores a height field as samples in a regular grid. Each height is a signed 16-bit integer that is multiplied by a scale, and a flag in each sample chooses the diagonal of its square.[2] The guide also warns that the surface has no thickness, so fast objects can pass through it unless continuous collision detection is on.[2]

The Jolt engine cuts every square in the same direction. It compresses the heights in blocks and stores each one relative to the lowest and highest value of its block, with a number of bits that can be set from 1 to 16. The header file notes that heights read back from the shape differ slightly from the ones that were put in.[3] Godot's Jolt module mirrors the grid so that its triangles match those of Godot's own physics engine.[4] A program that needs the exact height of the collision surface has to use the same diagonal, or ask the physics engine with a ray.

## Terrain3D

The Terrain3D add-on for Godot shows how many answers one library can have. In version 1.1.0, `get_height` returns the value that is stored in the height map at the position, and its description says that this may not be the apparent ground level. It does not blend between points. It rounds the position down to a grid point, which is one corner of the square and not always the nearest one.[5] `get_surface_height` returns the rendered height. It takes the settings of the world background into account and blends the four points around the position, unless the position is very close to a point.[5] The general guide of the same version still describes `get_height` as a function that interpolates.[6] It did so in version 1.0.1, where it also returned NaN, the value for "not a number", in a hole.[7] Code that was written for the older version can therefore get steps after an update.

The collision matches the picture only near the camera. The collision code gives the grid to Godot's height map shape, turned so that its triangles match the mesh.[8] In the finest ring around the camera, the mesh cuts every square in the same direction. The rings farther out use diagonals that alternate from one square to the next.[9] They are also coarser than the collision, as [[Geometry clipmaps|Background/Geometry clipmaps]] explains.

## Safe checks

A check that must never fail in one direction can use a bound instead of an exact height. No version of the surface is above the highest of the four corners, and none is below the lowest corner. For a tighter bound, the lower or the higher of the two cuts at the position is enough. A test for falling through the ground should use the lower bound, because a character who stands on the collision surface can be well below the blended height. A camera that must stay outside should use the higher one. On a steep wall the highest corner of a square can be meters above the real ground beside it, so a camera held above that corner is pushed far away. The height of the triangles near the camera gives a better limit there.

The direction of the error matters as much as its size. On a slope of 60 degrees, a point that is 0.2 meters above the ground when measured straight up is only 0.1 meters from it when measured at a right angle to the surface. Distances for spheres and capsules need the second value, which is about the vertical gap times the cosine of the slope angle.

## Ground with caves

A height map has one height for each position, so it cannot say anything about a cave below it. A rule such as "less than 0.3 meters above the ground" is also true for everything far under the ground, and obstacles on the surface can then act on a character in a tunnel. Such a rule needs a limit on both sides. Lists that remember which grid squares are in use, for water or for props, have the same weakness: with caves, a square needs a height range as well, or two things on different floors shut each other out.

A cave mouth needs a hole in the height map. Godot's height map shape takes a height of NaN as a hole.[4] Terrain3D marks holes in a separate control map, and `get_surface_height` returns NaN there. In version 1.1.0, `get_height` does not look at the control map, so it still returns a stored height in a hole.[5] In Godot, every comparison with NaN is false, except for the test "not equal", which is always true.[10] A test written as "if the point is below the ground, move it up" therefore does nothing where the height is NaN, while the test "if the point is not above the ground" acts on every point there.

## See also

- [[Jolt Physics in Godot|Background/Jolt Physics in Godot]]
- [[Cheap physics in a large 3D world|Background/Cheap physics in a large 3D world]]
- [[Changing terrain while a game runs|Background/Changing terrain while a game runs]]
- [[Cracks and seams in generated meshes|Background/Cracks and seams in generated meshes]]
- [[Third-person cameras|Background/Third-person cameras]]
- [[Geometry clipmaps|Background/Geometry clipmaps]]

## References

1. Reshetov, Alexander (2019). ["Cool Patches: A Geometric Approach to Ray/Bilinear Patch Intersections"](https://research.nvidia.com/sites/default/files/pubs/2019-03_Cool-Patches%3A-A/Chapter_08.pdf). *Ray Tracing Gems*. NVIDIA. Retrieved December 26, 2026.
2. ["Geometry"](https://nvidia-omniverse.github.io/PhysX/physx/5.4.1/docs/Geometry.html). *PhysX documentation* (5.4.1). NVIDIA. Retrieved December 26, 2026.
3. ["HeightFieldShape.h"](https://github.com/jrouwe/JoltPhysics/blob/master/Jolt/Physics/Collision/Shape/HeightFieldShape.h) and ["HeightFieldShape.cpp"](https://github.com/jrouwe/JoltPhysics/blob/master/Jolt/Physics/Collision/Shape/HeightFieldShape.cpp). *Jolt Physics* source. GitHub. Retrieved December 26, 2026.
4. ["jolt_height_map_shape_3d.cpp"](https://github.com/godotengine/godot/blob/4.7.1-stable/modules/jolt_physics/shapes/jolt_height_map_shape_3d.cpp). *Godot* source (4.7.1-stable). GitHub. Retrieved December 26, 2026.
5. ["Terrain3DData.xml"](https://github.com/TokisanGames/Terrain3D/blob/v1.1.0-stable/doc/doc_classes/Terrain3DData.xml), ["terrain_3d_data.cpp"](https://github.com/TokisanGames/Terrain3D/blob/v1.1.0-stable/src/terrain_3d_data.cpp) and ["terrain_3d_data.h"](https://github.com/TokisanGames/Terrain3D/blob/v1.1.0-stable/src/terrain_3d_data.h). *Terrain3D* source (1.1.0). GitHub. Retrieved December 26, 2026.
6. ["Collision"](https://github.com/TokisanGames/Terrain3D/blob/v1.1.0-stable/doc/docs/collision.md). *Terrain3D documentation* (1.1.0). GitHub. Retrieved December 26, 2026.
7. ["terrain_3d_data.cpp"](https://github.com/TokisanGames/Terrain3D/blob/v1.0.1-stable/src/terrain_3d_data.cpp). *Terrain3D* source (1.0.1). GitHub. Retrieved December 26, 2026.
8. ["terrain_3d_collision.cpp"](https://github.com/TokisanGames/Terrain3D/blob/v1.1.0-stable/src/terrain_3d_collision.cpp). *Terrain3D* source (1.1.0). GitHub. Retrieved December 26, 2026.
9. ["terrain_3d_mesher.cpp"](https://github.com/TokisanGames/Terrain3D/blob/v1.1.0-stable/src/terrain_3d_mesher.cpp). *Terrain3D* source (1.1.0). GitHub. Retrieved December 26, 2026.
10. ["@GDScript.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/modules/gdscript/doc_classes/@GDScript.xml). *Godot* class reference source (4.7.1-stable). GitHub. Retrieved December 26, 2026.
