# Shader compilation stutter

---

In real-time graphics, **shader compilation stutter** is a brief freeze in a game's frame rate that happens when the graphics driver must compile a shader program, or a whole graphics pipeline, at the moment something is first drawn. The compile can take long enough to miss one or more frames, so a new effect, enemy or material appears with a hitch. Because drivers keep the compiled results on disk, the hitches are often worst on a player's first run, and they can return after a driver update clears that cache.

Engines and graphics programming interfaces reduce the problem in several ways. A pipeline cache saves compiled pipelines between runs. Precompilation compiles the pipelines a scene will need while it loads, often on background threads. Ubershaders, general shaders that can handle many settings at once, stand in while specialized versions compile in the background. Shader baking compiles shaders to an intermediate form when the game is exported, which shortens the first load. Godot 4.4 added ubershaders and pipeline precompilation to its modern renderers, and Godot 4.5 added a shader baker.

**Contents**

- 1 Cause
- 2 Pipeline caches
- 3 Precompiling and warming
- 4 Ubershaders
- 5 Shader baking
- 6 In Godot
  - 6.1 Monitoring
  - 6.2 The Compatibility renderer
- 7 See also
- 8 References

## Cause

A graphics processor cannot run shader code as written. In the description of the Godot engine's documentation, shader compilation turns the engine's GLSL source into a portable intermediate form, such as SPIR-V for the Vulkan interface. Pipeline compilation is the later step, in which the graphics driver turns that intermediate code into instructions that the particular graphics processor can run. The documentation calls this an expensive operation that the engine must complete before the graphics processor can draw anything.[1]

A pipeline holds more than shader code, so one shader can lead to dozens of pipelines or more. Compiling every possible pipeline in advance would take a long time and a great deal of memory, and the results depend on each player's hardware and driver, so they are hard to share between players. When an object first comes into view and its pipeline has not been compiled, the engine must compile it on the spot, and the frame waits. Drivers cache compiled pipelines so that a second run need not compile them again, but the cache is usually cleared when the driver is updated. Before Godot 4.4, compiling on first draw was the engine's only option, so its hitches often appeared only on a player's first playthrough.[1]

## Pipeline caches

The Vulkan interface lets a program keep its own pipeline cache. Khronos's Vulkan guide explains that creating a pipeline can be costly because the shaders are compiled at that moment, and that a `VkPipelineCache` object lets a program reuse pipelines it has already created. Its main benefit is that the program can save the cache's state to a file and use it again in later runs.[2]

Arseny Kapoulkine described how Roblox makes such a cache safe, in an article first published in July 2019 and republished by Roblox in February 2021. The program reads the cache data once it reaches a steady state, writes it to a file and passes it back when it next starts. The data begins with a header that names the graphics processor's vendor and device and a unique identifier for the cache format, and a driver is supposed to ignore data that does not match. Kapoulkine reports that some older drivers did not check the identifier and could crash on stale data, and that some did not change the identifier when the format changed. Roblox therefore adds its own header with a hash of the data and the driver version, rebuilds the cache after any driver update, and falls back to an empty cache if loading fails, rather than stopping the program.[3]

## Precompiling and warming

The most direct fix is to compile pipelines before they are needed, during loading. Godot's documentation describes pipeline precompilation at points such as loading a mesh or adding a node to the scene. Because it happens while resources load, the work can run on several background threads, during a loading screen or during play. It depends on the engine seeing every shader, mesh and rendering feature in use, so a resource loaded or a feature switched on in the middle of play can still cause a new compile.[1]

An older technique draws everything once before it matters. For renderers that cannot precompile pipelines, Godot's documentation suggests showing the materials, shaders and particle effects of a level inside the camera's view for at least one frame while the level loads. It also suggests loading a simple scene that uses the project's rendering features early, rendered off-screen behind a covering rectangle or in a viewport outside the window, and placing a hidden copy of an effect that appears during play on a node that always exists, such as the player.[1]

