# Shadow maps

---

A **shadow map** is a picture of the depth of a scene as seen from a light, and real-time 3D graphics use it to decide which points lie in shadow. The scene is drawn twice. The first pass stores, for each small square of the picture, the distance from the light to the nearest surface. The second pass draws the scene for the viewer and compares each visible point with the stored distance. If something else was nearer to the light, the point is in shadow.

The method works with any shape that can be drawn, but the picture has a limited number of squares, called texels, and a limited precision of depth. Most faults of game shadows follow from these two limits: blocky or saw-toothed edges, speckles on lit surfaces, shadows that float away from their objects, and edges that crawl as the camera moves. For the sun, engines split the view into zones by distance and give each zone its own map. Beyond the last zone, a game needs another method or no shadow at all.

**Contents**

- 1 History
- 2 Principle
- 3 Faults
  - 3.1 Saw-toothed edges
  - 3.2 Acne
  - 3.3 Detached shadows
  - 3.4 Crawling edges
- 4 Cascades
- 5 Soft edges
- 6 Cost
- 7 Settings in Godot
- 8 Shadows of distant terrain
- 9 See also
- 10 References

## History

Lance Williams described the method in 1978, in the paper "Casting Curved Shadows on Curved Surfaces". Earlier methods handled only flat polygons, while his worked wherever visible surfaces could be computed. It cost about twice as much as the same picture without shadows. The paper already looked at the errors that come from limited steps of space and depth, and at surfaces that wrongly shade themselves.[1]

## Principle

The first pass draws the geometry into a depth buffer from the position of the light. In the second pass, the position of each visible point is transformed into the view of the light, and its depth is compared with the stored value.[2] A sun is so far away that its rays are treated as parallel, so its map is drawn without perspective, over a box that covers the part of the scene in view.[3]

The size of a texel on the ground follows from the size of that box. A map of 1,024 texels over 20 meters (66 ft) gives texels of about 2 centimeters (0.8 in), while the same map over 200 meters (660 ft) gives 20 centimeters (8 in). A small character close to the camera shows such steps clearly.

## Faults

### Saw-toothed edges

Points near the viewer cover many screen pixels, and several of them can fall into the same texel. The edge of the shadow then shows the squares of the map as steps. This is called perspective aliasing, and it depends only on the distance.[2][4] A second kind, projective aliasing, appears where the light only grazes a surface. One texel is then stretched over a long strip of ground, and the shadow edge becomes a row of teeth.[2] It depends on the shape and angle of each surface, so it cannot be cured by a better split of the view alone. A review of the methods calls for costly analysis of the scene in each frame to reduce it.[4]

Low sun over rolling ground gives this second kind on nearly every slope that faces away from the light. A larger map, a shorter shadow distance or softer edges make the teeth smaller.

### Acne

A texel stores one depth for an area, but a sloped surface has a range of depths inside it. Parts of the surface then seem to lie behind the stored depth and shade themselves. The result is a pattern of speckles or stripes, called shadow acne.[2]

The usual remedy is a bias, a small offset added to the depth before the comparison. Steep surfaces need more of it than surfaces that face the light, so graphics cards can scale the bias with the slope.[2] Another kind, normal bias, moves the point that is looked up along the direction of the surface.[5]

### Detached shadows

Too much bias moves the shadow away from the object that casts it, so that the object seems to float. The fault is named peter panning, after the character whose shadow came off.[2] Thin objects suffer most, because the offset can be as large as their thickness. Microsoft's guide advises giving a thin wall a back side even where nobody can see it, so that there is more depth between the two faces.[2]

Drawing only the back faces into the map hides acne on the lit side. It also tends to cause detached shadows and gaps at the foot of walls.[2]

### Crawling edges

When the camera moves, the box of the map moves too. If it moves by part of a texel, each edge falls into different texels in every frame, and the edges shimmer. The remedy is to move the box only in whole texels, and to keep its size the same.[2] A box that is fitted tightly to the view grows and shrinks as the camera turns, so a fixed size wastes some detail in exchange for steady edges.[3]

Godot does both. Its 4.7.1 source fits a sphere around each zone, whose size does not change when the camera turns, and snaps the edges of the box to steps of two texels. A comment in the code says that this keeps the jagged edges from moving, at the cost of some wasted resolution.[6] The steps still move if the light itself turns, as with a sun that crosses the sky.

## Cascades

The common answer to perspective aliasing is to cut the view into zones by distance, each with a map of its own. These are called cascaded or parallel-split shadow maps. The near zone is small and gets fine texels, and the far zones cover more ground with the same number.[3][4]

Even splits waste detail in the distance, and splits that follow the logarithm of the distance make the near zones too small to hold much. Fan Zhang, Hanqiu Sun and Oskari Nyman describe a mix of the two, with equal weights as the default.[4] Microsoft's guide advises against new split distances in each frame, because the edges then shimmer.[3]

A line can show on the ground where two zones meet, because the size of the texels changes there. A blend over a narrow band hides it, and the points inside the band read both maps.[3]

## Soft edges

A plain comparison gives yes or no. Percentage-closer filtering compares several neighboring texels and uses the share that passes, so the edge becomes a gradient.[3] The filter also hides steps, but it needs more reads for each pixel, and wide filters need more bias.[3] In real sunlight, a shadow is sharp at the foot of an object and softer farther away. Filters that copy this effect cost much more, above all for a sun.[7]

## Cost

