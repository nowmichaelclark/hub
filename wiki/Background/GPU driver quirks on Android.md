# GPU driver quirks on Android

---

Android phones run OpenGL ES through the driver of their graphics processor's vendor, such as Qualcomm for Adreno chips, Arm for Mali chips and Imagination for PowerVR chips, and these drivers have bugs of their own. The device maker ships the driver with the phone's system software, and only some newer phones can get driver updates through an app store. The Chromium browser project keeps a list of known driver bugs and turns on a workaround for each one when it finds the driver that has it.

Shader precision is a second source of surprises: a phone may use fewer bits for numbers in a shader than a desktop computer does, and a shader that looks right on a desktop can draw wrong on a phone. Limits and extensions also vary from device to device. Google is moving Android towards ANGLE, which runs OpenGL ES on top of Vulkan, to standardize Android's OpenGL ES implementation.

**Contents**

- 1 Who supplies the drivers
- 2 A list of known bugs
- 3 Shader precision
- 4 Limits and extensions
- 5 ANGLE
- 6 See also
- 7 References

## Who supplies the drivers

Android has no single OpenGL ES driver of its own. The Android Open Source Project requires each compatible device to provide drivers for EGL, OpenGL ES 1.x and OpenGL ES 2.0, while support for OpenGL ES 3.x is optional, and it expects the graphics processors of a device to be known when its system image is built.[1] The drivers are placed in the vendor folders `/vendor/lib/egl` and `/vendor/lib64/egl`, and the project asks device makers to check that a driver is robust and conforms to the OpenGL ES standards.[1]

Qualcomm announced in December 2019 that Adreno drivers for some new chips, such as the Snapdragon 865 and 765, could be updated through the Google Play Store. The company committed to updates every quarter and said that it can support a chip for two to three years after its launch, but the phone maker decides whether to release the drivers, and the feature was limited mostly to flagship and upper-tier phones.[2] In March 2020 Qualcomm named the Pixel 4, the Galaxy S10 and the Galaxy Note 10 as the first phones, and said that users could update the driver in the same way as an app. Qualcomm called these updatable drivers a first in the mobile industry.[3]

## A list of known bugs

Chromium, the open-source project behind Chrome, keeps a list of GPU driver bugs in its source code. Each entry names a bug, the operating system and the driver's vendor or renderer string that it applies to, and the workaround that Chromium turns on for it. In December 2026 the list held 225 entries, 75 of them for Android.[4]

Crashes are a common kind of entry. Some Adreno drivers crash on code that initializes variables in loops, so Chromium avoids such loops. Very large instanced draw calls crash some Adreno 3xx drivers, and some Adreno 4xx and 5xx drivers often crash in `glProgramBinary`, so Chromium turns off its disk cache of compiled programs on them.[4] Other entries describe lost work. The Adreno 420 driver drops draw calls after a framebuffer is invalidated, and it loses the contents of a framebuffer's attachments when a bound framebuffer is deleted.[4]

Some bugs make shaders fail or report wrong limits. Programs fail on the PowerVR GX6250 and G6200 drivers when a vertex shader does not set `gl_Position`, so Chromium sets it at the start of every vertex shader. Chromium limits PowerVR GPUs to 13 texture image units, and rounds the size of a uniform buffer range down to a multiple of 4 on Adreno GPUs.[4] On Qualcomm drivers, the first draw from an idle state is slow, so Chromium wakes the GPU before it draws. Recovery after a lost context often fails on PowerVR Rogue GE8 GPUs, and on Adreno GPUs when Chromium's Skia renderer uses OpenGL, so Chromium exits its GPU process there instead of trying to recover.[4]

## Shader precision

Shaders on OpenGL ES and WebGL declare a precision for their numbers. Mozilla's WebGL guide gives the minimum each precision must offer. In WebGL 2, `highp` behaves like a 32-bit IEEE float, `mediump` like a 16-bit float, with a range of about plus or minus 16,384 and about three decimal digits of precision, and `lowp` like a 10-bit fixed-point number between −2 and 2. In WebGL 1, `highp` is only required to be about a 24-bit float.[5]

The guide warns that using `highp` in fragment shaders without a check will stop some older mobile hardware from running the content. `mediump` works there but often draws corrupted pictures on phones for lack of precision, while the same shader looks correct on a typical desktop computer. It suggests checking `GL_FRAGMENT_PRECISION_HIGH` and using `highp` only where it is defined. A 32-bit integer passed between shaders needs `highp`, or it works on desktops but not on Android.[5] A 2011 Chrome developer post by Ilmari Heikkinen gives the reason: `highp` in fragment shaders is an optional part of OpenGL ES 2.0, so not all hardware supports it. The post suggests `mediump` where it is enough, so that WebGL content works on more devices.[6]

The hardware also differs in what each precision means. Imagination's guide for its PowerVR GPUs says that `highp` is a 32-bit float and `mediump` a 16-bit float. On its older SGX cores, `lowp` is a 10-bit fixed-point number, but on its Rogue and Volcanic cores it is a 16-bit float, the same as `mediump`.[7] The guide says that 16-bit math usually runs faster, since most Rogue cores can do two 16-bit operations per cycle, but that a value which leaves the range of its type overflows and causes visual artifacts. It advises `highp` for positions, the matrices that transform them, and functions such as sine, cosine, power and logarithm.[7] Arm's guide for its Mali and Immortalis GPUs also keeps positions at 32 bits for stable geometry, and it lists normals, vertex colors and texture coordinates of modest size as usually fine at `mediump`.[8]

