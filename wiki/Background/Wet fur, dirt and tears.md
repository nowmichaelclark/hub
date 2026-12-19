# Wet fur, dirt and tears

---

In real-time computer graphics, **wet fur, dirt and tears** covers the ways in which a game shows a 3D character that gets wet, dirty or damaged during play, with values that change over time and differ from one part of the body to another. The usual building blocks are numbers stored per vertex as vertex colors, gray masks packed into the channels of a texture, parameters set for each character instance, and decals, which are textures projected onto a surface. A shader then reads these values and changes the color, roughness and other material properties at each pixel.

Physics explains the main change. Wet soil, sand and other rough materials look darker because water traps more of the light near the surface, where it can be absorbed. Engines give separate controls for the other parts of the look, such as roughness for how sharp reflections are, a clear coat for a second thin layer, and a rim effect for the fine fibers of cloth. Each method has a cost in texture memory, texture reads and shader work. On phones and other weak graphics processors, an engine such as Godot also limits how many decals can reach one mesh. A Valve talk on Left 4 Dead 2 gives an example of masks for blood, grime and wounds, with figures for what the systems cost.

| **Wet fur, dirt and tears** | |
|---|---|
| Field | Real-time rendering |
| Cause of wet darkening | More internal reflection and absorption; lower relative refractive index |
| Per-vertex storage | Vertex colors; 8 bits per channel in Godot |
| Per-texel storage | Mask channels in a texture |
| Per-instance storage | Godot instance uniforms; up to 16 per shader |
| Decals in Godot's Mobile renderer | 8 per mesh |
| Material controls | Albedo; roughness; clear coat; rim; anisotropy |
| Worked example | Blood and grime masks in Left 4 Dead 2 |

**Contents**

- 1 Why wet things look darker
- 2 Storing per-part values
  - 2.1 Vertex colors
  - 2.2 Mask textures
  - 2.3 Per-instance parameters
- 3 Decals
  - 3.1 Decals in Godot
  - 3.2 Decals in other engines
- 4 Material controls for wet cloth and fur
- 5 Cost for each character
- 6 See also
- 7 References

## Why wet things look darker

The albedo of a surface is the fraction of the light that it sends back. John Lekner and Michael Dorf start from an earlier model by Ångström for rough materials that absorb some of the light. Such a material scatters light in all directions, and some of it meets the top of the water film at too shallow an angle to pass into the air. That light reflects back down by total internal reflection, so it gets more chances to be absorbed by the material.[1] Lekner and Dorf refine the model in two ways. They work out the chance of internal reflection more exactly, and they add the effect of the smaller step in refractive index between the material and water than between the material and air. Both changes lower the albedo of the wet surface, and the refined model agrees well with measurements.[1]

Sean Twomey, Craig Bohren and John Mergenthaler give a second account for media such as sand and soil, in which light scatters many times among small particles. When water takes the place of air around the grains, their refractive index relative to the medium around them falls, and each grain scatters light more strongly forward.[2] Light then needs more scattering events before it can come back out of the surface, and each event is another chance for it to be absorbed, so the wet medium reflects less. A simple theory on this basis roughly matches the few published measurements and the authors' own tests on sand wetted with several liquids.[2] They suggest that the difference may matter for remote sensing, the study of the ground from aircraft and satellites.[2]

## Storing per-part values

### Vertex colors

A vertex color is a color stored with each vertex of a mesh. In Godot's spatial shaders, the vertex color reaches the shader as `COLOR`, with each channel between 0.0 and 1.0 at 8 bits, which gives 256 levels per channel.[3] The glTF 2.0 file format stores vertex colors in the `COLOR_0` attribute as three or four values that multiply the color linearly, and the values of `COLOR_0` are clamped to the range from 0 to 1.[4]

Godot's standard material ignores vertex colors unless the option to use them as albedo is on. It also has an option to treat them as sRGB, the nonlinear [[color space|Background/Color and transparency]] of most images, because most 3D modeling programs export vertex colors in that form.[5] The Godot documentation notes a drawback: if each object needs different vertex colors, each needs its own copy of the mesh, which adds overhead.[6]

