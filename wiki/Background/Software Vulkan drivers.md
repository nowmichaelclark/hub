# Software Vulkan drivers

---

A **software Vulkan driver** is a graphics driver that draws on the main processor instead of a graphics card. It takes the place of the card's own driver, so a game that uses the Vulkan graphics interface can run on it. Such drivers make it possible to run a 3D game and take pictures of it on a machine without a graphics card, such as a build server or a cloud machine. Two such drivers are lavapipe, a part of the Mesa project, and SwiftShader, from Google.

A picture from a software driver can differ slightly from the picture of a real card, because the Vulkan standard does not ask for the same pixels everywhere. A software driver is also slow, and the documentation of Vulkan calls such drivers too slow for playing games. A shader that reads past the end of a buffer has no defined result, so such a mistake can stay hidden with one driver and end the program with another.

**Contents**

- 1 Lavapipe
- 2 SwiftShader
- 3 Choice of driver
- 4 Screens and headless mode
- 5 Differences from a graphics card
  - 5.1 Pixels
  - 5.2 Speed
  - 5.3 Reads outside a buffer
- 6 Uses in testing
- 7 See also
- 8 References

## Lavapipe

Dave Airlie started lavapipe in 2020 under the name Vallium. It turns shaders into machine code for the processor with LLVM, a set of compiler parts. It runs on Linux, Windows, macOS and Android, and Linux distributions usually include it. Lavapipe passed the official tests for Vulkan 1.3 in 2022. In February 2025, it offered all the core extensions of Vulkan 1.4 but had not been submitted for the 1.4 tests.[1]

It is built on LLVMpipe, another software driver of Mesa.[2] The documentation of LLVMpipe says that shaders, the filling of triangles and the vertex work all become machine code, and that the driver uses up to 32 processor cores.[3] The variable `LP_NUM_THREADS` sets the number of threads. The default is the number of cores, and zero turns threads off.[4]

## SwiftShader

SwiftShader is a processor-based version of Vulkan 1.3. Its libraries stand in for the graphics driver, and a program can load them directly or through the usual Vulkan loader.[5] It was developed by Google.[6] A talk on lavapipe in 2025 gave one comparison: in the vkmark test on a Ryzen 6850U processor, lavapipe was 42 percent faster than SwiftShader. The speaker, Lucas Fryzek, is one of the people who work on lavapipe.[1]

## Choice of driver

A library called the loader connects a Vulkan program with the installed drivers.[7] The variable `VK_DRIVER_FILES` makes the loader use only the drivers that the named JSON files describe, so a test can force the software driver even when a real card is present. It replaces the older name `VK_ICD_FILENAMES`, which is deprecated.[4] If both are set, the new name wins. Several files are separated by a colon on Linux and by a semicolon on Windows. A second variable, `VK_ADD_DRIVER_FILES`, adds drivers to the installed ones instead of replacing them, but the loader does not read it when one of the other two names is set. The loader ignores these variables in a program that runs with raised rights, such as one started as an administrator.[8]

Mesa has a variable of its own, `MESA_VK_DEVICE_SELECT`, which lists the devices or picks one.[4] In Godot, `--gpu-index` picks a device by number in the Forward+ and Mobile renderers, and `--verbose` prints the list.[9] A script can read the name of the device with `get_video_adapter_name`, which shows which driver draws the pictures.[10]

## Screens and headless mode

Godot's `--headless` mode turns off all rendering and all windows, so it cannot make pictures.[10] The documentation calls it useful for servers and for running scripts.[9]

On a Linux server without a screen, a virtual screen can take the place of a real one. Xvfb is a version of the X window server that needs no display hardware and keeps its picture in ordinary memory. Programs that need an X server can then run although no screen shows them.[11] X11, the system that Xvfb provides, is one of the two display systems that Godot supports on Linux. The other is Wayland.[12]

The option `--fixed-fps` sets a fixed number of frames per second and cuts the link to the real clock.[9] Each frame then stands for the same length of game time, however long the driver needs to draw it.

## Differences from a graphics card

### Pixels

The Vulkan specification states that it is not pixel exact, so two different drivers may give different pixels for the same commands. For one driver, the rules are strict: the same commands from the same state must give the same result. Shaders with side effects, such as writes to memory, are an exception. The specification names testing as one reason for this rule.[13]

A tutorial from Khronos, the group behind Vulkan, warns that a pixel comparison can report a false fault when a different driver changes a color slightly.[6] A reference picture is therefore safest with the driver that made it. [[Comparing rendered images|Background/Comparing rendered images]] describes how such a comparison works.

### Speed

The Khronos tutorial calls software drivers too slow for playing games.[6] A test can still read other figures from them. Godot reports the number of draw calls, objects and triangles in a frame.[10] [[Profiling Godot on a laptop GPU|Background/Profiling Godot on a laptop GPU]] covers these numbers.

