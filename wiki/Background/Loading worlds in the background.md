# Loading worlds in the background

---

**Loading worlds in the background** means that a game reads or generates the next part of its world while the player goes on playing, without a pause that anyone notices. The heavy work runs on other processor threads, or in small pieces spread over many frames. The method is also called streaming, and open-world games depend on it, because their maps do not fit in memory as a whole.

Moving the work to another thread is only half of the task. The last step, in which finished data enters the running game, usually has to happen on the main thread, and it can cost as much time as one frame or more. Engines therefore give this step a time limit for each frame and leave the rest for the next one. A frame at 60 frames per second lasts 16.7 milliseconds, so a step of 200 milliseconds shows as a clear freeze.

**Contents**

- 1 Two halves of the work
- 2 Time limits
- 3 Steps that cannot be split
- 4 Order and cancellation
- 5 Threads
  - 5.1 Number of threads
  - 5.2 Handing over results
  - 5.3 Failures
- 6 Godot
- 7 Hiding the rest
- 8 Measuring
- 9 See also
- 10 References

## Two halves of the work

Unity's documentation describes the split clearly. A background thread reads the data and turns it into objects. The main thread then does the integration, the final step that makes the data usable. What this step contains depends on the type: textures and meshes are sent to the graphics card, and sounds are prepared for playback.[1]

The same split holds for worlds that are generated. Heights, meshes, the places of rocks and the paths of rivers are plain calculation and can run on any thread. Adding objects to the scene, creating physics bodies and sending buffers to the graphics card belong to the second half.

The physics engine can share this work. In *Horizon Forbidden West*, the loading thread builds a small search tree for all bodies of a new area, and the main thread only attaches the finished tree. Before this change, adding objects caused stalls of 5 to 10 milliseconds.[2]

## Time limits

Unity limits the integration by priority: 2 milliseconds in each frame at the lowest level, 4 at the next, 10 at normal and 50 at high. The second level is the default on most platforms. The high level is meant for loading screens, where only speed counts.[1]

Unreal Engine has a limit for asynchronous loading and others for adding and removing the parts of a level, all in milliseconds for each frame. Extra time can be granted while a load is urgent. A further setting, the granularity, says how many parts are handled before the engine looks at the clock again.[3] It matters because a limit can only stop the work between two parts. With a limit of 3 milliseconds and a part that takes 20, the frame still loses 20.

A simple version of this in a game is a loop that takes finished items from a queue until the time is used up. It should always take at least one item. Otherwise, an item that is larger than the limit is never taken, and the world stops growing.

## Steps that cannot be split

Some steps are one large call, such as the import of a whole height map or the build of one big collision shape. A time limit does not help there. The usual remedies are to make the unit smaller, so that each call covers one tile, or to do the step before play starts. A third is to run it at a moment when a pause does not matter, such as a menu or a black screen between two scenes.

Smaller units have a price of their own. More pieces mean more draw calls, more borders to match and more work in managing them.

A change of the visible world should happen in one frame, even when the preparation took many. If new ground appears while the old rocks still stand, the player sees both for a moment, and physics may drop an object through the gap. The new parts can be prepared while hidden and then shown together.

## Order and cancellation

The nearest and most visible parts should come first, and collision should come before decoration, since a player can fall through ground that has not arrived. A queue sorted once becomes wrong as the player moves, so the order has to be worked out again from time to time.

A job may be out of date when it finishes. The player may have turned around or asked for another world. Each job can carry a number that says which request it belongs to, and the main thread throws away results with an old number. The Jolt physics engine foresees this case: bodies that were prepared for a new area can be given up before they are added, which its guide describes as useful when a player decides to go the other way.[4]

## Threads

### Number of threads

A pool keeps a fixed set of threads that take jobs from a queue. Its size matters for smooth play. Godot's worker pool uses all logical processor cores by default and keeps about 30 percent of its threads for low-priority work.[5] The Rust library rayon also takes one thread for each logical core unless the program or the variable `RAYON_NUM_THREADS` says otherwise.[6] When a game runs both, there are twice as many busy threads as cores during a load. The operating system then has to share the cores among them, and the main thread can lose its turn.

A game can leave one or two cores free, with a smaller pool of its own for loading. On a [[laptop|Background/Integrated laptop GPUs]], full use of all cores also takes power from the graphics unit in the same chip.

### Handing over results

The main thread must never wait for a worker during play. It asks whether a result is ready and goes on if not. In Godot, `load_threaded_get` returns at once when a file has been loaded, but blocks until then, so the status should be checked first.[7]

Large data should be handed over whole and not copied piece by piece under a lock. A lock that a worker holds for a long time stops the main thread just as surely as the work itself. At Guerrilla Games, waiting for the locks of the old physics engine cost each thread about half a millisecond, and the new design cut this to about 10 microseconds.[2]

### Failures

