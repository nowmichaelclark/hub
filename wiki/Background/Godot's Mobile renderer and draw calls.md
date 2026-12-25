# Godot's Mobile renderer and draw calls

---

**Godot's Mobile renderer and draw calls** covers how the Godot 4 engine's Mobile renderer draws a 3D scene, what it leaves out compared to the full Forward+ renderer, and how a game keeps down the number of draw calls, the separate commands it sends to the graphics processor. The Mobile renderer uses forward lighting with a fixed number of lights per mesh, and it drops costly features such as screen-space effects and dynamic global illumination. Godot's documentation describes it as cheaper than Forward+ for simple scenes.

Draw calls are counted by one of Godot's performance monitors. They grow with the number of visible objects and materials, and shadows and transparency add more work for each frame. Godot culls objects outside the view, and a game can lower the count further by sharing materials, drawing many copies of a mesh at once with a MultiMesh, and hiding distant detail with visibility ranges.

**Contents**

- 1 The Mobile renderer
  - 1.1 Lights per mesh
  - 1.2 Features left out
- 2 Draw calls
- 3 What adds to the work
  - 3.1 Materials
  - 3.2 Shadows
  - 3.3 Transparent objects
- 4 Fewer draw calls
  - 4.1 Culling
  - 4.2 MultiMesh
  - 4.3 Visibility ranges
- 5 Measuring
- 6 See also
- 7 References

## The Mobile renderer

Godot 4 has three renderers. Its documentation says that the Mobile renderer, like Forward+, runs on Vulkan, Direct3D 12 or Metal, targets mobile and desktop platforms and is the default on mobile, where it suits high-end devices. It also runs on old and low-end hardware, though more slowly than the Compatibility renderer. Its lighting approach is plain forward rendering, while Forward+ uses clustered forward rendering. The documentation rates the Mobile renderer's cost as medium to start with and medium as a scene grows, against the highest starting cost but low growth for Forward+, and says that it renders simple scenes faster. It is also the renderer recommended for desktop virtual reality headsets.[1]

### Lights per mesh

The Mobile renderer allows at most 8 omni lights and 8 spot lights to affect each mesh, and 256 of each in the view. Forward+ allows 512 per cluster, a small region of the screen. Both renderers allow 8 directional lights, and the Mobile renderer also limits reflection probes to 8 per mesh, where Forward+ has no limit.[1] A MultiMesh counts as a single object for these limits, so once its instances use up the lights, the rest of them receive no lighting.[2]

### Features left out

Compared to Forward+, the Mobile renderer supports most rendering features but not all. It has no VoxelGI or SDFGI global illumination, no screen-space indirect lighting, reflections or ambient occlusion, no volumetric fog, no subsurface scattering, no temporal antialiasing or FSR2 upscaling, no soft shadows of the PCSS kind for directional lights and no normal and roughness buffer. It does support glow and compute shaders, though compute shaders carry a performance penalty on older devices.[1]

It also has no depth prepass. This is a first pass that draws only the depth of the scene, so that each opaque pixel is then shaded once. Forward+ does it, and the documentation says that the Mobile renderer leaves it out for performance reasons.[3] Opaque objects that lie behind each other can therefore cost shading work in the Mobile renderer that they do not cost in Forward+ ([[Depth testing and overdraw|Background/Depth testing and overdraw]]).[3]

## Draw calls

Godot's guide to GPU optimization explains that each command sent through a graphics interface needs validation and housekeeping, so the goal is to keep these commands to a bare minimum and group similar objects together.[4] Arm's guide for its mobile graphics processors also warns against many small draw calls that are not batched together.[5] In 3D, Godot's guide suggests joining static meshes into one ahead of time, but notes that joined objects can no longer be culled one by one.[4]

## What adds to the work

### Materials

The GPU guide says that fewer distinct materials make rendering faster, and recommends reusing materials when there are many objects, with texture atlases if texture changes remain. Where materials cannot be shared, shaders can still be: Godot's StandardMaterial3D shares one shader among materials with the same set of features, even when their parameters differ.[4] Godot sorts opaque objects by material and shader, which helps performance.[6]

### Shadows

A directional light's shadow can be drawn in three ways. A single orthogonal shadow map is the fastest, but it may blur shadows on close objects. The other modes split the view into 2 or 4 areas, each with its own shadow map, and 4 splits are the slowest mode.[7] Every shadow pass draws objects again. Godot's performance monitors note that, because of the depth prepass and the shadow passes, the number of primitives drawn is always higher than the number of vertices in the scene, typically two or three times as many.[8] In the Mobile renderer only the shadow passes add to it. Godot's 3D guide calls real-time lights, many shadow-casting lights and global illumination costly, above all on low-power devices, and recommends baked lighting, especially for mobile. A light set to the static bake mode skips real-time lighting on baked meshes but cannot then cast shadows onto them.[6]

### Transparent objects

