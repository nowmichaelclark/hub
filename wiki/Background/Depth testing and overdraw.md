# Depth testing and overdraw

---

In real-time 3D graphics, **depth testing** is the step in which the graphics processor (GPU) decides whether a new fragment lies in front of what is already on screen. A fragment is a candidate for one pixel. The GPU keeps a depth buffer, also called a z-buffer, that holds one depth value for each pixel, and it compares each new fragment against it. Overdraw is the drawing of the same pixel more than once, and it wastes work wherever the earlier result ends up hidden. Together they decide how much of a GPU's pixel work is spent on surfaces that nobody sees.

Modern GPUs try to run the depth test before the fragment shader, so that hidden fragments are never shaded. This early test fails or is weakened when a shader writes its own depth, discards fragments or changes its sample coverage. Opaque objects are therefore drawn from front to back, transparent ones from back to front, and some engines add a depth prepass that fills the depth buffer before shading. Mobile GPUs that render in tiles remove much of the hidden work in hardware, which changes the advice. The choice between blending, cutout, alpha to coverage and dithering for transparent surfaces is largely a choice about how each one interacts with the depth test. Depth precision is uneven across the view, and reversing the depth range improves it.

**Contents**

- 1 The depth buffer and the depth test
- 2 Early depth testing
  - 2.1 Hierarchical and low-resolution depth
  - 2.2 What turns early testing off
- 3 Draw order and the depth prepass
- 4 Seeing overdraw
- 5 Kinds of transparency
- 6 Tile-based GPUs and hidden surface removal
- 7 Depth precision and reverse-Z
- 8 See also
- 9 References

## The depth buffer and the depth test

The depth test compares the depth coordinate of an incoming fragment with the depth value already stored in the depth attachment, and if the test fails, the fragment is discarded.[1] Vulkan requires every device to support a 16-bit normalized depth format for writing, plus at least one of a 24-bit normalized format or a 32-bit floating-point format.[1] Godot's material documentation describes the purpose in plain terms: depth testing is what makes near objects appear over far ones, and turning it off for a material makes the object appear over, or under, everything else, which suits indicators drawn in the world.[2]

Godot's material settings also separate the test from the write. Its depth draw mode decides when depth is written: by default only opaque objects write depth, but a material can write it always, never, or in a separate opaque pass described below.[2] The render priority of a material changes the order in which objects in the opaque or transparent queue are drawn, with higher priorities drawn later. Godot's documentation notes that depth testing overrules priority, and that priority alone cannot force opaque objects to be drawn over each other.[2]

## Early depth testing

In the order in which the Vulkan specification lists fragment operations, the depth test comes after fragment shading. The specification also states that a fragment shader must not run when a fragment operation performed before shading has already discarded the fragment. Under some conditions it lets an implementation run the depth bounds test before shading, followed at once by an extra depth test that uses the depth value produced by rasterization. These conditions include that the shader declares that it replaces depth, in a direction that suits the depth comparison, and that it either asks for both early and late tests or does not write to storage resources.[3]

Arm's description of its Mali GPUs shows how such hardware works. Early depth testing runs before the fragment shader and saves work by skipping fragments that are already hidden, while late testing is needed when the shader can change values that affect visibility.[4] Every Arm GPU since the Mali-T620 adds Forward Pixel Kill (FPK).[5] FPK keeps a queue between the early test and the shader cores, and it can cancel older quads of pixels at a position when a newer quad is known to lie in front of them. FPK is turned off whenever late testing is on, its queue is limited in length, and its results depend on timing.[4] Arm's guide still prefers early depth testing, which it calls more efficient in energy and more consistent than FPK.[5] Arm's Immortalis-G925, Mali-G725 and Mali-G625 add a fragment prepass that finds hidden work earlier, in common cases without depending on the order of the geometry, and that stays on when late testing is used. Arm notes that it adds overhead when little is hidden, as in user-interface content.[4]

### Hierarchical and low-resolution depth

