# Frame pacing and hitches on PC

---

**Frame pacing and hitches on PC** covers why a game can feel rough even when its average frame rate looks good, and what a PC game can do about it. Frame pacing is how evenly a game's frames reach the screen. When short frames and long frames alternate, players see stutter, so a steady 60 frames per second feels smoother than an average of 60 with spikes. A hitch is a single long frame, which can come from loading or other heavy work on the main thread.

V-Sync ties frames to the display's refresh, which removes tearing but can add input lag, while variable refresh rate displays adjust their refresh to the game. Average frame rate hides hitches, so tools also report frame-time graphs and "1% low" figures for the slowest frames. On a laptop, the processor and the graphics processor share one power budget, and power and battery settings change how fast both run.

**Contents**

- 1 Uneven frames
- 2 Jitter, stutter and input lag
- 3 V-Sync and variable refresh rate
  - 3.1 V-Sync modes in Godot
  - 3.2 Variable refresh rate
- 4 Measuring hitches
- 5 Loading off the main thread
- 6 Laptops and power
- 7 See also
- 8 References

## Uneven frames

Android's documentation for its frame pacing library defines frame pacing as keeping a game's logic and rendering loop in step with the operating system's display system and the display hardware. When a game renders at a different rate from the display, frame times become uneven, such as 49, 16 and 33 milliseconds in a row. A game at 30 frames per second on a 60 Hz display may not notice that a repeated frame stays on the screen for an extra 16 milliseconds. Players see short frames followed by long frames as stutter.[1]

## Jitter, stutter and input lag

Godot's documentation separates three problems. Jitter is a constant, small shaking of moving objects, and stutter is a short freeze or step back in motion every few seconds. Input lag is a visible delay between an action with the mouse, keyboard, controller or touchscreen and its result on the screen. The most obvious cause of stutter is a game that cannot keep up its full frame rate. Stutter can also be worse in a window than in fullscreen, and on Windows, fullscreen games get special priority, so stutter there is rare.[2]

Godot can interpolate physics objects between their last two positions, so that motion looks smooth when physics steps do not line up with rendered frames.[3] Its documentation notes that this improves smoothness but adds latency.[2] To report input lag, the documentation asks for a high-speed camera recording, such as a phone's slow-motion video, that shows both the screen and the input device, so the frames between the input and the result can be counted.[2]

## V-Sync and variable refresh rate

### V-Sync modes in Godot

Godot has four V-Sync modes. With V-Sync off, frames are shown as fast as possible and tearing may be visible. With V-Sync on, the default, an image is shown only between screen refreshes, so there is no tearing, and the frame rate is limited to the refresh rate. Adaptive V-Sync acts as if V-Sync were off when the frame rate drops below the refresh rate, to reduce stutter, and as if it were on otherwise. Mailbox shows the newest finished image at each refresh while the engine renders the others, which may lower input lag and works best when the game renders at least twice as many frames as the display shows. Adaptive and mailbox behave like plain V-Sync in the Compatibility renderer.[4]

Turning V-Sync off can reduce stutter and input lag, but it causes tearing, above all on displays with a low refresh rate.[2] A frame rate cap set with the `application/run/max_fps` setting can lower power use, heat and noise, but with V-Sync on or adaptive the frame rate cannot go above the refresh rate.[3]

### Variable refresh rate

Godot's documentation suggests turning on variable refresh rate (G-Sync or FreeSync) and leaving V-Sync on, which reduces some stutter without adding tearing.[2] With V-Sync on and variable refresh rate active, a frame rate cap a few frames below the refresh rate reduces input lag while avoiding tearing.[3] Under Windows, Microsoft's documentation says that variable refresh rate displays need tearing to be allowed, which it also calls "vsync-off" support. A Direct3D 11 or 12 game turns this on with flags when it creates the swap chain and when it presents a frame, and it needs a flip-model swap chain.[5]

## Measuring hitches

