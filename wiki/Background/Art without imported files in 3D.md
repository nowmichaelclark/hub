# Art without imported files in 3D

---

In real-time 3D graphics, **art without imported files** is the practice of making all of a game's meshes, surface patterns and colors with program code, instead of loading models and images made in other tools. The code can build meshes from mathematical descriptions of shapes, such as signed distance functions, and turn them into triangles with methods such as marching cubes and surface nets. Shaders can compute surface patterns for each pixel from noise functions and distance fields, and simple low-poly shapes can carry their color at each vertex in place of a painted texture.

The methods go back to the noise function that Ken Perlin made in the early 1980s, which earned him an Academy Award in 1997. The demo group Farbrausch built the 96-kilobyte shooter .kkrieger from content made entirely in code, and Media Molecule's Dreams renders shapes built from edits that its renderer turns into signed distance fields. Art of this kind needs very little storage, but it moves the cost into the time spent generating content and into the shader work done for each pixel. On integrated graphics, which share system memory with the processor, engine and hardware guides describe both texture reads and heavy per-pixel shader work as costly.

| **Art without imported files in 3D** | |
|---|---|
| Field | Real-time 3D graphics |
| Shapes | Signed distance functions; density functions |
| Meshing | Marching cubes; surface nets |
| Surface patterns | Gradient noise; cellular noise; distance fields in shaders |
| Color without textures | Vertex colors |
| Early noise | Ken Perlin, first used 1983, published 1985 |
| Known examples | .kkrieger (96 kilobytes); Dreams (SIGGRAPH talk 2015) |
| Main costs | Generation time; per-pixel shader work |

**Contents**

- 1 Definition
- 2 History
- 3 Meshes from distance functions
  - 3.1 Distance functions
  - 3.2 Sphere tracing
  - 3.3 Meshing a distance field
- 4 Patterns in shaders
  - 4.1 Shaders as functions
  - 4.2 Noise
  - 4.3 Cellular patterns
  - 4.4 Textures generated at run time
- 5 Vertex colors and low-poly shapes
- 6 Cost on integrated graphics
- 7 See also
- 8 References

## Definition

Procedural art is made by an algorithm while the program runs. Fabian Giesen, one of the programmers of .kkrieger, said in 2005 that every part of that game was generated procedurally when it started, so that its data was in effect a large piece of software.[2] Ken Perlin calls his own work procedural texture, and his page shows an image of the New York University torch in which the flame, the background and the metal and marble handle are all textures made in this way, with no 3D models behind them.[1]

The approach covers three parts of the art. A shape can be a function that gives a value for every point in space, as in Ryan Geiss's terrain for NVIDIA's GPU Gems 3, where positive values are solid ground, negative values are air or water, and the surface lies where the value is zero.[3] A surface pattern can be a shader function that turns a position into a color.[4] A color can be stored at each vertex of a mesh, which the Godot engine can use as the base color of a material.[5]

## History

According to The Book of Shaders by Patricio Gonzalez Vivo and Jen Lowe, Perlin was asked in the early 1980s to make more realistic textures for the film Tron of 1982.[6] Perlin writes that he first used his noise function in 1983 and published it in 1985, and that in 2002 he changed its interpolation to remove discontinuities in its second derivative.[7] In 1997 the Academy of Motion Picture Arts and Sciences gave him a Technical Achievement Award for noise as a way to give surfaces made by computer a natural look.[1] He presented simplex noise, a form with a lower computing cost, at SIGGRAPH in 2001.[6] Steven Worley added a different basis, cellular noise, in 1996.[8]

In 1996 Hart described sphere tracing, a way to speed up ray tracing of implicit surfaces, and later work used it in pixel shaders on the GPU.[9] In the demoscene, where programs must fit size limits (see [[the demoscene and size-coding|Background/The demoscene and size-coding]]), Farbrausch built werkkzeug3, a 3D engine for procedural content. The group's .kkrieger, a first-person shooter of 96 kilobytes with graphics comparable to Doom 3, was built on it, and Farbrausch published the source code of its work from 2001 to 2011 on GitHub in 2012.[10] The beta of .kkrieger had to fit 96 kilobytes, and the team aimed to keep the later full version under 128 kilobytes.[2]

At SIGGRAPH 2015, Alex Evans of Media Molecule described the renderer of Dreams for the PlayStation 4. It runs almost entirely on the console's compute hardware and draws no triangles: it evaluates trees of constructive solid geometry (CSG) edits into high-resolution signed distance fields and makes dense point clouds at several resolutions from them.[11] Evans said that the team chose the final renderer for reasons of look as well as technique, after trying several methods that failed.[11]

## Meshes from distance functions

### Distance functions

