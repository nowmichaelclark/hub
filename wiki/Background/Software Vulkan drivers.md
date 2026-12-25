# Software Vulkan drivers

---

A **software Vulkan driver** is a graphics driver that draws on the main processor instead of a graphics card. A game that uses the Vulkan graphics interface cannot tell the difference, apart from the speed. Such drivers make it possible to run a 3D game and take pictures of it on a machine without a graphics card, such as a build server or a cloud container. The two best-known ones are lavapipe, a part of the Mesa project, and SwiftShader, from Google.

The pictures are real output of the game's own shaders, so they show missing objects, wrong colors and broken materials. They do not show the speed on a graphics card, and they do not show faults of one vendor's driver. Small differences from the picture of a real card are normal, because the Vulkan standard does not ask for the same pixels everywhere. Mistakes in a shader, such as a read past the end of an array, can end the program on such a driver and pass unnoticed on a card.

**Contents**

- 1 Lavapipe
- 2 SwiftShader
- 3 Choice of driver
- 4 Screens and headless mode
- 5 Differences from a graphics card
  - 5.1 Pixels
  - 5.2 Speed
  - 5.3 Reads outside an array
- 6 Uses in testing
- 7 See also
- 8 References

## Lavapipe

Dave Airlie started lavapipe in 2020 under the name Vallium. It turns shaders into machine code for the processor with LLVM, a set of compiler parts. It runs on Linux, Windows, macOS and Android, and most Linux distributions include it. Lavapipe passed the official tests for Vulkan 1.3 in 2022. In February 2025, it offered all the core extensions of Vulkan 1.4 but had not been submitted for the 1.4 tests.[1]

It shares its base with LLVMpipe, Mesa's software driver for OpenGL. The documentation of LLVMpipe says that shaders, the filling of triangles and the vertex work all become machine code, and that the driver uses up to 32 processor cores.[2] The variable `LP_NUM_THREADS` sets the number of threads. The default is the number of cores, and zero turns threads off.[3]

## SwiftShader

SwiftShader is Google's processor-based version of Vulkan 1.3. Its libraries stand in for the graphics driver, and a program can load them directly or through the usual Vulkan loader.[4] A talk on lavapipe in 2025 gave one comparison: in the vkmark test on a Ryzen 6850U laptop processor, lavapipe was 42 percent faster than SwiftShader.[1] The speaker works on lavapipe.

## Choice of driver

Vulkan programs do not talk to a driver directly. A small library, the loader, finds the installed drivers through short JSON files and passes the calls on. The variable `VK_DRIVER_FILES` names the files that the loader should use, so a test can force the software driver even when a real card is present. It replaces the older name `VK_ICD_FILENAMES`, which is deprecated.[3]

Mesa has a variable of its own, `MESA_VK_DEVICE_SELECT`, which lists the devices or picks one.[3] In Godot, `--gpu-index` picks a device by number, and `--verbose` prints the list.[5] The name of the device in the log shows which driver drew a picture, and a test can check that name before it trusts the result.

## Screens and headless mode

Godot's `--headless` mode turns off all rendering, so it cannot make pictures.[6] It suits tests of logic, physics and loading. For pictures, the engine needs a real display driver. On a server without a screen, a virtual screen such as Xvfb can take its place. The engine then opens a normal window that nobody sees.

`--fixed-fps` gives each frame the same length of game time and cuts the link to the real clock.[5] On a slow software driver, this matters: without it, a game that draws four frames each second moves its objects in large steps.

## Differences from a graphics card

### Pixels

The Vulkan specification states that it is not pixel exact. Two different drivers may give slightly different pixels for the same commands. For one driver, the rules are strict: the same commands from the same state must give the same result, except for shaders that write to buffers or images. The specification names testing as one reason for this rule.[7]

Pictures from a software driver should therefore be compared with earlier pictures from the same driver, and not with those of a graphics card. [[Comparing rendered images|Background/Comparing rendered images]] describes how such a comparison works.

### Speed

