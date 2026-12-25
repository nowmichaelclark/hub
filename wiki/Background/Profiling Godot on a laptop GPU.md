# Profiling Godot on a laptop GPU

---

**Profiling Godot on a laptop GPU** covers how to find where the time of a frame goes in a Godot 4 3D game on a laptop, and whether the main processor (CPU) or the graphics processor (GPU) sets the frame rate. Godot has a built-in profiler and a set of performance monitors, it can report the CPU and GPU time of each rendered frame from code, and its command line has options that print a GPU profile, turn off V-Sync and pick one GPU out of several.

Outside the engine, graphics debuggers such as RenderDoc and Intel Graphics Performance Analyzers capture a frame and show each command in it, and Vulkan timestamp queries let a program time work on the GPU itself. On a laptop with an integrated and a dedicated GPU, a test is only useful if the game runs on the GPU in question, so the choice of GPU comes first. A frame rate capped by V-Sync can hide how much spare time a frame has, while Godot's measured render times stay accurate under such a cap.

**Contents**

- 1 The built-in profiler
- 2 Monitors
- 3 Render times from code
- 4 Command-line options
- 5 Vulkan timestamp queries
- 6 Frame capture tools
  - 6.1 RenderDoc
  - 6.2 Intel Graphics Performance Analyzers
- 7 Choosing the GPU
- 8 CPU-bound or GPU-bound
- 9 See also
- 10 References

## The built-in profiler

Godot's profiler is a tab of the Debugger panel in the editor. It is off by default, because profiling is costly: it has to measure everything that happens in the game and report it back to the debugger. After the game starts, the user clicks Start, or ticks Autostart to begin on the next run. The profiler shows frame time, which is the time Godot takes to run all the logic for one image and includes rendering; physics time, the time taken by physics updates such as `_physics_process`; and idle time, the time for other logic. Script functions appear below these engine parts. For each function, the Inclusive view counts the time of the calls it makes, and the Self view counts only the function's own body, which helps to show which function is really slow. The profiler does not support C# scripts.[1]

Godot's guide to CPU optimization warns that recording these measurements can slow a project down considerably, and that time spent waiting for the built-in servers may not be counted, which it calls a known bug. For more detail it points to external profilers that can look inside the engine's own code, such as Callgrind, part of Valgrind. In its Callgrind example a large share of CPU time was spent in the graphics driver. To time one function by hand, the guide reads `Time.get_ticks_usec()` before and after it and suggests running the function 1,000 times or more, to average out timer error and scheduling noise.[2]

## Monitors

The performance monitors, also readable from code through the `Performance` class, include the frames rendered in the last second, which is updated only once per second, the time to complete one frame and one physics frame, in seconds, and the number of objects, primitives and draw calls in the last rendered frame. Another monitor reports the video memory in use, for textures, vertex data and other allocations together.[3]

## Render times from code

A game can turn on render time measurement for a viewport with `RenderingServer.viewport_set_measure_render_time()`. After that, `viewport_get_measured_render_time_cpu()` returns the CPU time, in milliseconds, of the rendering work for the last frame, without scripts or other engine parts, and `viewport_get_measured_render_time_gpu()` returns the GPU time. The full figure is the sum over all viewports drawn in the frame, plus `get_frame_setup_time_cpu()` for the CPU. Unlike the frames-per-second count, these values stay accurate when the frame rate is capped by V-Sync or by `Engine.max_fps`.[4]

The class reference adds a warning for the GPU time. When the GPU has little to do for a while, it lowers its power state and with it the core and memory clock speeds, so the reported GPU time can rise when a frame rate cap keeps the load low. This can be changed in the graphics driver settings, at the cost of more power.[4] At a lower level, the `RenderingDevice` class can place named timestamp markers with `capture_timestamp()`, and it reports the CPU and GPU time of each marked rendering step.[5]

## Command-line options