The distance function of a surface gives, for each point, the shortest distance from that point to the surface.[9] In a signed distance function, the sign also tells whether the point is inside or outside. Conventions differ. Geiss's terrain function is positive inside solid ground,[3] while the example sphere of the Rust library fast-surface-nets is the distance from the center minus the radius, which is negative inside.[12]

The same idea works in two dimensions inside a shader. The Book of Shaders computes each pixel's distance from the center of the canvas and cuts it at a threshold with the `step` function to draw a circle, or with `smoothstep` to give the circle a soft edge.[13] Distances to several points can be joined with `min`, `max`, addition and multiplication to make other shapes, such as a rectangle with rounded corners, and once a shape has a distance formula, soft edges and repeated outlines are simple to add.[13] Dreams builds its shapes in 3D from trees of CSG edits, which the renderer turns into distance fields.[11]

### Sphere tracing

A shape that exists only as a distance function can be drawn without a mesh by marching a ray through space. In sphere tracing, the ray moves forward at each step by the distance value at its current point. Because no surface is closer than that distance, the step cannot pass through the surface, and the ray takes long steps through empty space and short steps near the surface.[9] The update is `p1 = p0 + dist(p0) * d`, where `p0` is the current point, `d` is the ray's direction of length one, and `dist` is the distance function.[9]

William Donnelly of the University of Waterloo used this method for displacement mapping in GPU Gems 2, with the distance values stored in a 3D texture of 256 by 256 by 16 texels.[9] His shader ran 16 steps for each pixel. On a GeForce FX 5950 Ultra it reached about 30 frames per second at 1024 by 768, and about 75 frames per second with the steps cut to eight.[9]

### Meshing a distance field

To draw a distance field with ordinary triangles, the field is sampled on a grid and a mesh is built where the sign changes. In marching cubes, the signs at the eight corners of a grid cell form an 8-bit number with 256 cases. Cases 0 and 255 give no triangles, a lookup table gives up to five triangles for each other case, and each vertex is placed by interpolating the values along a cell edge.[3] Geiss split his terrain into blocks of 32 by 32 by 32 cells, which need 33 by 33 by 33 corner values.[3] On a GeForce 8800, his first method built about 6.6 blocks per second and his third about 260; the third shares vertices between triangles and so makes about one fifth as many.[3]

[[Surface nets|Background/Surface nets]] place one vertex in each cell that the surface crosses, at the average of the points where the surface crosses the cell's edges.[12] The fast-surface-nets library meshes chunks of 16 by 16 by 16 cells, stored with one cell of padding on each side as 18 by 18 by 18 samples, and skips faces on the positive sides of each chunk so that neighboring chunks fit together.[12] It estimates normals from the derivatives of the distance field by central differences, and its documentation reports about 20 million triangles per second on one core of a 2.5 GHz Intel Core i7.[12]

The finished mesh then goes to the engine. Godot offers ArrayMesh, which is slightly faster but harder to use; SurfaceTool, which is easier and has helpers such as `generate_normals()`; and ImmediateMesh, which suits geometry that changes every frame. Its documentation recommends the first two for static geometry.[14]

## Patterns in shaders

### Shaders as functions

A fragment shader works as a function that takes a position and returns a color, and the GPU runs it for every pixel at the same time.[4] Each run cannot see the others or remember earlier results, so the code must work out each pixel from its position alone.[4] The work grows with the screen: The Book of Shaders gives 14,400,000 runs per second for a screen of 800 by 600 at 30 frames per second, and 311,040,000 for 2880 by 1800 at 60 frames per second.[4]

### Noise

Noise functions give smooth random variation that suits natural surfaces (see [[noise for terrain and placement|Background/Noise for terrain and placement]]). Value noise interpolates random numbers on a grid and can look blocky; Perlin's gradient noise of 1985 interpolates random directions instead, which reduces the blockiness.[6] Simplex noise needs fewer multiplications, has no directional artifacts and interpolates between N + 1 corners in N dimensions instead of 2^N, so 4 instead of 8 in three dimensions.[6] The Book of Shaders uses noise to draw wood grain, splatters and holes, and names granite, marble, magma and water as further targets.[6] Geiss's terrain adds several octaves of noise, each with half the amplitude and about twice the frequency of the one before, and he wrote that about nine octaves give both large mountains and fine detail.[3]

Perlin wrote in 2004 that a direct version of full noise in a pixel shader needs many instructions, so he looked for a close approximation with fewer.[7] Storing all the noise in a 3D texture would take much memory: a cube 72 units on a side, at three samples per unit, needs 10,218,313 samples. Perlin instead repeats a small volume of 8 by 8 by 8 units, which, stored as pairs of 16-bit values, takes 125,000 bytes, and hides the repeats with a second, low-frequency volume.[7] Once noise runs in the pixel shader, it can also bend the surface normal for bump mapping without any neighboring vertices: the shader estimates the gradient `dF` of the noise from small offsets and sets the normal to `normalize(N - dF)`, where `N` is the original normal.[7] To put patterns on terrain with no texture coordinates, Geiss used triplanar projection, which blends three flat projections along the x, y and z axes by the direction of the normal.[3]

