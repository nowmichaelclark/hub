# Wet fur, dirt and tears

---

In real-time computer graphics, **wet fur, dirt and tears** covers the ways in which a game shows a 3D character that gets wet, dirty or damaged during play, with values that change over time and differ from one part of the body to another. The usual building blocks are numbers stored per vertex as vertex colors, gray masks packed into the channels of a texture, parameters set for each character instance, and decals, which are textures projected onto a surface. A shader then reads these values and changes the color, roughness and other material properties at each pixel.

Physics explains the main change. Wet soil, sand and other rough materials look darker because water traps more of the light near the surface, where it can be absorbed. Engines give separate controls for the other parts of the look, such as roughness for how sharp reflections are, a clear coat for a second thin layer, and a rim effect for the fine fibers of cloth. Each method has a cost in texture memory, texture reads and shader work. On phones and other weak graphics processors, an engine such as Godot also limits how many decals can reach one mesh. Accounts of the game Remember Me and of a rain demo by ATI Research show how games darken wet materials, make them shinier and add puddles. A Valve talk on Left 4 Dead 2 gives an example of masks for blood, grime and wounds, with figures for what the systems cost.

| **Wet fur, dirt and tears** | |
|---|---|
| Field | Real-time rendering |
| Cause of wet darkening | More internal reflection and absorption; lower relative refractive index |
| Per-vertex storage | Vertex colors; 8 bits per channel in Godot |
| Per-texel storage | Mask channels in a texture |
| Per-instance storage | Godot instance uniforms; up to 16 per shader |
| Decals in Godot's Mobile renderer | 8 per mesh |
| Material controls | Albedo; roughness; clear coat; rim; anisotropy |
| Worked examples | Wet surfaces in Remember Me; blood and grime masks in Left 4 Dead 2 |

**Contents**

- 1 Why wet things look darker
- 2 Wet surfaces in games
- 3 Storing per-part values
  - 3.1 Vertex colors
  - 3.2 Mask textures
  - 3.3 Per-instance parameters
- 4 Decals
  - 4.1 Decals in Godot
  - 4.2 Decals in other engines
- 5 Material controls for wet cloth and fur
- 6 Cost for each character
- 7 See also
- 8 References

## Why wet things look darker

The albedo of a surface is the fraction of the light that it sends back. John Lekner and Michael Dorf start from an earlier model by Ångström for rough materials that absorb some of the light. Such a material scatters light in all directions, and some of it meets the top of the water film at too shallow an angle to pass into the air. That light reflects back down by total internal reflection, so it gets more chances to be absorbed by the material.[1] Lekner and Dorf refine the model in two ways. They work out the chance of internal reflection more exactly, and they add the effect of the smaller step in refractive index between the material and water than between the material and air. Both changes lower the albedo of the wet surface, and the refined model agrees well with measurements.[1]

Sean Twomey, Craig Bohren and John Mergenthaler give a second account for media such as sand and soil, in which light scatters many times among small particles. When water takes the place of air around the grains, their refractive index relative to the medium around them falls, and each grain scatters light more strongly forward.[2] Light then needs more scattering events before it can come back out of the surface, and each event is another chance for it to be absorbed, so the wet medium reflects less. A simple theory on this basis roughly matches the few published measurements and the authors' own tests on sand wetted with several liquids.[2] They suggest that the difference may matter for remote sensing, the study of the ground from aircraft and satellites.[2]

## Wet surfaces in games

Sébastien Lagarde described the wet surfaces of the game Remember Me in an edited article for fxguide. Rough and porous materials with a low albedo change the most when wet, while smooth materials such as glass, metal and plastic change little. A wet surface also becomes more specular, since the water makes it act like a smoother surface, and its hue and saturation shift.[3] The link between dry and wet albedo is not linear, and the largest change comes at middle values of albedo. Lagarde wrote that most earlier games, among them Uncharted 2 and Crysis 2, darkened the diffuse color and raised the specular of every wet surface by the same factors, tuned by eye.[3]