The shadow pass draws the scene again, once for each zone. In Godot, an object that reaches into all four zones is drawn five times in total.[7] The cost therefore grows with the number of objects and triangles inside the shadow distance, on top of the reads for each lit pixel. A shorter distance helps twice, since it takes objects out of the pass and makes the texels smaller.[7]

Objects can be left out of the pass one by one. Grass, pebbles and flat ground often cast shadows that nobody would miss. The [[Terrain3D|Background/Geometry clipmaps]] add-on, for example, lists shadows from the terrain as a setting that can improve speed a lot when it is off.[8]

## Settings in Godot

*Defaults for a DirectionalLight3D in Godot 4.7.1.[5][9][10]*

| Setting | Default | Effect of a higher value |
|---|---|---|
| directional_shadow_max_distance | 100 m | Shadows reach farther; coarser and slower |
| directional_shadow_mode | 4 splits | More zones; more draw calls |
| directional_shadow/size | 4096; 2048 on mobile devices | Sharper; slower |
| shadow_bias | 0.1 | Less acne; more detached shadows |
| shadow_normal_bias | 2.0 | Less acne; thinner shadows |

Godot's documentation suggests raising the normal bias before the plain bias, because it detaches shadows less. It also says that a larger map can cure any bias fault, at a cost in speed.[7] The option `directional_shadow_blend_splits` blends the zones, with a loss of detail and a moderate cost.[9]

If a shadow is missing only for a large object made of few triangles, the cause may be the pancake size. This setting moves the start of the light's view closer to gain depth precision, and it can cut into large objects near its edge.[7][9] The project uses 16-bit depth by default, which is faster and can add acne.[10]

The size with the ending `.mobile` in the project settings applies to mobile devices.[10] A desktop game that uses the Mobile renderer keeps the desktop size unless the project sets it.

## Shadows of distant terrain

A mountain can throw a shadow for kilometers, far beyond the reach of cascades. When the sun does not move, the answer can be worked out in advance from the height map. For each place, a program follows the ray toward the sun and checks whether the ground rises above it.

Matthäus Chajdas and colleagues used a version of this for a moving sun in 2015. They separate near shadows, which they trace while the program runs, from far shadows, which they compute in advance. The stored data for a whole day takes about three bits for each point of the height map.[11] A game that joins two such methods needs a blend between them, for the same reason as two cascades do: the edges of the near map and the far map do not have the same sharpness.

## See also

- [[Depth testing and overdraw|Background/Depth testing and overdraw]]
- [[Godot's Mobile renderer and draw calls|Background/Godot's Mobile renderer and draw calls]]
- [[Integrated laptop GPUs|Background/Integrated laptop GPUs]]
- [[Light shafts and volumetric light|Background/Light shafts and volumetric light]]

## References

1. ["Casting Curved Shadows on Curved Surfaces"](https://history.siggraph.org/?p=120268). *ACM SIGGRAPH History Archives*. Retrieved December 25, 2026. Abstract of a paper by Lance Williams, SIGGRAPH 1978.
2. ["Common Techniques to Improve Shadow Depth Maps"](https://learn.microsoft.com/en-us/windows/win32/dxtecharts/common-techniques-to-improve-shadow-depth-maps). *Microsoft Learn*. August 31, 2020. Retrieved December 25, 2026.
3. ["Cascaded Shadow Maps"](https://learn.microsoft.com/en-us/windows/win32/dxtecharts/cascaded-shadow-maps). *Microsoft Learn*. April 1, 2021. Retrieved December 25, 2026.
4. Zhang, Fan; Sun, Hanqiu; Nyman, Oskari (2007). ["Parallel-Split Shadow Maps on Programmable GPUs"](https://developer.nvidia.com/gpugems/gpugems3/part-ii-light-and-shadows/chapter-10-parallel-split-shadow-maps-programmable-gpus). *GPU Gems 3*. NVIDIA. Retrieved December 25, 2026.
5. ["Light3D.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/Light3D.xml). *Godot Engine class reference* (4.7.1). Retrieved December 25, 2026.
6. ["renderer_scene_cull.cpp"](https://github.com/godotengine/godot/blob/4.7.1-stable/servers/rendering/renderer_scene_cull.cpp). *Godot Engine source code* (4.7.1). Retrieved December 25, 2026.
7. ["3D lights and shadows"](https://docs.godotengine.org/en/stable/tutorials/3d/lights_and_shadows.html). *Godot Engine documentation*. Read from its source in the godot-docs repository, branch 4.7. Retrieved December 25, 2026.
8. ["Performance"](https://github.com/TokisanGames/Terrain3D/blob/main/doc/docs/performance.md). *Terrain3D documentation*. Tokisan Games. Retrieved December 25, 2026.
9. ["DirectionalLight3D.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/DirectionalLight3D.xml). *Godot Engine class reference* (4.7.1). Retrieved December 25, 2026.
10. ["ProjectSettings.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/ProjectSettings.xml). *Godot Engine class reference* (4.7.1). Retrieved December 25, 2026.
11. Chajdas, Matthäus G.; Reichl, Florian; Dick, Christian; et al. (2015). ["High-Quality Shadows for Streaming Terrain Rendering"](https://cs.cit.tum.de/cg/research/publications/2015/high-quality-shadows-for-streaming-terrain-rendering). *Eurographics 2015 Short Papers*.

*Categories: Computer graphics | Real-time rendering | Shadows*