Greene, Kass and Miller described the hierarchical z-buffer in the *Proceedings of SIGGRAPH '93*. Their method used two hierarchical structures, an image-space "Z pyramid" and an octree of the scene in object space, so that hidden geometry could be rejected very quickly while visible geometry was still drawn at the speed of scan conversion. They wrote that the method suits models with high depth complexity, and that in some cases it was orders of magnitude faster than ordinary z-buffer scan conversion.[6]

Qualcomm's Adreno GPUs keep a Low Resolution Z-Buffer (LRZ), and Qualcomm says that Adreno GPUs can reject hidden pixels at up to four times the rate at which they draw pixels.[7] The documentation of Mesa's open-source Freedreno driver for these GPUs states that the LRZ is built during the binning pass and that the rendering pass then uses it to reject pixels efficiently. Draws whose fragment shader contains discard cannot add to the LRZ during the binning pass.[8]

### What turns early testing off

Vendors list similar causes. Arm's guide warns against discard in the fragment shader, alpha to coverage and writing fragment depth in the shader, because each forces a late depth and stencil test.[5] Its blog adds that a shader that changes coverage, changes depth or uses discard conditionally forces late testing.[4] Qualcomm's guide says that early rejection is disabled when the fragment shader writes depth or stencil, when it uses discard and when alpha to coverage is on.[7] Its LRZ has its own rules: blending, almost all stencil operations and partial color writes stop LRZ writes until the next clear of the surface if the same draw also writes depth, and changing the direction of the depth comparison and then writing depth stops both LRZ tests and writes until the next clear.[7]

Writing depth in the shader need not end all early testing. Vulkan's execution modes DepthGreater, DepthLess and DepthUnchanged let a shader promise in which direction it will move depth, which allows an optimization on hardware that relies on an early test. Breaking that promise gives undefined behavior.[1]

## Draw order and the depth prepass

Arm's guide advises drawing all opaque meshes from front to back to get the most out of early depth and stencil culling, and then drawing all transparent meshes from back to front, after the opaque ones.[5] Godot sorts transparent objects from back to front by the position of each node rather than by the positions of its vertices, so overlapping transparent objects can appear in the wrong order. A Sorting Offset moves an object forward or backward for sorting, and Godot does not provide order-independent transparency.[9]

For each object, the sort uses one distance only. A setting chooses whether that is the distance to the center of the object's bounding box or to its position.[10] A mesh that surrounds the camera, such as a wall of smoke or a sheet of water, has a center that says little about where its nearest part is, so smaller objects behind it can be drawn on top of it. A material's `render_priority`, from -128 to 127, settles such cases.[11] In the source code of the Mobile renderer, the priority comes first and the distance only decides between objects of equal priority.[12] The priority changes nothing between transparent and opaque objects, because all transparent objects are drawn after the opaque ones.[11]

A depth prepass, or Z-prepass, draws the opaque scene once with only depth, then draws it again with full shading, so that the second pass can skip pixels that nearer surfaces cover. Unity's Universal Render Pipeline offers this as depth priming. Its manual says that the gain depends on the number of overlapping pixels and the complexity of the pixel shaders, that adding a depth prepass costs memory and performance, and that depth priming is not supported at runtime on mobile devices that use tile-based deferred rendering.[13] AMD's RDNA performance guide suggests an equal depth test in the main pass to skip pixels that a prepass has already discarded, in place of calling discard.[14] Qualcomm advises an empty fragment shader with color writes off for depth-only passes such as a prepass.[7]

Mobile vendors are more doubtful. Arm's guide advises against depth prepass methods for removing overdraw, because the extra draw calls, vertex work and bandwidth usually cost more than the overdraw that they remove.[5] Imagination calls a depth prepass redundant on its PowerVR GPUs, which remove hidden opaque geometry by themselves.[15]

## Seeing overdraw

Godot's class reference says that a higher overdraw means wasted performance on drawing pixels that end up hidden behind others. Its overdraw debug draw mode displays objects as semi-transparent with additive blending, so that one can see where they draw over one another. The class reference notes that every material is temporarily replaced by a debug material in this mode, so custom shader effects such as vertex displacement are not shown.[16]