Times from a software driver say little about a graphics card. The processor does the work of thousands of small parallel units, so the balance between the parts of a frame is different. Counts still carry over. The number of draw calls, objects and triangles comes from the game and not from the driver, and Godot reports them through its monitors, as [[Profiling Godot on a laptop GPU|Background/Profiling Godot on a laptop GPU]] explains.

Shaders are compiled when they are first needed, on a software driver too. Mesa keeps compiled shaders in a cache folder, which `MESA_SHADER_CACHE_DIR` can move.[3] A build server that keeps this folder between runs saves the work.

### Reads outside an array

A shader can ask for an element past the end of an array. Vulkan has a feature called robust buffer access, which makes such reads safe. Every driver must offer it, but a program must turn it on. Without it, the result is undefined, and the driver may even end the program.[8] A graphics card often returns zero or some other data, so the fault stays hidden. A software driver reads ordinary memory of the process, where a bad address can stop the program at once.

A crash inside a software driver is therefore often a sign of a fault in a shader rather than in the driver. The robust feature covers buffers only, not images, and it can cost speed.[8] A safe shader limits every index before it reads, even when a later step would throw the value away.

## Uses in testing

The lavapipe talk lists the common uses: a fallback when there is no graphics card, virtual and cloud machines, automatic tests on build servers, and new Vulkan functions that no vendor supports yet. It also names one use for finding faults. If a picture is wrong on a card and right on the software driver, the driver of the card may be at fault, and if both are wrong, the program probably is.[1]

Validation layers find another class of mistakes. They check that a program uses Vulkan correctly, and Godot turns them on with `--gpu-validation`. A second option, `--gpu-abort`, stops the engine at the first error. The layers must be installed separately, and they slow the program down.[9] They do not need a graphics card, so a build server can run them together with a software driver.

## See also

- [[Automated testing of 3D games|Background/Automated testing of 3D games]]
- [[Shader compilation stutter|Background/Shader compilation stutter]]
- [[Building a Rust GDExtension in CI|Background/Building a Rust GDExtension in CI]]
- [[GPU driver quirks on Android|Background/GPU driver quirks on Android]]

## References

1. Fryzek, Lucas (February 13, 2025). ["Current State of Lavapipe: Mesa's Software Renderer for Vulkan"](https://www.slideshare.net/slideshow/current-state-of-lavapipe-mesa-s-software-renderer-for-vulkan/276099337). Slides from Vulkanised 2025. Igalia. Retrieved December 25, 2026.
2. ["LLVMpipe"](https://docs.mesa3d.org/drivers/llvmpipe.html). *Mesa documentation*. Retrieved December 25, 2026.
3. ["Environment Variables"](https://docs.mesa3d.org/envvars.html). *Mesa documentation*. Retrieved December 25, 2026.
4. ["README"](https://github.com/google/swiftshader/blob/master/README.md). *SwiftShader*. GitHub. Retrieved December 25, 2026.
5. ["Command line tutorial"](https://docs.godotengine.org/en/stable/tutorials/editor/command_line_tutorial.html). *Godot Engine documentation*. Read from its source in the godot-docs repository, branch 4.7. Retrieved December 25, 2026.
6. ["RenderingServer.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/RenderingServer.xml). *Godot Engine class reference* (4.7.1). Retrieved December 25, 2026.
7. ["Invariance"](https://docs.vulkan.org/spec/latest/appendices/invariance.html). *Vulkan Specification*. Khronos Group. Retrieved December 25, 2026.
8. ["Robustness"](https://docs.vulkan.org/guide/latest/robustness.html). *Vulkan Guide*. Khronos Group. Retrieved December 25, 2026.
9. ["Validation layers"](https://docs.godotengine.org/en/stable/engine_details/development/debugging/vulkan/vulkan_validation_layers.html). *Godot Engine documentation*. Read from its source in the godot-docs repository, branch 4.7. Retrieved December 25, 2026.

*Categories: Graphics software | Vulkan | Software testing*
