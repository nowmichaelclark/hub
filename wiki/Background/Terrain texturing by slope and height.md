# Terrain texturing by slope and height

---

**Terrain texturing** is the part of real-time rendering that decides which ground materials appear at each point of a landscape, such as grass, sand, rock or snow. It also decides how neighboring materials mix. Engines such as Unity and Unreal Engine store a weight for each material layer in textures called splat maps or weightmaps. Artists paint these weights or tools generate them, and a shader blends the layers by them. Some systems also place materials by rule, from the height of the ground, its slope, which is read from the up component of the surface normal, and its curvature. Noise, detail masks and height-based blending, which lets the higher of two layers show through at a border, add detail to the borders between materials.

Steep faces need a different kind of texture projection, because a texture laid straight down from above stretches on cliffs. Triplanar mapping projects the texture along all three axes and blends the results by the direction of the normal. Large terrains also repeat their tiling textures in visible patterns, which stochastic and hex tiling hide by blending randomly offset copies. All of these methods add texture samples. On mobile graphics hardware, the number of layers, samplers and samples per pixel sets the limits of a terrain shader.

**Contents**

- 1 Splat maps and weightmaps
- 2 Rules from height and slope
- 3 Breaking up borders
- 4 Height-based blending
- 5 Triplanar mapping
- 6 Tiling and repetition
- 7 Vertex colors and palettes
- 8 Cost
- 9 See also
- 10 References

## Splat maps and weightmaps

In Unity, each ground material is a Terrain Layer, an asset that holds the textures and settings that the terrain material uses for one kind of surface.[1] The first layer added to a terrain becomes its base layer and covers the whole landscape, and further layers, such as grass, desert or snow, are painted over it, with partial opacity for gradual changes like a grassy field fading into a beach.[1] When height-based blending is off, Unity's Terrain Lit shader for the Universal Render Pipeline (URP) mixes the layers by the weights stored in the terrain's splatmap textures.[2]

Unreal Engine calls the same data weightmaps. Each landscape layer has a name, the material reads the weightmap of that name, and a name with no matching target layer on the landscape always counts as weight zero.[3] In weight blending, the weights of all layers add up to at most one, so painting one layer to 100 percent sets every other layer at that point to zero. Alpha blending keeps a separate value from 0 to 100 percent for an overlay layer, such as snow over grass and dirt, and the two modes can be combined. A new weightmap texture is added for every four target layers.[3]

Not every system stores one weight per layer. Johan Andersson of the studio DICE described in 2007 how the Frostbite engine merged the shaders of all materials on a terrain patch into one composite shader, instead of older splatting that drew each layer as a separate alpha-blended pass, whose costs included frame-buffer bandwidth, overdraw and repeated shader work.[4] Terrain3D, a terrain add-on for the Godot engine, stores at each point a base texture ID, an overlay texture ID and a blend value.[5] Its codes sit at vertices 1 meter (3.3 ft) apart by default, with 5 bits for each ID, so up to 32 textures, and 8 bits for the blend. Its documentation compares the two on a terrain of 4,096 by 4,096 points. There, it says, splat maps take 256 MB for 16 textures, while its own format takes 36 MB for 32 textures. That figure counts only the 18 bits for the two IDs and the blend. The map in memory has 32 bits for each point, which makes 64 MB for the same terrain.[6]

## Rules from height and slope

Rules can place materials without painting. In Andersson's system, a material shader reads the height in meters from a normalized 16-bit heightfield scaled by the terrain's maximum height, and the slope as one minus the up (y) component of the normal, so that 0 means flat ground and 1 means a vertical face.[4] A procedural mask then ramps linearly from 0 to 1 between a minimum and a maximum slope, which lets a mountain material appear only on steep ground.[4]

John Ferraris, Christos Gatzidis and Feng Tian described a rule-based system in 2010 that sets the weights of each vertex from its elevation and angle.[7] In their example, on a scale of 0 to 255, heights up to 1 are water, up to 8 sand, up to 20 grass, up to 30 rock and above that snow, and within one band a vertex whose normal has a y component under 0.75 counts as rock instead of grass. Bands can be fixed thresholds, or each band can have a falloff distance around a midpoint, such as a grass band with a midpoint of 30 that spans 10 units above and below it.[7] The rules are baked into a small 2D lookup texture whose horizontal axis is the angle and whose vertical axis is the elevation, and its four color channels hold the weights of grass, rock, sand and water. On an ATI Radeon HD 4600 with a mesh of 513 by 513 vertices, the lookup version ran at 190 frames per second against 135 for a version that interpolated the weights between vertices, an increase of about 41 percent.[7]

