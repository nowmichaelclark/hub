# Integrated laptop GPUs

---

**Integrated laptop GPUs** are graphics processors built into the same chip as the main processor, such as Intel's UHD and Iris Xe graphics and the Radeon graphics in AMD's processors. Unlike a discrete graphics card, which has its own video memory, an integrated GPU uses part of the computer's system memory, and on a laptop it also shares a power budget with the processor cores.

For a game, these limits show up most in how many pixels the GPU can draw and how much data it can move each frame. Large transparent layers such as water, mist and smoke, and effects that touch the whole screen, cost the most, because they work on many pixels and read and write memory for each of them. Lower render resolution, compact texture and render target formats, small transparent areas and a frame rate cap help, and power settings and the choice of GPU can change the speed of the same laptop a great deal.

**Contents**

- 1 Shared memory
  - 1.1 How much memory the GPU gets
  - 1.2 Fewer copies
- 2 Fill rate and bandwidth
  - 2.1 Resolution
  - 2.2 Formats and textures
- 3 Transparent layers and full-screen effects
- 4 Power and drivers
- 5 See also
- 6 References

## Shared memory

AMD's support article on desktop systems with integrated graphics explains that a part of the system memory is shared with the integrated graphics controller, unlike discrete graphics, which have video memory on the card.[1] AMD's documentation for its RDNA 3.5 processors adds that their memory is mapped rather than split into physical parts, and that because the memory is physically shared, there is no difference in speed of the kind seen with discrete GPUs.[2]

### How much memory the GPU gets

The firmware of these computers can set aside some memory for the GPU alone. AMD calls this the UMA frame buffer size, which is usually set to Auto in the BIOS and needs no change. AMD says that a larger buffer may help some games, and suggests 1 or 2 GB for such games on a system with 8 GB of RAM or more, but advises against 2 GB on a system with 4 GB, as that can harm the performance of the whole system.[1] For its RDNA 3.5 processors, AMD instead recommends a small reservation, such as 0.5 GB. Memory beyond it comes from GTT allocations, which are dynamic and not reserved for good, and which are limited by default to about half of system RAM.[2]

Windows counts the memory of a GPU in three parts: dedicated video memory, dedicated system memory, set aside from system memory, and shared system memory. The total that it lets graphics use is the smaller of two figures: 80 percent of system memory, and the larger of half of system memory and all but 16 GB of it.[3]

### Fewer copies

Direct3D 11 lets a program ask whether the hardware has a unified memory architecture (UMA), in which the processor and GPU use the same memory. Microsoft's documentation says that a program on such hardware may want more resources that the processor can reach, as UMA lets it avoid copying resource data from one place to another.[4]

## Fill rate and bandwidth

Fill rate is how fast the GPU can draw pixels. Godot's guide to GPU optimization gives a test: turn off V-Sync and compare the frame rate in a large window with that in a small one. If the small window is much faster, fill rate is at least part of the limit. The guide calls the drawing of a pixel more than once overdraw.[5]

### Resolution

Godot's documentation calls the scale of the 3D render resolution one of the most direct ways to change how much a scene asks of the GPU. In a scene limited by the GPU rather than the processor, a lower scale can improve speed a great deal. The scale applies to each axis, so half the scale draws a quarter as many pixels per frame. The documentation adds that resolution scaling does not replace lower graphics settings on weak hardware, and that on very slow GPUs the FSR 1.0 upscaler may cost too much to be better than plain bilinear scaling.[6]

### Formats and textures

Intel's optimization guides for its integrated graphics advise against unneeded channels and higher-precision data formats in render targets, and advise using as few render targets as possible and combining them where possible. The Xe-LP guide lists up to 96 execution units, twice the memory bandwidth and double-rate math at 16-bit precision for this GPU, and suggests lower precision where possible.[7][8] Godot's guide says that reading textures is costly, above all when a pixel reads from several of them, and that the main aim of texture compression is to cut the bandwidth between memory and the GPU.[5]

## Transparent layers and full-screen effects

Godot's GPU guide explains why transparent objects are bad for fill rate. Opaque objects can usually make use of the depth buffer by writing to it first, but transparent objects usually cannot rely on the depth buffer. They have to be drawn from back to front, and each one is drawn even where another transparent object covers it later. The cost is highest where several transparent objects overlap, so the guide suggests keeping transparent areas as small as possible. It also says that post-processing effects and shadows can cost a lot of pixel shading.[5]