Godot's command line has several options that help with profiling, and all of the ones below work in the editor and in both debug and release export templates. `--gpu-profile` shows a GPU profile of the tasks that took the most time while a frame was rendered. `--print-fps` prints the frame rate to standard output. `--disable-vsync` turns V-Sync off even when the project settings turn it on, though it does not override V-Sync that the driver enforces. `--frame-delay` adds a delay to each frame to simulate a high CPU load, and `--gpu-validation` turns on the graphics API's validation layers for debugging.[6]

## Vulkan timestamp queries

The Vulkan graphics API has timestamp queries, which time the execution of commands on the GPU. A program creates a query pool, resets it in the command buffer and writes a timestamp with `vkCmdWriteTimestamp`, which also acts like a barrier on the commands sent before it. The results are read after the command buffer has run, with `vkGetQueryPoolResults`, or copied into a buffer. The device's `timestampPeriod` limit gives the number of nanoseconds per tick of a timestamp value, and a value above zero shows that the device supports timestamps. If `timestampComputeAndGraphics` is false, the program must also check that the queue it uses supports them. The Khronos sample that explains this notes that not all pipeline stages give proper results, and that waiting for the results can cause stalls, so it suggests checking whether they are ready instead.[7]

## Frame capture tools

### RenderDoc

RenderDoc is a graphics debugger. It launches the program to be tested, and the next frame after the user presses the capture key, F12 or Print Screen, is captured. Its Event Browser steps through the events of that frame, its Texture Viewer shows textures and render targets, and its Pipeline State window lists every part of the graphics pipeline's state. Only a 64-bit build of RenderDoc can capture a 64-bit program.[8] It supports Vulkan 1.3, Direct3D 11 and 12, OpenGL 3.2 and later and OpenGL ES 2.0 to 3.2. Its FAQ describes it as a tool made for debugging rather than profiling, and says that timings change while RenderDoc is active.[9]

### Intel Graphics Performance Analyzers

Intel Graphics Performance Analyzers (GPA) is a set of four tools for the analysis of graphics performance, which runs on Windows hosts. Graphics Monitor sets the options and captures frames, streams and traces; System Analyzer shows CPU, GPU and graphics API metrics in real time; Graphics Trace Analyzer shows how the program runs on the CPU and GPU; and Graphics Frame Analyzer looks at captured frames, their API calls and resources. Direct3D and Vulkan are fully supported, while on Windows the OpenGL support is limited to trace mode.[10]

## Choosing the GPU

On a laptop with two GPUs, Godot's `--gpu-index` option makes it use a given device, and running with `--verbose` lists the devices that are available.[6] From code, `RenderingServer.get_video_adapter_name()` returns the name of the GPU in use and `get_video_adapter_type()` its type. The class reference says that a dedicated GPU is usually much faster than an integrated one of the same generation, but not always, so a game that sets its graphics options from the type should let the player change them. With the OpenGL driver the type is always reported as "other".[4] The `RenderingDevice` reference adds that on Android and iOS the device is always reported as integrated.[5]

Windows also has its own GPU choice. On a system with several discrete or external GPUs, its Graphics settings page sets the default GPU for programs that need high graphics performance, and it can set a GPU preference for each program, which overrides the system-wide setting.[11]

## CPU-bound or GPU-bound

A frame is GPU-bound when the GPU sets its length, and CPU-bound when the CPU does. Intel's GPA cookbook tells them apart from the trace of the GPU's hardware queue. In a GPU-bound program, the hardware queue is busy all the time with no gaps, and the longer command buffers take to run, the more GPU-bound the program is. In a CPU-bound program, the hardware queue is small and has gaps, so the GPU is idle most of the time. When both queues have gaps and the frame time is shorter than the V-Sync interval, the program is limited by V-Sync. When several graphics programs share the GPU, the cookbook says that the case cannot be told apart reliably.[12]