NVIDIA's FrameView tool records the time between each frame's present call and the one before it, and the time between when one frame and the next appeared on the screen, both in milliseconds. It graphs frame times over time. Besides the average, it reports the "1% low" frame rate, the average of the slowest 1 percent of frames, and the "0.1% low", the average of the slowest 0.1 percent. It also reports percentile figures such as the frame rate that separates the slowest 1 percent of frames from the rest.[6] A game with a good average and a poor 1% low has occasional long frames.

## Loading off the main thread

Loading a resource with a normal call blocks the thread, so the game looks frozen while it loads. Godot's `ResourceLoader.load_threaded_request()` loads a resource on background threads instead. The game can check its progress with `load_threaded_get_status()` and take the finished resource with `load_threaded_get()`. If the game asks for the resource before it has finished loading, that call blocks like a normal load, so the game should leave enough time or check the status first.[7] Shaders compiled while the game runs are another common cause of hitches, covered in [[Shader compilation stutter|Background/Shader compilation stutter]].

## Laptops and power

Intel's guide for its integrated graphics points out that on mobile platforms the processor and graphics processor share one power budget, so less work on the processor can free power for the graphics processor, and the other way round. On battery, it suggests scaling the resolution, capping the frame rate or lowering quality settings.[8] Godot's class reference adds that a graphics processor lowers its power state and clock speeds when it has little to do, so a frame rate cap can make measured GPU times rise.[9] Godot's documentation also notes that forcing the maximum performance profile in the graphics driver can reduce stutter and input lag, at the cost of more power use.[2]

## See also

- [[Profiling Godot on a laptop GPU|Background/Profiling Godot on a laptop GPU]]
- [[Integrated laptop GPUs|Background/Integrated laptop GPUs]]
- [[Threads on phones|Background/Threads on phones]]
- [[Memory allocation for games|Background/Memory allocation for games]]
- [[Loading worlds in the background|Background/Loading worlds in the background]]
- [[Measuring small speed changes|Background/Measuring small speed changes]]

## References

1. ["Frame pacing"](https://developer.android.com/games/sdk/frame-pacing). *Android Developers*. Google. Last updated December 4, 2026. Retrieved December 16, 2026.
2. ["Fixing jitter, stutter and input lag"](https://docs.godotengine.org/en/4.4/tutorials/rendering/jitter_stutter.html). *Godot Engine documentation* (4.4). Retrieved December 16, 2026.
3. ["ProjectSettings.xml"](https://github.com/godotengine/godot/blob/4.4-stable/doc/classes/ProjectSettings.xml). *Godot* class reference source (4.4-stable). GitHub. Retrieved December 16, 2026.
4. ["DisplayServer.xml"](https://github.com/godotengine/godot/blob/4.4-stable/doc/classes/DisplayServer.xml). *Godot* class reference source (4.4-stable). GitHub. Retrieved December 16, 2026.
5. ["Variable refresh rate displays"](https://learn.microsoft.com/en-us/windows/win32/direct3ddxgi/variable-refresh-rate-displays). *DXGI documentation*. Microsoft Learn. Retrieved December 16, 2026.
6. *FrameView User Guide* (PDF). NVIDIA. 2022. [Online](https://images.nvidia.com/content/geforce/technologies/frameview/frameview-1-8-user-guide-web-version.pdf). Retrieved December 16, 2026.
7. ["Background loading"](https://docs.godotengine.org/en/4.4/tutorials/io/background_loading.html). *Godot Engine documentation* (4.4). Retrieved December 16, 2026.
8. ["Developer and Optimization Guide for Intel Processor Graphics Gen11 API"](https://www.intel.com/content/www/us/en/developer/articles/guide/developer-and-optimization-guide-for-intel-processor-graphics-gen11-api.html). Intel. Updated August 3, 2021. Retrieved December 16, 2026.
9. ["RenderingServer.xml"](https://github.com/godotengine/godot/blob/4.4-stable/doc/classes/RenderingServer.xml). *Godot* class reference source (4.4-stable). GitHub. Retrieved December 16, 2026.