RenderDoc, a frame debugger described in [[Profiling Godot on a laptop GPU|Background/Profiling Godot on a laptop GPU]], has overlays for its texture viewer. "Quad Overdraw (Pass)" shows how often each two-by-two block of pixels, or quad, was drawn in the pass up to the selected draw, and "Quad Overdraw (Draw)" limits this to the selected draw. Its "Depth Test" overlay colors the parts of a draw that failed the depth test red and the parts that passed green.[17]

## Kinds of transparency

A material that lets the background show through can be drawn in several ways, and each one trades quality against sorting and speed. Godot's material documentation describes four modes. Alpha blending draws semi-transparent areas by mixing them with the color behind and allows partial transparency, but it is slow to render, cannot cast shadows and is suited to [[particle effects|Background/Particles on a budget]]. Alpha scissor, Godot's form of cutout or alpha testing, skips every pixel whose opacity is below a threshold and draws the rest as opaque. Godot calls it faster than blending and free of sorting problems, but its transparency is all or nothing, and the documentation recommends it for foliage and fences.[2]

Alpha hash is Godot's name for dithered, or screen-door, transparency. It is also all or nothing for each pixel, but a dither pattern lets areas look partly opaque, with a precision that depends on the viewport's resolution. Godot suggests it for realistic hair, and such materials can cast shadows.[2] Godot also offers pixel and object dithering for fading objects with distance.[9] The depth prepass mode for a material first draws its fully opaque pixels through the opaque pipeline and then blends the rest, which makes sorting mostly correct. Godot recommends it for transparent grass and tree foliage.[2] The Mobile renderer has no such first pass: in its source code (4.7.1), a material in this mode goes only into the list of blended objects, without writing depth, although it can still cast shadows.[18][19]

Alpha to coverage uses the samples of multisample antialiasing (MSAA) to soften the hard edges of cutout and dithered materials. The Vulkan specification turns the alpha value into a temporary mask of covered samples, with the number of covered samples meant to be proportional to alpha, and it leaves the exact method to the implementation.[3] In Godot this is the Alpha Edge Blend setting, and Alpha Edge Clip adds "alpha to one" for a sharper edge.[2]

The modes interact differently with the depth hardware. Arm and Qualcomm both list discard and alpha to coverage among the causes of late testing.[5][7] Imagination explains that an alpha-tested primitive cannot write depth until its fragment shader has run, so later primitives must wait. It advises preferring blending to discard where possible and submitting draws in the order opaque, then alpha-tested, then blended.[20] Qualcomm likewise advises preferring alpha blending to discard and shader branching.[7]

## Tile-based GPUs and hidden surface removal

Godot's GPU optimization guide states that most mobile devices use tile renderers, which split the screen into regular tiles that fit in very fast cache memory.[21] Apple's documentation for its tile-based deferred rendering (TBDR) GPUs says that the GPU processes all the geometry of a render pass that touches a tile, discards hidden primitives, and only then shades the visible ones into tile memory, writing the finished tile to device memory at the end. Apple contrasts this with an immediate-mode GPU, which fully processes every primitive whether or not it ends up visible, and states that tile memory has many times the bandwidth and many times lower latency than device memory.[22]

Imagination's PowerVR GPUs also render in tiles. Imagination states that their hidden surface removal (HSR) removes overdraw completely, whatever order the draws are submitted in. It contrasts this with sorting draws from front to back for an early depth test, which costs work whenever the camera or objects move and still leaves the overdraw where objects intersect.[23] In one captured frame, Imagination reports 4.7 shaded fragments per pixel without HSR and 1.2 with it, with blended interface elements accounting for the remainder.[23]

## Depth precision and reverse-Z

A perspective depth buffer does not store distance evenly. Nathan Reed explains on NVIDIA's technical blog that it stores a value proportional to the reciprocal of the world-space depth, `d = a(1/z) + b`, where `z` is the depth and `a` and `b` are constants set by the near and far planes. This bunches most of the available values close to the near plane, and moving the near plane closer makes the effect much stronger.[24] When two different surfaces end up on the same stored value, z-fighting occurs. Godot's documentation advises raising the camera's near distance and lowering its far distance as much as the scene allows, and says that the near value matters more.[9]