Mesa keeps compiled shaders in a cache folder on disk. The variable `MESA_SHADER_CACHE_DIR` can move this folder, and `MESA_SHADER_CACHE_DISABLE` turns the cache off.[4]

### Reads outside a buffer

A shader can ask for data past the end of a buffer, a block of memory that the program gave it. Without protection, the result is undefined, and the driver may even end the program. Vulkan has a feature called robust buffer access, which sets rules for such reads. Every driver must support it, but it works only when the program turns it on. It covers buffers only and not images, and it can cost speed.[14] Godot 4.7.1 leaves it off.[15]

Undefined means that each driver may act in its own way. The same mistake can go unnoticed on one driver and end the program on another, so a crash on a software driver can come from a fault in a shader and not in the driver.

## Uses in testing

The lavapipe talk lists several uses: a fallback when there is no graphics card, virtual and cloud machines, automatic tests on build servers, and new Vulkan functions that no hardware supports yet. It also recommends a second driver as a way to tell a fault in the program from a fault in a driver.[1] The Khronos tutorial recommends software drivers for build servers because their results are repeatable.[6]

Validation layers find another class of mistakes. They check that a program uses Vulkan correctly, and Godot turns them on with `--gpu-validation`.[16] A second option, `--gpu-abort`, stops the engine at the first error. It works only in the editor and in debug export templates.[9] The layers must be installed separately, and they slow the program down.[16]

## See also

- [[Automated testing of 3D games|Background/Automated testing of 3D games]]
- [[Shader compilation stutter|Background/Shader compilation stutter]]
- [[Building a Rust GDExtension in CI|Background/Building a Rust GDExtension in CI]]
- [[GPU driver quirks on Android|Background/GPU driver quirks on Android]]
- [[Native crashes|Background/Native crashes]]

## References

1. Fryzek, Lucas (February 13, 2025). ["Current State of Lavapipe: Mesa's Software Renderer for Vulkan"](https://www.slideshare.net/slideshow/current-state-of-lavapipe-mesa-s-software-renderer-for-vulkan/276099337). Slides from Vulkanised 2025. Igalia. Retrieved December 25, 2026.
2. ["Source Code Tree"](https://docs.mesa3d.org/sourcetree.html). *Mesa documentation*. Retrieved December 25, 2026.
3. ["LLVMpipe"](https://docs.mesa3d.org/drivers/llvmpipe.html). *Mesa documentation*. Retrieved December 25, 2026.
4. ["Environment Variables"](https://docs.mesa3d.org/envvars.html). *Mesa documentation*. Retrieved December 25, 2026.
5. ["README"](https://github.com/google/swiftshader/blob/master/README.md). *SwiftShader*. GitHub. Retrieved December 25, 2026.
6. ["CI/CD Render Validation"](https://docs.vulkan.org/tutorial/latest/ML_Inference/Desktop_Applications/04_ci_render_validation.html). *Vulkan Tutorial*. Khronos Group. Retrieved December 25, 2026.
7. ["Loader"](https://docs.vulkan.org/guide/latest/loader.html). *Vulkan Guide*. Khronos Group. Retrieved December 25, 2026.
8. ["Driver interface to the Vulkan Loader"](https://github.com/KhronosGroup/Vulkan-Loader/blob/main/docs/LoaderDriverInterface.md). *Vulkan-Loader documentation*. Khronos Group. GitHub. Retrieved December 26, 2026.
9. ["Command line tutorial"](https://docs.godotengine.org/en/stable/tutorials/editor/command_line_tutorial.html). *Godot Engine documentation*. Read from its source in the godot-docs repository, branch 4.7. Retrieved December 25, 2026.
10. ["RenderingServer.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/RenderingServer.xml). *Godot Engine class reference* (4.7.1). Retrieved December 25, 2026.
11. ["Xvfb(1)"](https://man.archlinux.org/man/Xvfb.1). *Arch manual pages*. X.Org manual for xorg-server. Retrieved December 25, 2026.
12. ["DisplayServer.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/DisplayServer.xml). *Godot Engine class reference* (4.7.1). Retrieved December 25, 2026.
13. ["Invariance"](https://docs.vulkan.org/spec/latest/appendices/invariance.html). *Vulkan Specification*. Khronos Group. Retrieved December 25, 2026.
14. ["Robustness"](https://docs.vulkan.org/guide/latest/robustness.html). *Vulkan Guide*. Khronos Group. Retrieved December 25, 2026.
15. ["drivers/vulkan/rendering_device_driver_vulkan.cpp"](https://github.com/godotengine/godot/blob/4.7.1-stable/drivers/vulkan/rendering_device_driver_vulkan.cpp). *Godot* source (4.7.1-stable). GitHub. Retrieved December 26, 2026.
16. ["Validation layers"](https://docs.godotengine.org/en/stable/engine_details/development/debugging/vulkan/vulkan_validation_layers.html). *Godot Engine documentation*. Read from its source in the godot-docs repository, branch 4.7. Retrieved December 25, 2026.