Transparent objects must be drawn from back to front for blending to work, so they cannot be sorted by material as opaque ones are. The 3D guide advises using as few as possible, and giving only the transparent part of an object its own surface and material.[6] The GPU guide adds that every transparent layer is drawn even when later layers cover it, so transparency is costly for fill rate, the number of pixels shaded, above all on mobile, where more complex opaque geometry can sometimes be faster.[4]

## Fewer draw calls

### Culling

Godot automatically skips objects outside the view, and occluder nodes let it skip objects hidden behind others.[6] The documentation expects the greatest gain from occluders in the Mobile renderer, because it has no depth prepass.[3] Godot's performance monitors note that culled objects, whether hidden, outside the view or occluded, cause no draw calls.[8]

### MultiMesh

Godot can instance identical meshes automatically to cut draw calls, but its 3D guide says that this works only in the Forward+ renderer and only for opaque or alpha-tested materials. In the Mobile renderer, and for alpha-blended materials, a MultiMesh is the way to draw many copies at once, and the guide says that it can draw many thousands of objects at very little cost.[6] A MultiMesh draws its instances in a single draw call, but it is culled as one object, so all its instances are always drawn together. The class reference notes that performance may suffer when instances are spread far apart.[2]

### Visibility ranges

Visibility ranges hide a node when the camera is nearer than a begin distance or farther than an end distance, and they work on any geometry node. They let a game swap a detailed mesh for a simpler stand-in at a distance, and they can be combined with Godot's automatic mesh levels of detail. A node can name a visibility parent, such as one merged mesh standing for a whole group, so that the detailed children hide while the parent shows. Switching instantly is the fastest fade mode, because fading forces the object to be drawn as transparent during the change.[9] The two fading modes work only in the Forward+ renderer. In the Mobile and Compatibility renderers they behave like the instant switch, but without the margin that stops an object from flickering at the limit.[10] [[Hysteresis|Background/Hysteresis]] explains that margin. The documentation also suggests simpler materials on distant versions of a mesh, and dithering instead of blending for the change.[9]

## Measuring

Godot's performance monitors report the total draw calls in the last rendered frame, as well as the total objects and primitives drawn, and for each of them the reference notes that lower is better.[8] To tell whether a scene is limited by fill rate, the GPU guide suggests turning off V-Sync and comparing the frame rate in a large window with that in a very small one. A large gain in the small window points to fill rate as the limit.[4]

## See also

- [[Godot's servers from Rust|Background/Godot's servers from Rust]]
- [[Shader compilation stutter|Background/Shader compilation stutter]]
- [[Particles on a budget|Background/Particles on a budget]]
- [[Drawing only what changed|Background/Drawing only what changed]]
- [[Shadow maps|Background/Shadow maps]]
- [[Integrated laptop GPUs|Background/Integrated laptop GPUs]]
- [[Procedural meshes in Godot|Background/Procedural meshes in Godot]]
- [[Real-time water rendering|Background/Real-time water rendering]]
- [[Fog and aerial perspective|Background/Fog and aerial perspective]]

## References

1. ["Overview of renderers"](https://docs.godotengine.org/en/4.5/tutorials/rendering/renderers.html). *Godot Engine documentation* (4.5). Retrieved December 15, 2026.
2. ["MultiMesh.xml"](https://github.com/godotengine/godot/blob/4.4-stable/doc/classes/MultiMesh.xml). *Godot* class reference source (4.4-stable). GitHub. Retrieved December 15, 2026.
3. ["Occlusion culling"](https://github.com/godotengine/godot-docs/blob/4.7/tutorials/3d/occlusion_culling.rst). *Godot Engine documentation* source (4.7). GitHub. Retrieved December 26, 2026.
4. ["GPU optimization"](https://docs.godotengine.org/en/4.4/tutorials/performance/gpu_optimization.html). *Godot Engine documentation* (4.4). Retrieved December 15, 2026.
5. *Arm GPU Best Practices Developer Guide* (PDF) (Revision 3.4, Issue 10). Arm. January 31, 2025. [Online](https://documentation-service.arm.com/static/67a62b17091bfc3e0a947695). Retrieved December 13, 2026.
6. ["Optimizing 3D performance"](https://docs.godotengine.org/en/4.4/tutorials/performance/optimizing_3d_performance.html). *Godot Engine documentation* (4.4). Retrieved December 15, 2026.
7. ["DirectionalLight3D.xml"](https://github.com/godotengine/godot/blob/4.4-stable/doc/classes/DirectionalLight3D.xml). *Godot* class reference source (4.4-stable). GitHub. Retrieved December 15, 2026.
8. ["Performance.xml"](https://github.com/godotengine/godot/blob/4.4-stable/doc/classes/Performance.xml). *Godot* class reference source (4.4-stable). GitHub. Retrieved December 15, 2026.
9. ["Visibility ranges (HLOD)"](https://docs.godotengine.org/en/4.4/tutorials/3d/visibility_ranges.html). *Godot Engine documentation* (4.4). Retrieved December 15, 2026.
10. ["GeometryInstance3D.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/GeometryInstance3D.xml). *Godot* class reference source (4.7.1-stable). GitHub. Retrieved December 26, 2026.