### Cellular patterns

Worley's cellular noise gives each pixel its distance to the nearest of a set of scattered feature points.[8] To make it fast on the GPU, space is cut into tiles with one random point each, and each pixel checks only its own tile and the eight around it, which is nine points in two dimensions.[8] If the shader keeps the position of the nearest point as well as its distance, the result is a Voronoi diagram, in which each region is the set of pixels closest to one point.[8]

### Textures generated at run time

A middle way is to compute a texture once in code and then sample it like an ordinary image. Godot's NoiseTexture2D fills a texture from a noise resource such as FastNoiseLite, in background threads, at a default size of 512 by 512 pixels, and can also make a normal map from the noise.[15] This needs no image file, but the texture still takes memory, and its mipmaps, which reduce aliasing at a distance, add about 33 percent more.[15]

## Vertex colors and low-poly shapes

A mesh can carry a color at each vertex instead of a texture. In Godot's SurfaceTool, code sets the normal, texture coordinate and color, then calls `add_vertex()`, which takes the values set at that moment.[16] StandardMaterial3D ignores vertex colors by default, and its Use as Albedo option makes them the base color.[5] In a spatial shader the vertex color is the `COLOR` value, clamped to the range 0 to 1 with 8 bits for each channel; the documentation points to the `CUSTOM0` to `CUSTOM3` values for more precision.[17]

The faceted look of many low-poly models depends on normals. In an indexed surface, triangles share each vertex, which is generally faster but gives one normal and one color for each shared vertex, a problem when each face needs its own normal.[14] SurfaceTool makes smooth normals by default, makes flat normals for faces given their own smooth group with `add_smooth_group()`, and has `deindex()` to give each triangle its own vertices for colors or normals per face.[16]

Lighting can also be computed at the vertices. Godot's shader reference describes vertex lighting as lighting computed for each vertex instead of each pixel.[17] The material documentation says that this per-vertex shading can raise performance a great deal on low-end and mobile devices and can give a retro look.[5] The Force Vertex Shading project setting is on by default on mobile.[17] An unshaded material skips lighting and shows its base color directly, which Godot recommends where the highest performance is needed.[5]

## Cost on integrated graphics

[[Integrated GPUs|Background/Integrated laptop GPUs]] have no video memory of their own. AMD explains that they use part of system memory, the UMA frame buffer, whose size by default scales with the amount of installed memory, and that games not made for integrated graphics may show missing or low-resolution textures.[18] Godot's documentation calls texture reads expensive, especially several in one fragment, notes that they cost power, and recommends algorithms that need few of them.[19] Godot compresses imported 3D textures for video memory, mainly to reduce the bandwidth between memory and the GPU,[19] and Intel recommends the block compression formats BC1 to BC7 for larger textures on its Xe-LP graphics.[20]

Computed detail trades this memory traffic for shader work. Godot's documentation says that pixel shading costs have grown with screen resolution, since a 4K screen has 27 times the pixels of a 640 by 480 screen, and advises the simplest affordable shaders on mobile.[19] Intel notes that a texture read whose coordinates depend on an earlier read can slow the sampler, and that extended math operations cost more to issue than plain ones.[20] Donnelly's sphere tracing shader makes many dependent texture reads, and for that reason it worked only on GeForce FX and GeForce 6 Series cards.[9] Godot's documentation says that vertex processing costs little on PC and console hardware, although vertex-lit objects add to it.[19]

Generating content at start-up has costs of its own. Giesen said that .kkrieger could not use steps that need long precomputation, such as light maps, mesh optimization and texture compression, and that the unoptimized content cost either some graphics quality or higher demands on the processor and GPU.[2] He also said that procedural content made the work harder for artists, who needed better ways to organize it in the editor.[2]

## See also

- [[Shader compilation stutter|Background/Shader compilation stutter]]
- [[Godot's Mobile renderer and draw calls|Background/Godot's Mobile renderer and draw calls]]
- [[Pink noise and smooth randomness|Background/Pink noise and smooth randomness]]
- [[Seeded randomness|Background/Seeded randomness]]
- [[Terrain texturing by slope and height|Background/Terrain texturing by slope and height]]
- [[Smooth blending of distance fields|Background/Smooth blending of distance fields]]
- [[Procedural rock formations|Background/Procedural rock formations]]
- [[Mipmaps and texture seams|Background/Mipmaps and texture seams]]
- [[Procedural meshes in Godot|Background/Procedural meshes in Godot]]