Terrain tools offer the same rules for authoring. The Houdini software builds masks from features such as height, slope and curvature, each shaped by its own ramp and combinable with other masks.[8] Terrain3D has an autoshader that, where it is turned on, replaces the painted IDs and blend value with ones computed from the terrain's normal and height.[6]

## Breaking up borders

Andersson combined the procedural or painted mask with tiled grayscale detail textures through an overlay blend, which leaves areas of mask value 0 and 1 unchanged and adds detail only in the transition.[4] To avoid extra samplers, his shaders reused single channels of color or normal maps that were already loaded, at a different tiling and with remapped contrast. Noise computed in the shader for each material was too expensive at the time, so prepared noise textures were the alternative, with less flexibility.[4] The way such noise is built is covered in [[Noise for terrain and placement|Background/Noise for terrain and placement]].

Houdini's masks, noise masks among them, can be combined with existing masks, for example by adding or subtracting them, and masks can be blurred, expanded, shrunk or sharpened.[8] Ferraris and his coauthors add a random value at each vertex to vary the color, and they note that lookup textures with fewer bits would need noise to hide banding.[7] Unity offers an Opacity as Density option, which uses the alpha channel of a layer's color texture as a threshold for blending.[1]

## Height-based blending

Unreal's LB Weight Blend mixes all weight-blended layers in no particular order, LB Alpha Blend lays layers over one another in list order, and LB Height Blend works like weight blending but adds detail to each transition from a height map.[3] The height input appears only on layers set to height blending.[9] When several layers use height blending, black spots can appear where layers meet, and blended normal maps can become an invalid zero vector. Epic Games suggests setting one layer, such as soil, to alpha blending, or painting the area with a material that has a weight above zero.[3]

In Unity's URP, Enable Height-based Blend draws, at each pixel, only the layer whose height is greatest, taking the height from the blue channel of the layer's mask map, and the Height Transition setting sets the width of the smooth border in world units.[2] In the High Definition Render Pipeline (HDRP), Height Transition sets how much the shader blends layers of about the same height, and one Terrain Lit material supports up to eight layers.[10] Terrain3D changes the weight of each texture lookup by the texture's height and a sharpness value, and possibly by the world normal, through the normal map of the base texture.[6] Its documentation adds that natural mixing works well only when each texture set has a good height texture.[5]

## Triplanar mapping

Ryan Geiss of NVIDIA explained in *GPU Gems 3* that a single planar projection looks right from one direction and stretches badly from others.[11] Triplanar texturing uses three planar projections, one along each main axis, takes the least stretched one at each point and blends them in between, and a blend range of about 10 to 20 degrees works well. Geiss starts the weights from the absolute value of the normal, subtracts 0.2 and multiplies by 7 to narrow the blend zone, clamps the result at zero, and divides by the sum so that the weights add up to one.[11] For bump mapping, each projection needs its own tangent basis built from the normal. The whole process fits in a single render pass.[11] A short account of the method for meshes without texture coordinates is in [[Art without imported files in 3D|Background/Art without imported files in 3D]].

Engines also offer single side projections. Unreal's LandscapeLayerCoords node can map a layer in the XZ or YZ plane of object space, which the documentation recommends for textures projected from the side.[9] Houdini's documentation notes that heightfield coordinates stretch on steep ground and show seams and repetition on large terrains, and it suggests triplanar projection, including a node that combines triplanar mapping with hexagonal tiling.[12]

## Tiling and repetition

Terrains are large, so Unity recommends that the base layer use textures that tile without visible seams, and each layer has a tile size that sets how often its textures repeat.[1] On large terrains the repeat itself can become a visible pattern.[12] Eric Heitz and Fabrice Neyret published a by-example noise method in 2018 that makes an unbounded texture from a small sample of a stochastic, or random-looking, texture. The output is split into a triangle grid, and each triangle blends three random patches of the input, one tied to each of its corners. A blending operator that preserves the histogram of the input avoids ghosting and loss of contrast. The authors report quality close to the best procedural noise at more than 20 times the speed.[13]

