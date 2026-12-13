# Drawing only what changed

---

In real-time graphics, **drawing only what changed** is a group of techniques that spare a program from redrawing a whole screen, many times a second, when little or nothing on it has moved. A game normally renders every frame from scratch, whether or not anything changed. That costs processor time, memory bandwidth and power, which matters most on phones and laptops running on battery, where heat also slows the chips down.

The techniques work at different scales. Dirty rectangles and damage regions limit drawing, and copying to the screen, to the parts of a frame that changed. On-demand rendering, also called a low processor mode, skips whole frames while nothing moves. A frame rate cap, and a display refresh rate matched to it, limit how often a moving scene is drawn. Browsers and engines also stop drawing when a game is hidden.

**Contents**

- 1 Why it matters
- 2 Dirty rectangles and damage regions
  - 2.1 In Windows
  - 2.2 In EGL on phones
- 3 On-demand rendering
- 4 Frame rate caps
- 5 Idling when hidden
- 6 See also
- 7 References

## Why it matters

Android's guide to power efficiency for games explains the cost of redrawing. Heavy use of the processor and the graphics processor makes heat, and a device grows less efficient as it heats up. When it gets too hot, it lowers the clock speed of both chips to cool down, a behavior called thermal throttling, which hurts a game's speed and its rate of battery drain. The guide adds that games commonly aim for 30 or 60 frames per second, while many recent phones have displays that refresh at 90 or 120 hertz. When the display refreshes faster than the game draws, the faster rate gives no benefit and only uses more power, so the guide advises setting the display's refresh rate as close to the game's frame rate as possible.[1]

## Dirty rectangles and damage regions

A dirty rectangle marks an area of the screen that has changed since the last frame. A program that tracks such areas can redraw only those parts and leave the rest of the image as it was.[2] The idea shows up at two stages: in the program's own drawing, and in the copy that the operating system or its compositor makes to put the finished frame on the screen.

### In Windows

Microsoft's DXGI 1.2, a part of Windows that hands finished frames to the screen, lets a program pass a list of dirty rectangles with each frame it presents. Microsoft's example is a window in which only a playing video and a new line of text have changed, so only those two areas are dirty. A program can also pass a scroll rectangle, an area of the previous frame that the system copies to a new position, which suits a page that scrolls. Microsoft says that the method saves memory bandwidth and the system power that goes with it, because the system has less pixel data to handle for each frame, and that the gain is most visible in programs shown over Remote Desktop.[2]

The program carries the burden of keeping the image correct. Microsoft's documentation states that every pixel inside the dirty rectangles must be up to date. In its flip model, the program draws into one of several buffers in turn, so it must also track the areas that changed in earlier frames and copy them forward from the last complete buffer.[2]

### In EGL on phones

EGL is a Khronos Group interface that manages the surfaces into which a program draws and from which it shows its frames. Its partial update extension, first approved in 2014 with an engineer from Arm as its contact, aims to allow efficient partial updates of the images that a program shows. The program sets a damage region, the area of the buffer to which all its drawing must be limited, and the rest of the buffer keeps its old contents. The older alternative, telling EGL to preserve the whole buffer between frames, usually means an expensive copy of the full frame at the start of each one. A companion extension, swap buffers with damage, passes the changed areas on to the compositor when the frame is shown, and the specification says that the two work best together. With a third extension, buffer age, a program can ask how many frames old the contents of its current buffer are, and so work out which areas it must redraw.[3]

## On-demand rendering

The simplest saving is to draw nothing while nothing moves. The Godot engine calls this low processor usage mode. When it is on, the engine refreshes the screen only when needed, which its documentation says can improve battery use on mobile devices. Between frames the engine sleeps for a set time, 6,900 microseconds by default, and longer sleeps use less of the processor. The mode is off by default, and a project turns it on in its settings or changes it while running.[4]

## Frame rate caps

When the scene does move, a cap limits how often it is drawn. Godot's maximum frame rate setting is 0 by default, which means no cap. Its documentation says that a cap lowers the power that the computer uses, which means less heat, less fan noise and longer battery life. When V-Sync is on, the engine draws no faster than the monitor refreshes in any case. On a monitor with variable refresh rate, the documentation suggests a cap a few frames below the refresh rate, to reduce input lag while avoiding tearing. The actual frame rate can still fall below the cap if the processor or graphics processor cannot keep up.[4]

On Android, the guide to power efficiency points to two ways of matching the display to the game: the Swappy frame pacing library in Google's Android Game Development Kit, which is built into Unreal and can be turned on in Unity, and the Android frame rate interface, which adjusts the display's refresh rate directly.[1]

## Idling when hidden

A game that the player cannot see has no reason to draw. In web browsers, a game usually schedules each frame with the `requestAnimationFrame` function. Mozilla's documentation says that the function's calls generally match the display's refresh rate, most often 60 hertz, though 75, 120 and 144 hertz are also common. It also says that most browsers pause these calls in background tabs and hidden frames, to improve performance and battery life. Because the rate varies, a program should base each step of an animation on the time that has passed, since otherwise the animation runs faster on screens that refresh faster.[5]

## See also

- [[Shader compilation stutter|Background/Shader compilation stutter]]
- [[Threads on phones|Background/Threads on phones]]
- [[Caches on budget ARM chips|Background/Caches on budget ARM chips]]

## References

1. ["Optimize power efficiency"](https://developer.android.com/games/optimize/power?hl=en). *Android Developers*. Google. February 26, 2026. Retrieved December 13, 2026.
2. ["DXGI 1.2 presentation improvements"](https://learn.microsoft.com/en-ie/Windows/Win32/direct3ddxgi/dxgi-1-2-presentation-improvements). *Microsoft Learn*. Microsoft. Retrieved December 13, 2026.
3. Smith, Ray; et al. (September 18, 2015). ["EGL_KHR_partial_update"](https://skia.googlesource.com/external/github.com/KhronosGroup/EGL-Registry/+/7ac3cbcf2e1c4ee83091a61098c4aca559cbb8c4/extensions/KHR/EGL_KHR_partial_update.txt). *EGL Registry*. Khronos Group. Retrieved December 13, 2026.
4. "OS" and "Engine". *Godot Engine documentation*. [OS](https://docs.godotengine.org/en/stable/_sources/classes/class_os.rst.txt); [Engine](https://docs.godotengine.org/en/stable/_sources/classes/class_engine.rst.txt). Retrieved December 13, 2026.
5. ["Window: requestAnimationFrame() method"](https://developer.mozilla.org/en-US/docs/Web/API/Window/requestAnimationFrame). *MDN Web Docs*. Mozilla. August 21, 2026. Retrieved December 13, 2026.