A fault on another thread is easy to miss. In rayon, a panic inside a job started with `spawn` has no caller to report to, and by default the library ends the whole program. A handler can be set to do something else, such as to write a log.[6] A loader also needs a rule for a job that never returns, or the game waits forever at the edge of the world.

## Godot

The scene tree of Godot is not safe to change from other threads. Parts of a scene can be built on a thread while they are outside the tree, and are then added on the main thread with a deferred call.[8] A deferred call runs later in the frame, but it still runs on the main thread and costs its full time there.

`ResourceLoader.load_threaded_request` loads files on background threads. An option uses several threads for one file, which is faster but may slow the main thread.[7] Files saved by the game are only one source. A world that is generated by code has no file, so the game must run its own threads for it.

The documentation warns that calls that touch the graphics card from other threads can stall, because they wait for the rendering server.[8] [[Procedural meshes in Godot|Background/Procedural meshes in Godot]] covers the upload of meshes, and [[Jolt Physics in Godot|Background/Jolt Physics in Godot]] the building of collision shapes.

New materials bring another cost. The graphics driver compiles a shader pipeline when an object first needs it, which can freeze a frame although the data was ready. [[Shader compilation stutter|Background/Shader compilation stutter]] describes how to prepare them.

## Hiding the rest

Games shape their worlds so that loading has time. Insomniac's earlier games used closed rooms like airlocks between two areas. For *Sunset Overdrive*, the studio rebuilt its engine to load city blocks during fast movement, and Elan Ruskin's talk about it in 2015 describes how the technology also influenced the design of the game.[9]

The PC version of *Marvel's Spider-Man* prepares shader pipelines during pauses that the game has anyway, such as cutscenes and changes between indoors and outdoors. If a pipeline is not ready in time, a plain gray object stands in for important things.[10]

Fog, hills and long tunnels hide parts of the world that are not there yet. A speed limit has the same effect: the loading distance divided by the top speed gives the time in which each new part must be ready.

## Measuring

Average frame rate does not show loading faults. The longest frame and the slowest one percent do, as [[Frame pacing and hitches on PC|Background/Frame pacing and hitches on PC]] explains. The most useful record is a log line for each main-thread step of the loader, with its name and its time. If a long frame has no such line, the cause lies elsewhere.

A test should move faster than a player can, change direction often, and cross the same border again and again. A run on a slower machine, or with fewer cores, shows problems that a fast computer hides.

## See also

- [[Threads on phones|Background/Threads on phones]]
- [[Memory allocation for games|Background/Memory allocation for games]]
- [[Geometry clipmaps|Background/Geometry clipmaps]]

## References

1. ["Application.backgroundLoadingPriority"](https://docs.unity.com/en-us/engine/6000.7/script-reference/unityengine/application/backgroundloadingpriority). *Unity 6000.7 Scripting API*. Unity Technologies. Retrieved December 25, 2026.
2. Rouwe, Jorrit (2022). ["Architecting Jolt Physics for Horizon Forbidden West"](https://jrouwe.nl/architectingjolt/ArchitectingJoltPhysics_Rouwe_Jorrit_Notes.pdf). Slides with speaker notes from a talk at GDC 2022. Retrieved December 25, 2026.
3. ["Streaming Settings"](https://dev.epicgames.com/documentation/en-us/unreal-engine/streaming-settings-of-the-unreal-engine-project-settings). *Unreal Engine documentation*. Epic Games. Retrieved December 25, 2026.
4. ["Architecture of Jolt Physics"](https://github.com/jrouwe/JoltPhysics/blob/master/Docs/Architecture.md). *Jolt Physics documentation*. Retrieved December 25, 2026.
5. ["ProjectSettings.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/ProjectSettings.xml). *Godot Engine class reference* (4.7.1). Retrieved December 25, 2026.
6. ["ThreadPoolBuilder"](https://docs.rs/rayon/latest/rayon/struct.ThreadPoolBuilder.html). *rayon 1.12.0 documentation*. Retrieved December 25, 2026.
7. ["ResourceLoader.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/ResourceLoader.xml). *Godot Engine class reference* (4.7.1). Retrieved December 25, 2026.
8. ["Thread-safe APIs"](https://docs.godotengine.org/en/stable/tutorials/performance/thread_safe_apis.html). *Godot Engine documentation*. Read from its source in the godot-docs repository, branch 4.7. Retrieved December 25, 2026.
9. ["Streaming in Sunset Overdrive's Open World"](https://gdcvault.com/play/1022268/contactUs). *GDC Vault*. 2015. Retrieved December 25, 2026. Summary of a talk by Elan Ruskin of Insomniac Games.
10. ["GDC: How Marvel's Spider-Man weaved an optimized web for PC gamers"](https://www.gamedeveloper.com/marketing/gdc-how-marvel-s-spider-man-weaved-an-optimized-web-for-pc-gamers). *Game Developer*. 2023. Retrieved December 25, 2026.

*Categories: Game programming | Multithreading | Open worlds*