Thomas Deliot of Unity Technologies described a research prototype of the method for Unity in 2019. It needs three texture samples per fragment plus a fetch from a small lookup table, works only with tileable stochastic or nearly stochastic textures, and needs its precomputed textures rebuilt after the source texture changes.[14] Morten Mikkelsen, also of Unity Technologies, published hex tiling in 2022, which drops the histogram step and samples the source texture directly, unlike the original method, which first converts the source texture in a precomputation step.[15] Each vertex of a triangle lattice is the center of a hexagonal tile with a random offset and an optional random rotation. A sample blends the three nearest tiles by barycentric weights, which are adjusted by luminance for color or by slope for normal maps and then raised to the power of 7. Normal maps are blended as partial derivatives, which matches blending the underlying height. Each lookup takes three samples.[15]

Terrain3D lets artists paint textures at different angles and scales.[5] Because rotation, scaling and detiling break the continuity of texture coordinates, its shader samples with explicit derivatives, through `textureGrad()`.[6]

## Vertex colors and palettes

A terrain can also carry colors at its vertices instead of, or beside, textures. In the system of Ferraris and his coauthors, the same rules that weight textures also produce a color for each vertex from its elevation and angle, read from a 16 by 16 color lookup texture without filtering, since its authors judged 16 color variations varied enough.[7] Geiss maps height to color in a similar way: a 2D lookup texture whose vertical axis is altitude gives horizontal bands of color, and adding a little of the normal's y component to the other coordinate breaks the stripes up.[11]

Painted color can also sit on top of textures. Terrain3D multiplies a color map onto the textures, which can only darken them, and the same map can hold satellite imagery for geographic visualization.[5] A wetness brush paints changes to roughness, so that painted areas look glossier.[5]

## Cost

Each layer and projection adds texture samples, and Geiss's triplanar shader reads a color map and a bump map for each of the three projections, six reads in all.[11] In Unity's URP and Built-in Render Pipeline, a pass handles four layers, there is no limit on passes, and each pass adds rendering time, so Unity recommends at most four layers per terrain tile. HDRP draws up to eight layers in a single pass, and areas painted with more appear black. Layers that are assigned but never painted can still affect performance.[1]

Unreal Engine shares texture samplers on most graphics interfaces, so there is no hard cap on layers per landscape component there, but the ES3.1 feature level for mobile allows only 16 samplers, and every four layers add a weightmap and with it a sampler.[3] Each component gets its own material instance, which drops the parts of the graph for layers that the component does not use. The LandscapeLayerSwitch node skips work where a layer has zero weight, and a Feature Level Switch node lets one landscape material carry a separate mobile version.[3] Andersson named the 16 samplers of Shader Model 3 as a limit on extra detail masks, and he noted that compositing materials at run time costs more instructions and texture reads than a fixed scheme.[4]

Mattias Widmark of DICE reported that direct shader splatting rendered slowly in *Battlefield 3*, at 10 to 20 milliseconds, so the results were splatted into a virtual texture and reused from frame to frame. That texture has a practical limit of about 32 samples per meter (about 10 per ft), and detail splatting raises the sharpness to 500 to 1,000 samples per meter close to the camera, typically within 50 to 100 meters (160 to 330 ft).[16] The Terrain3D documentation puts splat maps at 12 to 16 texture lookups per pixel and its own format at 5 to 20 depending on distance, and its shader skips the blend between grid points where that blend covers only one screen pixel.[6]

On phones, Google's Android documentation recommends average texture read bandwidth of no more than 1 GB per second, peaks of no more than 3 GB per second, and a level 1 texture cache miss rate of no more than 10 percent. It names large and uncompressed textures as possible causes of high bandwidth and recommends mipmaps for 3D games with a free camera. It also warns that anisotropic filtering can be very expensive.[17]

## See also

- [[Terrain erosion|Background/Terrain erosion]]
- [[Seeded variety that stays good|Background/Seeded variety that stays good]]
- [[Godot's Mobile renderer and draw calls|Background/Godot's Mobile renderer and draw calls]]
- [[Integrated laptop GPUs|Background/Integrated laptop GPUs]]
- [[Soil and rock color|Background/Soil and rock color]]
- [[Mipmaps and texture seams|Background/Mipmaps and texture seams]]
- [[Self-organized ground patterns|Background/Self-organized ground patterns]]

## References