Reverse-Z maps the near plane to a depth of 1 and the far plane to 0. With a floating-point depth buffer, the roughly logarithmic spacing of floating-point values partly cancels the reciprocal curve, and Reed found that precision then falls off only very slowly with distance. In his round-off test, a floating-point buffer with reversed depth gave no errors, and an infinite far plane made almost no difference.[24] He recommends a floating-point depth buffer with reversed depth for any perspective projection. OpenGL by default uses a depth range of -1 to 1, which removes the benefit. The fix, `glClipControl`, is core in OpenGL 4.5, but OpenGL ES does not offer it.[24] AMD's guide also recommends reversed depth, notes that values bunched in a small part of the range can slow depth testing, and says that 24-bit depth costs the same as 32-bit on its GCN and RDNA GPUs.[14]

Godot adopted reverse-Z in version 4.3. Clay John of the Godot project wrote that it significantly reduces the chance of z-fighting, and that shaders working with raw clip-space depth had to change, since the near plane now sits at a clip-space depth of 1.0 instead of 0.0.[25] As of the stable documentation in December 2026, Godot's renderers differ in depth precision: Forward+ uses 32-bit depth with reverse-Z, the [[Mobile renderer|Background/Godot's Mobile renderer and draw calls]] uses 24-bit depth with reverse-Z, and Compatibility uses 24-bit depth without it.[26]

## See also

- [[Real-time water rendering|Background/Real-time water rendering]]
- [[Integrated laptop GPUs|Background/Integrated laptop GPUs]]
- [[Low-end Android as a target|Background/Low-end Android as a target]]
- [[Color and transparency|Background/Color and transparency]]
- [[Shader compilation stutter|Background/Shader compilation stutter]]

## References