## Ubershaders

Godot's shaders use specialization constants, values fixed when a pipeline is compiled so that the driver can optimize the code for settings such as the lighting or shadow quality. Changing such a value normally means compiling a new pipeline. An ubershader instead reads these settings while it runs, so one general pipeline can draw in any of them. Godot compiles that general pipeline ahead of time and uses it at first, while it compiles the optimized versions in the background during play. Godot's documentation says that this greatly reduces the number of pipelines needed.[1]

## Shader baking

Shader baking compiles shaders when a game is exported rather than when it first runs. Godot 4.5's release notes describe its shader baker as an export setting that scans a project's resources and scenes for shaders and compiles them into the form that the target platform's driver uses. The release notes report a twentyfold drop in the load times of the TPS demo on Apple and Windows devices using the Metal and Direct3D 12 interfaces, and state that pipeline compilation cannot be avoided altogether, so the baker shortens the wait rather than removing it.[4]

Godot's documentation adds that the baker stores only the intermediate form (SPIR-V, DXIL or Metal's intermediate format), not the final pipeline for each driver, so it shortens the first load without fixing stutter during play. It is off by default and is turned on for each export preset. The baked shaders add a few megabytes to the exported game. Windows exports can bake for Vulkan and Direct3D 12, macOS exports for Vulkan and Metal, and Linux and Android exports for Vulkan only, and the baker does not work with the Compatibility renderer or on the web.[1]

## In Godot

Godot 4.4's ubershaders and pipeline precompilation work only in the Forward+ and Mobile renderers, which use the modern interfaces Vulkan, Direct3D 12 and Metal.[1]

### Monitoring

Godot's debugger counts the pipelines compiled in a session and the step that caused each one, and a sudden rise outside a loading screen points to a likely hitch. Pipelines for 2D drawing have no precompilation and are compiled on first draw. Mesh pipelines are compiled when a 3D mesh loads, so loading meshes on a background thread lowers stutter, and surface pipelines when an object first enters the scene, even unseen. A "draw" compile means that no ubershader was ready, which the documentation says should not happen. Specialization compiles run in the background and do not cause stutter, though many in one frame can lower the frame rate.[1]

Some rendering features change which pipelines are needed, and the engine learns of them only when it first meets them. Godot's documentation lists features such as the level of multisample antialiasing, reflection probes, motion vectors for temporal antialiasing or motion blur, lightmaps and global illumination methods, and shadow formats. Switching one of these during play causes an immediate hitch, so the documentation suggests changing them from settings screens that show a loading message.[1]

### The Compatibility renderer

Godot's Compatibility renderer uses OpenGL 3.3, OpenGL ES 3.0 or WebGL 2.0, depending on the platform. These interfaces lack what ubershaders and pipeline precompilation need, so this renderer relies on the older approach of drawing each material, shader and particle effect at least once during loading.[1]

## See also

- [[Real-time audio programming|Background/Real-time audio programming]]
- [[Android changes for game developers|Background/Android changes for game developers]]
- [[Loading worlds in the background|Background/Loading worlds in the background]]

## References

1. ["Reducing stutter from shader (pipeline) compilations"](https://docs.godotengine.org/en/stable/tutorials/performance/pipeline_compilations.html). *Godot Engine documentation*. Retrieved December 13, 2026.
2. ["Pipeline Cache"](https://docs.vulkan.org/guide/latest/pipeline_cache.html). *Vulkan Guide*. Khronos Group. Retrieved December 13, 2026.
3. Kapoulkine, Arseny (February 26, 2021). ["Creating a Robust Pipeline Cache with Vulkan"](https://about.roblox.com/newsroom/2021/02/creating-a-robust-pipeline-cache-with-vulkan). *Roblox*. Retrieved December 13, 2026.
4. ["Godot 4.5"](https://godotengine.org/releases/4.5/). *Godot Engine*. Retrieved December 13, 2026.