1. ["Terrain Layers"](https://docs.unity.com/en-us/engine/6000.7/manual/creating-environments/script-terrain/terrain-textures/class-terrain-layer). *Unity Manual*. Unity Technologies. Retrieved December 25, 2026.
2. ["Terrain Lit shader material Inspector window reference for URP"](https://docs.unity.com/en-us/engine/6000.7/manual/materials-and-shaders/built-in/shaders-in-universalrp/reference/shader-terrain-lit). *Unity Manual*. Unity Technologies. Retrieved December 25, 2026.
3. ["Landscape Materials in Unreal Engine"](https://dev.epicgames.com/documentation/en-us/unreal-engine/landscape-materials-in-unreal-engine). *Unreal Engine documentation*. Epic Games. Retrieved December 25, 2026.
4. Andersson, Johan (2007). ["Chapter 5: Terrain Rendering in Frostbite Using Procedural Shader Splatting"](https://www.advances.realtimerendering.com/s2007/Andersson-TerrainRendering(Siggraph07)-CourseNotes.pdf). *Advanced Real-Time Rendering in 3D Graphics and Games*, SIGGRAPH 2007 course. Retrieved December 25, 2026.
5. ["Texturing the Terrain"](https://terrain3d.readthedocs.io/en/latest/docs/texture_painting.html). *Terrain3D documentation*. Retrieved December 25, 2026.
6. ["Shader Design"](https://terrain3d.readthedocs.io/en/stable/docs/shader_design.html) and ["Control Map Format"](https://terrain3d.readthedocs.io/en/stable/docs/controlmap_format.html). *Terrain3D documentation*. Retrieved December 25, 2026.
7. Ferraris, John; Gatzidis, Christos; Tian, Feng (2010). ["Automating Terrain Texturing in Real-Time Using a Rule-Based Approach"](https://doi.org/10.20870/IJVR.2010.9.4.2787). *International Journal of Virtual Reality*. 9 (4): 21–28. doi:10.20870/IJVR.2010.9.4.2787.
8. ["Masking"](https://www.sidefx.com/docs/houdini/heightfields/masking.html). *Houdini documentation*. SideFX. Retrieved December 25, 2026.
9. ["Landscape Material Expressions in Unreal Engine"](https://dev.epicgames.com/documentation/en-us/unreal-engine/landscape-material-expressions-in-unreal-engine). *Unreal Engine documentation*. Epic Games. Retrieved December 25, 2026.
10. ["Terrain Lit Shader"](https://docs.unity3d.com/Packages/com.unity.render-pipelines.high-definition@12.1/manual/Terrain-Lit-Shader.html). *High Definition RP 12.1 documentation*. Unity Technologies. Retrieved December 25, 2026.
11. Geiss, Ryan. ["Chapter 1. Generating Complex Procedural Terrains Using the GPU"](https://developer.nvidia.com/gpugems/gpugems3/part-i-geometry/chapter-1-generating-complex-procedural-terrains-using-gpu). *GPU Gems 3*. NVIDIA. Retrieved December 25, 2026.
12. ["Texture layers"](https://www.sidefx.com/docs/houdini/heightfields/texturelayers.html). *Houdini documentation*. SideFX. Retrieved December 25, 2026.
13. Heitz, Eric; Neyret, Fabrice (2018). ["High-Performance By-Example Noise using a Histogram-Preserving Blending Operator"](https://doi.org/10.1145/3233304). *Proceedings of the ACM on Computer Graphics and Interactive Techniques*. 1 (2): 1–25. doi:10.1145/3233304.
14. Deliot, Thomas (February 14, 2019). ["Procedural Stochastic Texturing in Unity"](https://unity.com/blog/engine-platform/procedural-stochastic-texturing-in-unity). *Unity Blog*. Retrieved December 25, 2026.
15. Mikkelsen, Morten S. (2022). ["Practical Real-Time Hex-Tiling"](https://jcgt.org/published/0011/03/05/paper-lowres.pdf). *Journal of Computer Graphics Techniques*. 11 (2): 77–94.
16. Widmark, Mattias. ["Terrain in Battlefield 3: A modern, complete and scalable system"](https://media.contentapi.ea.com/content/dam/eacom/frostbite/files/gdc12-terrain-in-battlefield3.pdf). *Electronic Arts*. Retrieved December 25, 2026.
17. ["Analyze texture memory bandwidth usage"](https://developer.android.com/agi/sys-trace/texture-memory-bw). *Android Developers*. Google. Retrieved December 25, 2026.

*Categories: Computer graphics | Terrain rendering | Shaders*