Full layered reflectance models cost too much for the Xbox 360 and PlayStation 3, so the team changed the values of the dry material in the G-buffer of the deferred renderer. Separate wet and dry sets of textures were ruled out because of memory and the work of making them. A thin layer of collected water smooths the normal a little and raises the specular, and a deep puddle can be a flat mirror, with a blend that follows the height of the water. Reference footage showed ripples only where enough water had collected, and drying takes away the specular sooner than the darkening. In the end the weather in Remember Me was static, so the artists made wet textures directly, which Lagarde counts as a gain in both quality and speed.[3]

Natalya Tatarchuk of ATI Research described the rain in a city demo for a SIGGRAPH course in 2006. The scene had wet granite, pavement, cobblestones, plastic and metal grates, and its reflections were drawn into a buffer that a later pass stretched and blurred.[4] One water simulation of 256 by 256 texels served the whole scene, and its ripple normals bent the normals of objects, so puddles needed no extra geometry. Artists placed puddles and set their depth with a puddle depth mask, and for each object they could set how strongly the ripples changed its bump map.[4]

## Storing per-part values

### Vertex colors

A vertex color is a color stored with each vertex of a mesh. In Godot's spatial shaders, the vertex color reaches the shader as `COLOR`, with each channel between 0.0 and 1.0 at 8 bits, which gives 256 levels per channel.[5] The glTF 2.0 file format stores vertex colors in the `COLOR_0` attribute as three or four values that multiply the color linearly, and the values of `COLOR_0` are clamped to the range from 0 to 1.[6]

Godot's standard material ignores vertex colors unless the option to use them as albedo is on. It also has an option to treat them as sRGB, the nonlinear [[color space|Background/Color and transparency]] of most images, because most 3D modeling programs export vertex colors in that form.[7] The Godot documentation notes a drawback: if each object needs different vertex colors, each needs its own copy of the mesh, which adds overhead.[8]

### Mask textures

A mask is a grayscale image, or one channel of a color image, whose values say where an effect appears. Godot's standard material has a detail layer that blends a second albedo and normal map over the base material through such a mask. White areas show the detail texture, black areas show the base, and gray areas mix the two, with mix, add, subtract and multiply modes.[7]

Bronwen Grimes of Valve described a mask system for the infected enemies of Left 4 Dead 2. Players of the first game had taken figures with similar textures for clones, so the sequel used blood masks to make the same texture look different.[9] Four blood masks share one channel of an existing texture, with each mask in one quarter of the image, and grime uses the same method. A shader reads a quarter-size mask and the full-size texture, so each look costs two texture reads.[9] The small masks made the blood splats a little blurry, and the team used a smoothstep function to sharpen their edges again. Grime could draw on a detail texture and change with the environment, while blood was one solid color.[9]

The same system tinted skin and clothing with gradient mapping, which turns the brightness of a mask into a color from a ramp. The skin and clothing masks do not overlap, so one channel holds both: values above one point select skin, and values below another select clothing.[9] A shared tint texture of 16 by 256 pixels holds eight skin tints and eight clothing tints. With several heads, bodies, blood patterns and tints, the simplest infected had more than 24,000 possible variations.[9]

The same talk described wounds. An ellipsoid marks the area of a wound, values stored at the vertices set how the effect fades out, and a planar projection lays a texture over the area. The brightest part of that texture removes geometry, and the other non-black parts add to the blood mask.[9] Interior models with normal maps show the inside of a wound, and they are skinned to the skeleton of the infected so that a wound bends with the body. There were 54 wounds each for the male and female models, and several could stack on one figure.[9]

### Per-instance parameters

A per-instance parameter is a value that each copy of an object has for itself, while all the copies share one material. Godot calls these instance uniforms. They are set on a node that inherits from GeometryInstance3D, such as MeshInstance3D, with `set_instance_shader_parameter()`.[8] The documentation gives their purpose: without them, a forest of trees in different colors needs a separate material for each tree, which is harder to manage and adds overhead.[8] Unity's `MaterialPropertyBlock` has the same purpose: it draws many objects with one material but slightly different values, and Unity's terrain uses it to give each tree its own color, scale and wind. Unity warns that it does not work with the SRP Batcher, so in URP and other pipelines built on the Scriptable Render Pipeline it will likely lower performance.[10] A shader can have a practical maximum of 16 instance uniforms. They hold only scalars and vectors, not textures or arrays, so the documentation suggests a texture array as a normal uniform, with a per-instance number that picks one layer.[8]