## References

1. Perlin, Ken. ["Ken's Academy Award"](https://cs.nyu.edu/~perlin/doc/oscar.html). *New York University*. Retrieved December 19, 2026.
2. Wen, Howard (April 12, 2005). ["Interview: Frugal Fragging with .kkrieger"](https://www.gamedeveloper.com/design/interview-frugal-fragging-with-i-kkrieger-i-). *Game Developer*. Retrieved December 19, 2026.
3. Geiss, Ryan. ["Chapter 1. Generating Complex Procedural Terrains Using the GPU"](https://developer.nvidia.com/gpugems/GPUGems3/gpugems3_ch01.html). *GPU Gems 3*. NVIDIA. Retrieved December 19, 2026.
4. Gonzalez Vivo, Patricio; Lowe, Jen. ["What is a shader?"](https://thebookofshaders.com/01/). *The Book of Shaders*. Retrieved December 19, 2026.
5. ["Standard Material 3D and ORM Material 3D"](https://docs.godotengine.org/en/stable/tutorials/3d/standard_material_3d.html). *Godot Engine documentation*. Retrieved December 19, 2026.
6. Gonzalez Vivo, Patricio; Lowe, Jen. ["Noise"](https://thebookofshaders.com/11/). *The Book of Shaders*. Retrieved December 19, 2026.
7. Perlin, Ken (2004). ["Chapter 5. Implementing Improved Perlin Noise"](https://developer.nvidia.com/gpugems/GPUGems/gpugems_ch05.html). *GPU Gems*. NVIDIA. Retrieved December 19, 2026.
8. Gonzalez Vivo, Patricio; Lowe, Jen. ["Cellular Noise"](https://thebookofshaders.com/12/). *The Book of Shaders*. Retrieved December 19, 2026.
9. Donnelly, William (2005). ["Chapter 8. Per-Pixel Displacement Mapping with Distance Functions"](https://developer.nvidia.com/gpugems/GPUGems2/gpugems2_chapter08.html). *GPU Gems 2*. NVIDIA. Retrieved December 19, 2026.
10. Martí, Vicent (April 15, 2012). ["Ten Years of farbrausch Productions on GitHub"](https://blog.github.com/news-insights/the-library/ten-years-of-farbrausch-productions-on-github/). *The GitHub Blog*. Retrieved December 19, 2026.
11. Evans, Alex (2015). ["Learning from Failure: a Survey of Promising, Unconventional and Mostly Abandoned Renderers for 'Dreams PS4', a Geometrically Dense, Painterly UGC Game"](https://advances.realtimerendering.com/s2015/index.html). *Advances in Real-Time Rendering in Games*, SIGGRAPH 2015 course. Retrieved December 19, 2026.
12. ["fast_surface_nets"](https://docs.rs/fast-surface-nets/latest/fast_surface_nets/). *Docs.rs*. Retrieved December 19, 2026.
13. Gonzalez Vivo, Patricio; Lowe, Jen. ["Shapes"](https://thebookofshaders.com/07/). *The Book of Shaders*. Retrieved December 19, 2026.
14. ["Procedural geometry"](https://docs.godotengine.org/en/stable/tutorials/3d/procedural_geometry/index.html). *Godot Engine documentation*. Retrieved December 19, 2026.
15. ["NoiseTexture2D"](https://docs.godotengine.org/en/stable/classes/class_noisetexture2d.html). *Godot Engine documentation*. Retrieved December 19, 2026.
16. ["Using the SurfaceTool"](https://docs.godotengine.org/en/stable/tutorials/3d/procedural_geometry/surfacetool.html). *Godot Engine documentation*. Retrieved December 19, 2026.
17. ["Spatial shaders"](https://docs.godotengine.org/en/stable/tutorials/shaders/shader_reference/spatial_shader.html). *Godot Engine documentation*. Retrieved December 19, 2026.
18. ["Configuring UMA Frame Buffer Size on Desktop Systems with Integrated Graphics"](https://www.amd.com/en/resources/support-articles/faqs/pa-280.html). AMD support article PA-280. AMD. Last updated February 29, 2024. Retrieved December 19, 2026.
19. ["GPU optimization"](https://docs.godotengine.org/en/stable/tutorials/performance/gpu_optimization.html). *Godot Engine documentation*. Retrieved December 19, 2026.
20. ["Intel Processor Graphics Xe-LP API Developer and Optimization Guide"](https://www.intel.com/content/www/us/en/developer/articles/guide/lp-api-developer-optimization-guide.html). Intel. Updated March 31, 2023. Retrieved December 19, 2026.
