# GPU driver quirks on Android

Android phones run OpenGL ES through the driver of their graphics processor's vendor, such as Qualcomm for Adreno chips, Arm for Mali chips and Imagination for PowerVR chips, and these drivers have bugs of their own. The Chromium browser project keeps a list of known driver bugs and turns on a workaround for each one when it finds the driver that has it. Shader precision is a second source of surprises: a phone may use fewer bits for numbers in a shader than a desktop computer does, and a shader that looks right on a desktop can draw wrong on a phone. Limits and extensions also vary from device to device. Google is moving Android towards ANGLE, which runs OpenGL ES on top of Vulkan, to standardize Android's OpenGL ES implementation.

**Contents**
- 1 A list of known bugs
- 2 Shader precision
- 3 Limits and extensions
- 4 ANGLE
- 5 See also
- 6 References

## A list of known bugs

Chromium, the open-source project behind Chrome, keeps a list of GPU driver bugs in its source code. Each entry names a bug, the operating system and the driver's vendor or renderer string that it applies to, and the workaround that Chromium turns on for it. In December 2026 the list held 225 entries, 75 of them for Android.[1]

The Android entries show the kinds of bugs that drivers have:[1]
- **Crashes:** some Adreno drivers crash on code that initializes variables in loops, so Chromium avoids such loops. Very large instanced draw calls crash some Adreno 3xx drivers, and some Adreno 4xx and 5xx drivers often crash in `glProgramBinary`.
- **Lost work:** the Adreno 420 driver drops draw calls after a framebuffer is invalidated, and loses the contents of a framebuffer's attachments when a bound framebuffer is deleted.
- **Shaders that fail:** programs fail on the PowerVR GX6250 and G6200 drivers when a vertex shader does not set `gl_Position`, so Chromium sets it at the start of every vertex shader.
- **Wrong limits:** Chromium limits PowerVR GPUs to 13 texture image units, and rounds the size of a uniform buffer range down to a multiple of 4 on Adreno GPUs.
- **Timing:** on Qualcomm drivers, the first draw from an idle state is slow, so Chromium wakes the GPU before drawing.
- **Recovery:** after a lost context, recovery often fails on PowerVR Rogue GE8 GPUs and on Adreno GPUs, so Chromium exits the GPU process instead of trying to recover.

## Shader precision

Shaders on OpenGL ES and WebGL declare a precision for their numbers. Mozilla's WebGL guide gives the minimum each precision must offer. In WebGL 2, `highp` behaves like a 32-bit IEEE float, `mediump` like a 16-bit float, with a range of about plus or minus 16,384 and about three decimal digits of precision, and `lowp` like a 10-bit fixed-point number between −2 and 2. In WebGL 1, `highp` is only required to be about a 24-bit float.[2]

The guide warns that using `highp` in fragment shaders without a check will stop some older mobile hardware from running the content. `mediump` works there but often draws corrupted pictures on phones for lack of precision, while the same shader looks correct on a typical desktop computer. It suggests checking `GL_FRAGMENT_PRECISION_HIGH` and using `highp` only where it is defined. A 32-bit integer passed between shaders needs `highp`, or it works on desktops but not on Android.[2]

## Limits and extensions

Mozilla's guide advises checking every extension before using it and treating it as optional, because the extensions available depend on the browser and the device. It lists the limits that effectively all systems support, such as textures of 4,096 pixels on a side and 8 texture image units in a fragment shader, and warns that a desktop that supports textures of 16,384 pixels does not show what a weaker device can do. No compressed texture format works everywhere in WebGL 1: desktops have S3TC, Android phones ETC1 and iOS devices PVRTC. Many systems support 32-bit float textures but fail when one is attached to a framebuffer.[2]

## ANGLE

ANGLE is a project that implements OpenGL ES on top of Vulkan. From Android 15, Android includes ANGLE as an optional layer for running OpenGL ES, and Google says that the move standardizes Android's OpenGL ES implementation for better compatibility and sometimes better performance. Developers can turn ANGLE on for their own app with two adb commands to test it on many phones. From Android 17, an app can ask in its manifest to prefer ANGLE, though the vendor's driver is used when ANGLE cannot be.[3]

Google's plan gives ANGLE for testing in 2025, most OpenGL ES sessions on most new devices running through ANGLE in 2026, ANGLE as the default OpenGL ES driver on most new devices in 2027, and all OpenGL ES on most new devices through ANGLE in 2028. Google says it will keep supporting OpenGL ES on all devices, but recommends Vulkan for new projects.[3]

## See also

- [[Low-end Android as a target|Background/Low-end Android as a target]]
- [[Godot's Mobile renderer and draw calls|Background/Godot's Mobile renderer and draw calls]]
- [[A 2D renderer from scratch|Background/A 2D renderer from scratch]]
- [[New browser features for games|Background/New browser features for games]]

## References

1. ["gpu_driver_bug_list.json"](https://github.com/chromium/chromium/blob/main/gpu/config/gpu_driver_bug_list.json). *Chromium*. GitHub mirror. Retrieved December 18, 2026.
2. ["WebGL best practices"](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API/WebGL_best_practices). *MDN Web Docs*. Mozilla. Retrieved December 18, 2026.
3. ["Use Vulkan for graphics"](https://developer.android.com/games/develop/vulkan/overview). *Android Developers*. Updated December 18, 2026. Retrieved December 18, 2026.