### Mask textures

A mask is a grayscale image, or one channel of a color image, whose values say where an effect appears. Godot's standard material has a detail layer that blends a second albedo and normal map over the base material through such a mask. White areas show the detail texture, black areas show the base, and gray areas mix the two, with mix, add, subtract and multiply modes.[5]

Bronwen Grimes of Valve described a mask system for the infected enemies of Left 4 Dead 2. Players of the first game had taken figures with similar textures for clones, so the sequel used blood masks to make the same texture look different.[7] Four blood masks share one channel of an existing texture, with each mask in one quarter of the image, and grime uses the same method. A shader reads a quarter-size mask and the full-size texture, so each look costs two texture reads.[7] The small masks made the blood splats a little blurry, and the team used a smoothstep function to sharpen their edges again. Grime could draw on a detail texture and change with the environment, while blood was one solid color.[7]

The same system tinted skin and clothing with gradient mapping, which turns the brightness of a mask into a color from a ramp. The skin and clothing masks do not overlap, so one channel holds both: values above one point select skin, and values below another select clothing.[7] A shared tint texture of 16 by 256 pixels holds eight skin tints and eight clothing tints. With several heads, bodies, blood patterns and tints, the simplest infected had more than 24,000 possible variations.[7]

The same talk described wounds. An ellipsoid marks the area of a wound, values stored at the vertices set how the effect fades out, and a planar projection lays a texture over the area. The brightest part of that texture removes geometry, and the other non-black parts add to the blood mask.[7] Interior models with normal maps show the inside of a wound, and they are skinned to the skeleton of the infected so that a wound bends with the body. There were 54 wounds each for the male and female models, and several could stack on one figure.[7]

### Per-instance parameters

A per-instance parameter is a value that each copy of an object has for itself, while all the copies share one material. Godot calls these instance uniforms. They are set on a node that inherits from GeometryInstance3D, such as MeshInstance3D, with `set_instance_shader_parameter()`.[6] The documentation gives their purpose: without them, a forest of trees in different colors needs a separate material for each tree, which is harder to manage and adds overhead.[6] A shader can have a practical maximum of 16 instance uniforms. They hold only scalars and vectors, not textures or arrays, so the documentation suggests a texture array as a normal uniform, with a per-instance number that picks one layer.[6]

## Decals

### Decals in Godot

A decal projects a texture onto the surfaces inside a box, without building new geometry. Because the projection happens each frame, a decal can move at a small cost, but it cannot add shape to a surface.[8] Godot's documentation lists dirt, sand, footprints, wet puddles, bullet impacts and scorch marks from explosions among its uses.[8] A decal has albedo, normal, ORM and emission textures. The alpha channel of the albedo texture also masks the normal and ORM maps, so a decal with an albedo mix of zero leaves the color alone and changes only the normal or ORM values.[8]