Android's guide to game performance gives a frame budget of 33.33 milliseconds for 30 frames per second. As a rough rule for Android devices, it treats a game as GPU-bound when GPU use is above 90 percent, and as CPU-bound when the frame rate and GPU use are low while CPU use is above 15 percent.[13] For a Godot scene, the GPU optimization guide suggests turning off V-Sync and comparing the frame rate in a large window with that in a very small one. A large gain in the small window shows that fill rate, the number of pixels drawn, is the limit.[14]

## See also

- [[Godot's Mobile renderer and draw calls|Background/Godot's Mobile renderer and draw calls]]
- [[Shader compilation stutter|Background/Shader compilation stutter]]
- [[Threads on phones|Background/Threads on phones]]
- [[Drawing only what changed|Background/Drawing only what changed]]
- [[Software Vulkan drivers|Background/Software Vulkan drivers]]
- [[Measuring small speed changes|Background/Measuring small speed changes]]
- [[Fast processor code in Rust|Background/Fast processor code in Rust]]

## References

1. ["The Profiler"](https://docs.godotengine.org/en/4.4/tutorials/scripting/debug/the_profiler.html). *Godot Engine documentation* (4.4). Retrieved December 15, 2026.
2. ["CPU optimization"](https://docs.godotengine.org/en/4.4/tutorials/performance/cpu_optimization.html). *Godot Engine documentation* (4.4). Retrieved December 15, 2026.
3. ["Performance.xml"](https://github.com/godotengine/godot/blob/4.4-stable/doc/classes/Performance.xml). *Godot* class reference source (4.4-stable). GitHub. Retrieved December 15, 2026.
4. ["RenderingServer.xml"](https://github.com/godotengine/godot/blob/4.4-stable/doc/classes/RenderingServer.xml). *Godot* class reference source (4.4-stable). GitHub. Retrieved December 15, 2026.
5. ["RenderingDevice.xml"](https://github.com/godotengine/godot/blob/4.4-stable/doc/classes/RenderingDevice.xml). *Godot* class reference source (4.4-stable). GitHub. Retrieved December 15, 2026.
6. ["Command line tutorial"](https://docs.godotengine.org/en/4.4/tutorials/editor/command_line_tutorial.html). *Godot Engine documentation* (4.4). Retrieved December 15, 2026.
7. ["Timestamp queries"](https://docs.vulkan.org/samples/latest/samples/api/timestamp_queries/README.html). *Vulkan Samples*. Khronos Group. Retrieved December 15, 2026.
8. ["Quick Start"](https://renderdoc.org/docs/getting_started/quick_start.html). *RenderDoc documentation*. Retrieved December 15, 2026.
9. ["FAQ"](https://renderdoc.org/docs/getting_started/faq.html). *RenderDoc documentation*. Retrieved December 15, 2026.
10. ["Intel Graphics Performance Analyzers"](https://www.intel.com/content/www/us/en/docs/gpa/get-started-guide/2025-1/overview.html). *Intel GPA Get Started Guide* (2025.1). Intel. Retrieved December 15, 2026.
11. Ho, Wendy (January 19, 2023). ["Navigating the Redesigned Graphics Settings page"](https://devblogs.microsoft.com/directx/navigating-the-redesigned-graphics-settings-page). *DirectX Developer Blog*. Microsoft. Retrieved December 15, 2026.
12. ["Identify Basic GPU-CPU Bound Scenarios"](https://www.intel.com/content/www/us/en/docs/gpa/cookbook/2025-1/identify-basic-gpu-cpu-bound-scenarios.html). *Intel GPA Cookbook* (2025.1). Intel. March 13, 2025. Retrieved December 15, 2026.
13. ["Analyze and optimize game performance"](https://developer.android.com/games/optimize/gameperformance). *Android Developers*. Google. Retrieved December 15, 2026.
14. ["GPU optimization"](https://docs.godotengine.org/en/4.4/tutorials/performance/gpu_optimization.html). *Godot Engine documentation* (4.4). Retrieved December 15, 2026.