Intel's Gen11 guide suggests skipping blending where a pixel's alpha value is zero, using as little stencil and blending as possible when multisample antialiasing is on, and studying the overdraw view of a frame. It recommends antialiasing done as a compute-shader post-process, such as Intel's CMAA 2.0, and suggests drawing the user interface to an off-screen buffer and combining it with the scene, as the interface usually changes much more slowly than the game world.[8]

## Power and drivers

Intel's guides point out that on mobile platforms the processor and GPU share one power budget, and the system balances their frequencies by activity, so less work on the processor can free power for the GPU, and the other way round. Running at 30 Hz instead of 60 Hz can save a lot of power.[7][8] On battery, the Gen11 guide suggests scaling the resolution, capping the frame rate or lowering quality settings.[8]

The GPU also lowers its own power state, and with it its clock speeds, when it has little to do. Godot's class reference warns that this can make measured GPU times rise when a frame rate cap keeps the load low, and that the driver settings can override it at the cost of more power. It also says that a dedicated GPU is usually much faster than an integrated one of the same generation, but not always, so a game should let players change settings that it picks from the GPU type.[9] On Windows, the Graphics settings page sets which GPU each program uses.[10]

## See also

- [[Profiling Godot on a laptop GPU|Background/Profiling Godot on a laptop GPU]]
- [[Godot's Mobile renderer and draw calls|Background/Godot's Mobile renderer and draw calls]]
- [[Caches on budget ARM chips|Background/Caches on budget ARM chips]]
- [[Particles on a budget|Background/Particles on a budget]]
- [[Shadow maps|Background/Shadow maps]]
- [[Measuring small speed changes|Background/Measuring small speed changes]]
- [[Depth testing and overdraw|Background/Depth testing and overdraw]]

## References

1. ["Configuring UMA Frame Buffer Size on Desktop Systems with Integrated Graphics"](https://www.amd.com/en/resources/support-articles/faqs/pa-280.html). AMD support article PA-280. AMD. Last updated February 29, 2024. Retrieved December 15, 2026.
2. ["AMD RDNA3.5 system optimization"](https://rocm.docs.amd.com/en/latest/how-to/system-optimization/rdna3-5.html). *AMD ROCm documentation*. AMD. Retrieved December 15, 2026.
3. ["Calculating graphics memory"](https://learn.microsoft.com/en-us/windows-hardware/drivers/display/calculating-graphics-memory). *Windows driver documentation*. Microsoft Learn. Retrieved December 15, 2026.
4. ["Unified memory architecture"](https://learn.microsoft.com/en-ca/Windows/win32/direct3d11/unified-memory-architecture). *Direct3D 11 documentation*. Microsoft Learn. Retrieved December 15, 2026.
5. ["GPU optimization"](https://docs.godotengine.org/en/4.4/tutorials/performance/gpu_optimization.html). *Godot Engine documentation* (4.4). Retrieved December 15, 2026.
6. ["Resolution scaling"](https://docs.godotengine.org/en/4.4/tutorials/3d/resolution_scaling.html). *Godot Engine documentation* (4.4). Retrieved December 15, 2026.
7. ["Intel Processor Graphics Xe-LP API Developer and Optimization Guide"](https://www.intel.com/content/www/us/en/developer/articles/guide/lp-api-developer-optimization-guide.html). Intel. Updated March 31, 2023. Retrieved December 15, 2026.
8. ["Developer and Optimization Guide for Intel Processor Graphics Gen11 API"](https://www.intel.com/content/www/us/en/developer/articles/guide/developer-and-optimization-guide-for-intel-processor-graphics-gen11-api.html). Intel. Updated August 3, 2021. Retrieved December 15, 2026.
9. ["RenderingServer.xml"](https://github.com/godotengine/godot/blob/4.4-stable/doc/classes/RenderingServer.xml). *Godot* class reference source (4.4-stable). GitHub. Retrieved December 15, 2026.
10. Ho, Wendy (January 19, 2023). ["Navigating the Redesigned Graphics Settings page"](https://devblogs.microsoft.com/directx/navigating-the-redesigned-graphics-settings-page). *DirectX Developer Blog*. Microsoft. Retrieved December 15, 2026.