## Limits and extensions

Mozilla's guide advises checking every extension before using it and treating it as optional, because the extensions available depend on the browser and the device. It lists the limits that effectively all systems support, such as textures of 4,096 pixels on a side and 8 texture image units in a fragment shader, and warns that a desktop that supports textures of 16,384 pixels does not show what a weaker device can do. No compressed texture format works everywhere in WebGL 1: desktops have S3TC, Android phones ETC1 and iOS devices PVRTC. Many systems support 32-bit float textures but fail when one is attached to a framebuffer.[5]

Vulkan has its own way to set a floor. Google's Android Baseline profile defines a minimum set of features for devices that can run Vulkan.[9]

## ANGLE

ANGLE, the Almost Native Graphics Layer Engine, translates OpenGL ES calls into one of the graphics interfaces that the hardware of each platform supports. Its project page lists OpenGL ES and Vulkan back ends on Android, and says that ANGLE is the default WebGL back end of Chrome and Firefox on Windows.[10] With its Vulkan back end, ANGLE was certified as conformant for OpenGL ES 2.0 in November 2019, 3.0 in February 2020, 3.1 in July 2020 and 3.2 in September 2023.[10]

Dave Burke, a vice president of engineering at Google, wrote in May 2024, at the second beta of Android 15, that Android 15 includes ANGLE as an optional layer for running OpenGL ES on top of Vulkan. He wrote that Android would ship ANGLE as the system's OpenGL driver on more new devices, with the expectation that OpenGL ES would in time be available only through ANGLE.[11] Google's developer guide says that the move standardizes Android's OpenGL ES implementation for better compatibility and sometimes better performance. Developers can turn ANGLE on for their own app with two adb commands to test it on many phones. From Android 17, an app can ask in its manifest to prefer ANGLE, though the vendor's driver is used when ANGLE cannot be.[9]

Google's plan gives ANGLE for testing in 2025, most OpenGL ES sessions on most new devices running through ANGLE in 2026, ANGLE as the default OpenGL ES driver on most new devices in 2027, and all OpenGL ES on most new devices through ANGLE in 2028.[9] Both Burke's post and the developer guide say that Google will keep supporting OpenGL ES on all devices, and both recommend Vulkan for new projects.[11][9]

## See also

- [[Low-end Android as a target|Background/Low-end Android as a target]]
- [[Godot's Mobile renderer and draw calls|Background/Godot's Mobile renderer and draw calls]]
- [[A 2D renderer from scratch|Background/A 2D renderer from scratch]]
- [[New browser features for games|Background/New browser features for games]]

## References

1. ["Implement OpenGL ES and EGL"](https://source.android.com/docs/core/graphics/implement-opengl-es). *Android Open Source Project*. Retrieved December 19, 2026.
2. Simons, Hadlee (July 28, 2020). ["The first phones to get GPU driver updates via app store (Update: OPPO as well)"](https://www.androidauthority.com/gpu-driver-updates-phones-1096423/). *Android Authority*. Retrieved December 19, 2026.
3. Saeed, Salman; Jacobowitz, PJ (March 22, 2020). ["Gaming on Snapdragon now faster with Google and updateable GPU drivers"](https://www.qualcomm.com/news/onq/2020/03/gaming-snapdragon-now-faster-google-and-updateable-gpu-drivers). *Qualcomm OnQ Blog*. Retrieved December 19, 2026.
4. ["gpu_driver_bug_list.json"](https://github.com/chromium/chromium/blob/main/gpu/config/gpu_driver_bug_list.json). *Chromium*. GitHub mirror. Retrieved December 19, 2026.
5. ["WebGL best practices"](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API/WebGL_best_practices). *MDN Web Docs*. Mozilla. Retrieved December 19, 2026.
6. Heikkinen, Ilmari (December 7, 2011). ["Use mediump precision in WebGL when possible"](https://developer.chrome.com/blog/use-mediump-precision-in-webgl-when-possible). *Chrome for Developers*. Retrieved December 19, 2026.
7. ["Demystifying Precision"](https://docs.imgtec.com/performance-guides/graphics-recommendations/html/topics/demystifying-precision.html). *PowerVR Graphics Recommendations*. Imagination Technologies. Retrieved December 19, 2026.
8. ["Arm GPU Best Practices Developer Guide"](https://documentation-service.arm.com/static/67a62b17091bfc3e0a947695). *Arm Limited*. January 31, 2025. Retrieved December 19, 2026.
9. ["Use Vulkan for graphics"](https://developer.android.com/games/develop/vulkan/overview). *Android Developers*. Retrieved December 19, 2026.
10. ["ANGLE - Almost Native Graphics Layer Engine"](https://chromium.googlesource.com/angle/angle/+show/main/README.md). *ANGLE project*. Chromium. Retrieved December 19, 2026.
11. Burke, Dave (May 15, 2024). ["The Second Beta of Android 15"](https://android-developers.googleblog.com/2024/05/the-second-beta-of-android-15.html). *Android Developers Blog*. Google. Retrieved December 19, 2026.