1. ["Depth"](https://docs.vulkan.org/guide/latest/depth.html). *Vulkan Guide*. Khronos Group. Retrieved December 25, 2026.
2. ["Standard Material 3D and ORM Material 3D"](https://docs.godotengine.org/en/4.5/tutorials/3d/standard_material_3d.html). *Godot Engine documentation* (4.5). Retrieved December 25, 2026.
3. ["Fragment Operations"](https://docs.vulkan.org/spec/latest/chapters/fragops.html). *Vulkan Specification*. Khronos Group. Retrieved December 25, 2026.
4. ["Hidden surface graphics removal methods in Mali GPUs"](https://developer.arm.com/community/arm-community-blogs/b/mobile-graphics-and-gaming-blog/posts/hidden-surface-graphics-removal-methods-in-mali-gpus). *Arm Community*. February 10, 2026. Retrieved December 25, 2026.
5. [*Arm GPU Best Practices Developer Guide*](https://documentation-service.arm.com/static/67a62b17091bfc3e0a947695) (Issue 10). Arm. January 31, 2025. Retrieved December 25, 2026.
6. Greene, N.; Kass, M.; Miller, G. (1993). ["Hierarchical Z-buffer visibility"](https://history.siggraph.org/?p=118613). *Proceedings of SIGGRAPH '93*. ACM SIGGRAPH History Archive. Year and proceedings from the paper's [record at Adobe Research](https://research.adobe.com/publication/hierarchical-z-buffer-visibility). Retrieved December 25, 2026.
7. ["Adreno GPU on Mobile: Best Practices"](https://docs.qualcomm.com/bundle/publicresource/80-78185-2/topics/mobile_best_practices.md). *Snapdragon Game Developer Guide*. Qualcomm. Retrieved December 25, 2026.
8. ["Low Resolution Z Buffer"](https://docs.mesa3d.org/drivers/freedreno/hw/lrz.html). *The Mesa 3D Graphics Library documentation* (Freedreno). Retrieved December 25, 2026.
9. ["3D rendering limitations"](https://docs.godotengine.org/en/stable/tutorials/3d/3d_rendering_limitations.html). *Godot Engine documentation* (stable). Retrieved December 25, 2026.
10. ["VisualInstance3D.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/VisualInstance3D.xml). *Godot* class reference source (4.7.1-stable). GitHub. Retrieved December 26, 2026.
11. ["Material.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/Material.xml). *Godot* class reference source (4.7.1-stable). GitHub. Retrieved December 26, 2026.
12. ["render_forward_mobile.h"](https://github.com/godotengine/godot/blob/4.7.1-stable/servers/rendering/renderer_rd/forward_mobile/render_forward_mobile.h). *Godot* source (4.7.1-stable). GitHub. Retrieved December 26, 2026.
13. ["Universal Renderer asset reference for URP"](https://docs.unity.com/en-us/engine/6000.7/manual/render-pipelines/universal-render-pipeline/urp-reference/urp-universal-renderer). *Unity Manual* (6000.7). Unity Technologies. Retrieved December 25, 2026.
14. ["RDNA Performance Guide"](https://gpuopen.com/performance/). *AMD GPUOpen*. Advanced Micro Devices. Retrieved December 25, 2026.
15. ["Do Not Use Depth Pre-pass"](https://docs.imgtec.com/starter-guides/powervr-architecture/html/topics/rules/do-not-use-depth-pre-pass.html). *PowerVR Architecture Guide*. Imagination Technologies. Retrieved December 25, 2026.
16. ["Viewport"](https://docs.godotengine.org/en/stable/classes/class_viewport.html). *Godot Engine class reference* (stable). Retrieved December 25, 2026.
17. ["Texture Viewer"](https://renderdoc.org/docs/window/texture_viewer.html). *RenderDoc documentation*. Retrieved December 25, 2026.
18. ["render_forward_mobile.cpp"](https://github.com/godotengine/godot/blob/4.7.1-stable/servers/rendering/renderer_rd/forward_mobile/render_forward_mobile.cpp). *Godot* source (4.7.1-stable). GitHub. Retrieved December 26, 2026.
19. ["scene_shader_forward_mobile.cpp"](https://github.com/godotengine/godot/blob/4.7.1-stable/servers/rendering/renderer_rd/forward_mobile/scene_shader_forward_mobile.cpp). *Godot* source (4.7.1-stable). GitHub. Retrieved December 26, 2026.
20. ["Do Not Use Discard"](https://docs.imgtec.com/starter-guides/powervr-architecture/html/topics/rules/do-not-use-discard.html). *PowerVR Architecture Guide*. Imagination Technologies. Retrieved December 25, 2026.
21. ["GPU optimization"](https://docs.godotengine.org/en/stable/tutorials/performance/gpu_optimization.html). *Godot Engine documentation* (stable). Retrieved December 25, 2026.
22. ["Tailor your apps for Apple GPUs and tile-based deferred rendering"](https://developer.apple.com/documentation/metal/tailor-your-apps-for-apple-gpus-and-tile-based-deferred-rendering). *Metal documentation*. Apple. Retrieved December 25, 2026.
23. ["Hidden Surface Removal Efficiency"](https://docs.imgtec.com/starter-guides/powervr-architecture/html/topics/hidden-surface-removal-efficiency.html). *PowerVR Architecture Guide*. Imagination Technologies. Retrieved December 25, 2026.
24. Reed, Nathan (October 21, 2021). ["Visualizing Depth Precision"](https://developer.nvidia.com/blog/visualizing-depth-precision/). *NVIDIA Technical Blog*. Retrieved December 25, 2026.
25. John, Clay (April 29, 2024). ["Introducing Reverse Z (AKA I'm sorry for breaking your shader)"](https://godotengine.org/article/introducing-reverse-z/). *Godot Engine*. Retrieved December 25, 2026.
26. ["Overview of renderers"](https://docs.godotengine.org/en/stable/tutorials/rendering/renderers.html). *Godot Engine documentation* (stable). Retrieved December 25, 2026.

*Categories: Computer graphics | GPU performance | Godot*