Godot stores all decal textures in one texture atlas, and it groups decals into clusters and draws them with the mesh, not as a post-processing pass.[9] Decals cannot change how transparent a material is.[9] They cannot use custom shaders, but a custom shader on the receiving surface can read the roughness and metallic values that decals write.[8] The [[Mobile renderer|Background/Godot's Mobile renderer and draw calls]] shows at most eight decals on each mesh resource.[8] The tutorial says that further decals do not draw on that mesh, while the class reference says that they flicker as the camera moves.[8][9]

The sources differ about the Compatibility renderer. The class reference says that decals work only in the Forward+ and Mobile renderers.[9] The decals tutorial and Godot's comparison of renderers instead give limits for Compatibility of eight decals per mesh and 64 per view.[8][10] The comparison table counts these limits per surface, where the tutorial counts them per mesh.[10]

### Decals in other engines

The Universal Render Pipeline (URP) of Unity offers two ways to draw decals. The DBuffer method writes decals to a buffer that is laid over opaque objects as they render, and it needs a prepass that renders depth and normals. The screen-space method draws decals as meshes after the opaque objects and rebuilds the normals from the depth texture or the G-buffer.[11] Unity recommends the screen-space method on mobile graphics processors that render in tiles, because the DBuffer method is less efficient there.[11] URP decals do not support its SRP Batcher. Unity suggests GPU instancing with a shared decal material to cut the number of draw calls, and an atlas to cut the number of materials. Decals do not project onto transparent surfaces.[11]

## Material controls for wet cloth and fur

Godot's standard material gives each surface a metallic value and a roughness value. Roughness sets how much reflections blur, from a perfect mirror at 0 to a full blur at 1. The minimum reflectivity is 0.04, so no material is fully without reflection.[5] A clear coat is a second, transparent layer on top of the material, which Godot gives for car paint and toys and which adds a small highlight of its own.[5] In a shader it has its own strength and roughness, `CLEARCOAT` and `CLEARCOAT_ROUGHNESS`.[3]

The glTF clear coat extension describes the same kind of layer, with varnish as its example. It treats the coat as infinitely thin, with a refractive index of 1.5 and so a base reflectance of 0.04.[12] The coat's share of the light follows the Fresnel term, which changes with the viewing angle, and the base layer receives what the coat does not reflect. The layering keeps the material energy conserving, but it leaves out refraction and scattering between the layers.[12]

Cloth and hair have controls of their own. Godot's rim setting copies the way that the fine fibers of some fabrics scatter light. The rim follows the lights in the scene, so unlit parts get no rim, and its size depends on the roughness.[5] Anisotropy stretches the highlight along the tangent of the surface, for hair and brushed aluminum, and it works well with flowmaps.[5] Subsurface scattering, in which light enters a surface, spreads and comes out elsewhere, works only in the Forward+ renderer.[5][10] The back lighting setting lets light from the lit side reach the dark side of thin parts such as ears and leaves.[5] The shader reference calls it a cheaper approximation of subsurface scattering.[3]

The glTF format describes a sheen layer for velvet and other cloth. It models the surface as a dense layer of thin fibers that stand up from the fabric base, and its roughness sets how far the fibers lean away from the normal. A low sheen roughness gives a sharp highlight at grazing angles, and a high one gives a softer response.[13] Light that misses the fibers reaches the base layer, which is scaled down so that the sheen adds no energy.[13] The glTF anisotropy extension stores a direction in the red and green channels of a texture and a strength in the blue channel, so a texture can set the direction of the highlight at each point. Its main example is brushed metal.[14]

## Cost for each character

Each method spends a different resource. Godot's guide to GPU optimization notes that texture reads are costly, that fewer materials render faster, and that mobile games should use the simplest shaders they can afford.[15] Arm's guide for its Mali and Immortalis graphics processors advises fewer textures, use of spare channels and atlases, compressed textures in the ASTC format, low bit depths, and textures no larger than the object needs on screen.[16] It also notes that mipmaps for 3D scene textures improve both quality and speed. To budget fragment shading, the guide divides the shader cycles available each second by the fragment rate, which counts about 2.5 times average overdraw.[16] In Godot, an instance uniform avoids a separate material for each character, and different vertex colors for each character need a copy of the mesh for each.[6]

Godot's documentation says that the cost of decals depends mostly on how much of the screen they cover, so a few large decals can cost more than many small ones.[8] Distance fade culls far decals, and the normal fade option adds a small cost for its angle test.[9] Unity notes that its decals use material property blocks, which keeps them out of the SRP Batcher.[11]

Grimes gave figures for the Left 4 Dead 2 systems on the Xbox 360. The talk lists about 50 percent less memory and ten times the variety for the new horde variation. It moved lighting from each pixel to each vertex and added about 100 vertex shader instructions.[7] Each wound cost about 13 percent of the old wound system, with about 15 more vertex shader instructions and 7 more pixel shader instructions, and the talk says that the effect was small because rendering was limited by fill rate, the speed at which pixels can be shaded.[7] Together the systems cost about 1.5 times as much as before. Normal maps would have halved the texture budget, so the team left them out and used specular masks instead.[7]

## See also

- [[Integrated laptop GPUs|Background/Integrated laptop GPUs]]
- [[Plush squish and secondary motion|Background/Plush squish and secondary motion]]
- [[Cloth, thread and seams|Background/Cloth, thread and seams]]
- [[Low-end Android as a target|Background/Low-end Android as a target]]
- [[Shader compilation stutter|Background/Shader compilation stutter]]

## References

1. Lekner, John; Dorf, Michael C. (1988). ["Why some things are darker when wet"](https://doi.org/10.1364/AO.27.001278). *Applied Optics*. 27 (7): 1278-1280. doi:10.1364/AO.27.001278.
2. Twomey, Sean A.; Bohren, Craig F.; Mergenthaler, John L. (1986). ["Reflectance and albedo differences between wet and dry surfaces"](https://doi.org/10.1364/AO.25.000431). *Applied Optics*. 25 (3): 431-437. doi:10.1364/AO.25.000431.
3. ["Spatial shaders"](https://docs.godotengine.org/en/stable/tutorials/shaders/shader_reference/spatial_shader.html). *Godot Engine documentation*. Retrieved December 19, 2026.
4. ["glTF 2.0 Specification"](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html). *Khronos Group*. Retrieved December 19, 2026.
5. ["Standard Material 3D and ORM Material 3D"](https://docs.godotengine.org/en/stable/tutorials/3d/standard_material_3d.html). *Godot Engine documentation*. Retrieved December 19, 2026.
6. ["Shading language"](https://docs.godotengine.org/en/stable/tutorials/shaders/shader_reference/shading_language.html). *Godot Engine documentation*. Retrieved December 19, 2026.
7. Grimes, Bronwen. ["Shading a Bigger, Better Sequel: Techniques in Left 4 Dead 2"](https://cdn.akamai.steamstatic.com/apps/valve/2010/GDC10_ShaderTechniquesL4D2.pdf). *Valve*. Retrieved December 19, 2026.
8. ["Using decals"](https://docs.godotengine.org/en/stable/tutorials/3d/using_decals.html). *Godot Engine documentation*. Retrieved December 19, 2026.
9. ["Decal"](https://docs.godotengine.org/en/stable/classes/class_decal.html). *Godot Engine documentation*. Retrieved December 19, 2026.
10. ["Overview of renderers"](https://docs.godotengine.org/en/stable/tutorials/rendering/renderers.html). *Godot Engine documentation*. Retrieved December 19, 2026.
11. ["Decal Renderer Feature"](https://docs.unity3d.com/Packages/com.unity.render-pipelines.universal@14.0/manual/renderer-feature-decal.html). *Universal Render Pipeline 14.0 manual*. Unity Technologies. Retrieved December 19, 2026.
12. ["KHR_materials_clearcoat"](https://github.com/KhronosGroup/glTF/blob/main/extensions/2.0/Khronos/KHR_materials_clearcoat/README.md). *Khronos Group*. GitHub. Retrieved December 19, 2026.
13. ["KHR_materials_sheen"](https://github.com/KhronosGroup/glTF/blob/main/extensions/2.0/Khronos/KHR_materials_sheen/README.md). *Khronos Group*. GitHub. Retrieved December 19, 2026.
14. ["KHR_materials_anisotropy"](https://github.com/KhronosGroup/glTF/blob/main/extensions/2.0/Khronos/KHR_materials_anisotropy/README.md). *Khronos Group*. GitHub. Retrieved December 19, 2026.
15. ["GPU optimization"](https://docs.godotengine.org/en/stable/tutorials/performance/gpu_optimization.html). *Godot Engine documentation*. Retrieved December 19, 2026.
16. ["Arm GPU Best Practices Developer Guide"](https://documentation-service.arm.com/static/67a62b17091bfc3e0a947695). *Arm Limited*. January 31, 2025. Retrieved December 19, 2026.