## Decals

### Decals in Godot

A decal projects a texture onto the surfaces inside a box, without building new geometry. Because the projection happens each frame, a decal can move at a small cost, but it cannot add shape to a surface.[11] Godot's documentation lists dirt, sand, footprints, wet puddles, bullet impacts and scorch marks from explosions among its uses.[11] A decal has albedo, normal, ORM and emission textures. The alpha channel of the albedo texture also masks the normal and ORM maps, so a decal with an albedo mix of zero leaves the color alone and changes only the normal or ORM values.[11]

Godot stores all decal textures in one texture atlas, and it groups decals into clusters and draws them with the mesh, not as a post-processing pass.[12] Decals cannot change how transparent a material is.[12] They cannot use custom shaders, but a custom shader on the receiving surface can read the roughness and metallic values that decals write.[11] The [[Mobile renderer|Background/Godot's Mobile renderer and draw calls]] shows at most eight decals on each mesh resource.[11] The tutorial says that further decals do not draw on that mesh, while the class reference says that they flicker as the camera moves.[11][12]

The sources differ about the Compatibility renderer. The class reference says that decals work only in the Forward+ and Mobile renderers,[12] while the decals tutorial and Godot's comparison of renderers give limits for Compatibility of eight decals per mesh and 64 per view, which the comparison counts per surface.[11][13]

### Decals in other engines

The Universal Render Pipeline (URP) of Unity offers two ways to draw decals. The DBuffer method writes decals to a buffer that is laid over opaque objects as they render, and it needs a prepass that renders depth and normals. The screen-space method draws decals as meshes after the opaque objects and rebuilds the normals from the depth texture or the G-buffer.[14] Unity recommends the screen-space method on mobile graphics processors that render in tiles, because the DBuffer method is less efficient there.[14] URP decals do not support its SRP Batcher. Unity suggests GPU instancing with a shared decal material to cut the number of draw calls, and an atlas to cut the number of materials. Decals do not project onto transparent surfaces.[14]

Unreal Engine's deferred decals project properties of a material, such as base color, roughness and normals, onto the surfaces around them. The material of a receiving surface has a decal response that sets which of these it accepts, and the default takes color, normal and roughness.[15] In Unreal Engine 5 the default method is the DBuffer, which stores these values before the base pass and needs a depth prepass, and mobile platforms do not support DBuffer decals. Decal materials can also go directly on static and skeletal meshes.[15] Epic names a wet layer among the effects that decals make easier.[16]

## Material controls for wet cloth and fur

Godot's standard material gives each surface a metallic value and a roughness value. Roughness sets how much reflections blur, from a perfect mirror at 0 to a full blur at 1. The minimum reflectivity is 0.04, so no material is fully without reflection.[7] A clear coat is a second, transparent layer on top of the material, which Godot gives for car paint and toys and which adds a small highlight of its own.[7] In a shader it has its own strength and roughness, `CLEARCOAT` and `CLEARCOAT_ROUGHNESS`.[5]

The glTF clear coat extension describes the same kind of layer, with varnish as its example. It treats the coat as infinitely thin, with a refractive index of 1.5 and so a base reflectance of 0.04.[17] The coat's share of the light follows the Fresnel term, which changes with the viewing angle, and the base layer receives what the coat does not reflect. The layering keeps the material energy conserving, but it leaves out refraction and scattering between the layers.[17]

Cloth and hair have controls of their own. Godot's rim setting copies the way that the fine fibers of some fabrics scatter light. The rim follows the lights in the scene, so unlit parts get no rim, and its size depends on the roughness.[7] Anisotropy stretches the highlight along the tangent of the surface, for hair and brushed aluminum, and it works well with flowmaps.[7] Subsurface scattering, in which light enters a surface, spreads and comes out elsewhere, works only in the Forward+ renderer.[7][13] The back lighting setting lets light from the lit side reach the dark side of thin parts such as ears and leaves.[7] The shader reference calls it a cheaper approximation of subsurface scattering.[5]

Unreal Engine has shading models for the same materials. Its Cloth model adds a thin layer of fuzz over the surface, set by Fuzz Color and Cloth inputs. Its Clear Coat model, with inputs for the coat and its roughness, is meant for acrylic or lacquer coats and for colored films over metal, such as soda cans and car paint.[18] The Hair model gives several specular highlights, and the Preintegrated Skin model is cheaper than the Subsurface model but less accurate. Two Sided Foliage lets light pass through thin surfaces such as leaves.[18]

The glTF format describes a sheen layer for velvet and other cloth. It models the surface as a dense layer of thin fibers that stand up from the fabric base, and its roughness sets how far the fibers lean away from the normal. A low sheen roughness gives a sharp highlight at grazing angles, and a high one gives a softer response.[19] Light that misses the fibers reaches the base layer, which is scaled down so that the sheen adds no energy.[19] The glTF anisotropy extension stores a direction in the red and green channels of a texture and a strength in the blue channel, so a texture can set the direction of the highlight at each point. Its main example is brushed metal.[20]

## Cost for each character

Each method spends a different resource. Godot's guide to GPU optimization notes that texture reads are costly, that fewer materials render faster, and that mobile games should use the simplest shaders they can afford.[21] Arm's guide for its Mali and Immortalis graphics processors advises fewer textures, use of spare channels and atlases, compressed textures in the ASTC format, low bit depths, and textures no larger than the object needs on screen.[22] It also notes that mipmaps for 3D scene textures improve both quality and speed. To budget fragment shading, the guide divides the shader cycles available each second by the fragment rate, which counts about 2.5 times average overdraw.[22] In Godot, an instance uniform avoids a separate material for each character, and different vertex colors for each character need a copy of the mesh for each.[8]

Godot's documentation says that the cost of decals depends mostly on how much of the screen they cover, so a few large decals can cost more than many small ones.[11] Distance fade culls far decals, and the normal fade option adds a small cost for its angle test.[12] Unity notes that its decals use material property blocks, which keeps them out of the SRP Batcher.[14] Epic gives screen coverage and material complexity as the largest costs of Unreal's decals.[15] The cost does not depend on how complex the meshes under a decal are, so a smaller decal box costs less per pixel.[16]

Grimes gave figures for the Left 4 Dead 2 systems on the Xbox 360. The talk lists about 50 percent less memory and ten times the variety for the new horde variation. It moved lighting from each pixel to each vertex and added about 100 vertex shader instructions.[9] Each wound cost about 13 percent of the old wound system, with about 15 more vertex shader instructions and 7 more pixel shader instructions, and the talk says that the effect was small because rendering was limited by fill rate, the speed at which pixels can be shaded.[9] Together the systems cost about 1.5 times as much as before. Normal maps would have halved the texture budget, so the team left them out and used specular masks instead.[9]

## See also

- [[Integrated laptop GPUs|Background/Integrated laptop GPUs]]
- [[Plush squish and secondary motion|Background/Plush squish and secondary motion]]
- [[Cloth, thread and seams|Background/Cloth, thread and seams]]
- [[Low-end Android as a target|Background/Low-end Android as a target]]
- [[Shader compilation stutter|Background/Shader compilation stutter]]
- [[Teddy bear|Background/Teddy bear]]
- [[Swimming in land mammals|Background/Swimming in land mammals]]

## References

1. Lekner, John; Dorf, Michael C. (1988). ["Why some things are darker when wet"](https://doi.org/10.1364/AO.27.001278). *Applied Optics*. 27 (7): 1278-1280. doi:10.1364/AO.27.001278.
2. Twomey, Sean A.; Bohren, Craig F.; Mergenthaler, John L. (1986). ["Reflectance and albedo differences between wet and dry surfaces"](https://doi.org/10.1364/AO.25.000431). *Applied Optics*. 25 (3): 431-437. doi:10.1364/AO.25.000431.
3. Lagarde, Sébastien. ["Game environments – Part C: making wet environments"](https://www.fxguide.com/?p=43362). Edited by Mike Seymour. *fxguide*. Retrieved December 19, 2026.
4. Tatarchuk, Natalya (2006). ["Artist-Directable Real-Time Rain Rendering in City Environments"](https://advances.realtimerendering.com/s2006/Chapter3-Artist-Directable_Real-Time_Rain_Rendering_in_City_Environments.pdf). *Advanced Real-Time Rendering in 3D Graphics and Games*, SIGGRAPH 2006 course. ATI Research. Retrieved December 19, 2026.
5. ["Spatial shaders"](https://docs.godotengine.org/en/stable/tutorials/shaders/shader_reference/spatial_shader.html). *Godot Engine documentation*. Retrieved December 19, 2026.
6. ["glTF 2.0 Specification"](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html). *Khronos Group*. Retrieved December 19, 2026.
7. ["Standard Material 3D and ORM Material 3D"](https://docs.godotengine.org/en/stable/tutorials/3d/standard_material_3d.html). *Godot Engine documentation*. Retrieved December 19, 2026.
8. ["Shading language"](https://docs.godotengine.org/en/stable/tutorials/shaders/shader_reference/shading_language.html). *Godot Engine documentation*. Retrieved December 19, 2026.
9. Grimes, Bronwen. ["Shading a Bigger, Better Sequel: Techniques in Left 4 Dead 2"](https://cdn.akamai.steamstatic.com/apps/valve/2010/GDC10_ShaderTechniquesL4D2.pdf). *Valve*. Retrieved December 19, 2026.
10. ["MaterialPropertyBlock"](https://docs.unity.com/en-us/engine/6000.7/script-reference/unityengine/materialpropertyblock). *Unity Scripting API* (6000.7). Unity Technologies. Retrieved December 19, 2026.
11. ["Using decals"](https://docs.godotengine.org/en/stable/tutorials/3d/using_decals.html). *Godot Engine documentation*. Retrieved December 19, 2026.
12. ["Decal"](https://docs.godotengine.org/en/stable/classes/class_decal.html). *Godot Engine documentation*. Retrieved December 19, 2026.
13. ["Overview of renderers"](https://docs.godotengine.org/en/stable/tutorials/rendering/renderers.html). *Godot Engine documentation*. Retrieved December 19, 2026.
14. ["Decal Renderer Feature"](https://docs.unity3d.com/Packages/com.unity.render-pipelines.universal@14.0/manual/renderer-feature-decal.html). *Universal Render Pipeline 14.0 manual*. Unity Technologies. Retrieved December 19, 2026.
15. ["Decal Materials in Unreal Engine"](https://dev.epicgames.com/documentation/en-us/unreal-engine/decal-materials-in-unreal-engine). *Unreal Engine documentation*. Epic Games. Retrieved December 19, 2026.
16. ["Decal Actors in Unreal Engine"](https://dev.epicgames.com/documentation/en-us/unreal-engine/decal-actors-in-unreal-engine). *Unreal Engine documentation*. Epic Games. Retrieved December 19, 2026.
17. ["KHR_materials_clearcoat"](https://github.com/KhronosGroup/glTF/blob/main/extensions/2.0/Khronos/KHR_materials_clearcoat/README.md). *Khronos Group*. GitHub. Retrieved December 19, 2026.
18. ["Shading Models in Unreal Engine"](https://dev.epicgames.com/documentation/en-us/unreal-engine/shading-models-in-unreal-engine). *Unreal Engine documentation*. Epic Games. Retrieved December 19, 2026.
19. ["KHR_materials_sheen"](https://github.com/KhronosGroup/glTF/blob/main/extensions/2.0/Khronos/KHR_materials_sheen/README.md). *Khronos Group*. GitHub. Retrieved December 19, 2026.
20. ["KHR_materials_anisotropy"](https://github.com/KhronosGroup/glTF/blob/main/extensions/2.0/Khronos/KHR_materials_anisotropy/README.md). *Khronos Group*. GitHub. Retrieved December 19, 2026.
21. ["GPU optimization"](https://docs.godotengine.org/en/stable/tutorials/performance/gpu_optimization.html). *Godot Engine documentation*. Retrieved December 19, 2026.
22. ["Arm GPU Best Practices Developer Guide"](https://documentation-service.arm.com/static/67a62b17091bfc3e0a947695). *Arm Limited*. January 31, 2025. Retrieved December 19, 2026.
