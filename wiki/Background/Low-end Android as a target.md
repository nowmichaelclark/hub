# Low-end Android as a target

A low-end Android phone has little memory, a processor that mixes a few fast cores with slower, more efficient ones, and a body that heats up and slows down under a long, heavy load. Google's Android (Go edition) is a version of Android for such phones, and Google's guidelines give memory limits for apps and games that run on it. Apps can ask Android at run time whether the phone has little memory, and use smaller images or less data when it does. The work of a game moves between fast and slow cores as the operating system decides, and a phone that gets too hot runs slower until it cools. Profilers for Android show the use of each core, the clock speeds and the load on the graphics processor, and tool makers advise testing on many phones at different prices, with a separate performance budget for each.

**Contents**
- 1 Android (Go edition)
- 2 Memory
- 3 Processors
- 4 Heat and battery
- 5 Testing and profiling
- 6 See also
- 7 References

## Android (Go edition)

Android (Go edition) is a mobile operating system for entry-level phones that have less memory than more expensive phones. Google first announced it in 2017. It is not a separate system but a configuration of the main Android platform. It turns off some features by default, such as picture-in-picture, split screen, live wallpapers and virtual reality mode.[1]

Google's minimum amount of memory for a Go edition phone has risen over time. It was 512 MB for Android 8.1, 9 and 10, 1 GB for Android 11 and 12, and 2 GB for Android 13.[1] Google's quality guidelines describe the Go edition as an experience for entry-level devices with 1 GB of memory or less, starting with Android Oreo (Go edition).[2]

## Memory

Google's guidelines ask that an app run smoothly on devices with 1 GB of memory or less. The proportional set size (PSS) of an app's memory use should not be above 90 MB, and for a game it should not be above 150 MB.[2]

The methods `isLowRamDevice()` and `getMemoryClass()` of Android's `ActivityManager` help an app find its memory limits at run time, so that it can use less memory, for example by loading images of lower resolution on a phone with little memory.[2] On a Go edition phone there may not be enough memory to keep processes running in the background. Google's guide advises using `onTrimMemory()` to free memory that the app does not need, and `ActivityManager.getMyMemoryState()` to find the current trim level. Google's Go edition guide names large, full-color bitmaps and GIF images as heavy users of memory, and names the Memory Profiler of Android Studio and the Perfetto tool for finding memory leaks.[3]

## Processors

Arm's big.LITTLE design uses up to three types of processor core in one chip. Its "LITTLE" cores are designed for the most power efficiency, and its "big" cores for efficient, sustained performance. The operating system knows which cores are which and gives each task a core that fits the performance that it needs.[4] A 2013 article from Arm describes big cores that were Cortex-A15 processors and little cores that were Cortex-A7 processors. In it, the scheduler of the operating system moves busy threads to the big cores and light or background threads to the little ones, based on the history of each thread's load and on samples of its performance.[5]

On most Android phones, the clock speed changes for a whole cluster of cores at once, either the big cores or the little ones. The Perfetto tracing tool records these changes, and the list of available frequencies for each core is the usual way to tell the big cores from the little ones in a trace.[6] Android's documentation warns that a workload that a new or expensive phone runs easily on a little core may need a big core on an older or cheaper phone. It advises against forcing threads onto chosen cores, because the system then cannot move them for load or heat, and forcing them onto the big cores can drain the battery and heat the phone.[7] [[Threads on phones|Background/Threads on phones]] covers threads, cores and core affinity in more detail.

## Heat and battery

A phone can keep up a high level of performance only for a limited time before it is thermally throttled, and how long depends on the weather, its recent use and its thermal design. From Android 11, the Thermal API lets a game read how close the phone is to heavy throttling, as a number from 0.0 to 1.0, and suggests that the game then lower its frame rate or its graphics quality.[8] An article from Arm on Samsung's developer site warns that players may give up a game that drains the battery or heats the phone.[9]

## Testing and profiling

The same Arm article says that a game that runs at 60 frames per second on a flagship phone may behave differently on a mid-range phone, because chips and graphics processors differ. It advises testing performance on a wide range of Android phones, setting a separate performance budget for each phone, and says that a game may need to run at a lower frame rate on Samsung's cheaper Galaxy J and Galaxy M models.[9] Arm Mobile Studio, Arm's free set of tools for finding performance problems on ordinary Android phones,[10] includes Streamline, which shows the performance counters of the processor and the graphics processor while a test runs, and Performance Advisor, which reports the frame rate, the load on the processor and the graphics processor, the memory bandwidth of the graphics processor, draw calls, primitives, pixels and overdraw for each frame.[9]

Android GPU Inspector can trace which threads run on which cores. By common convention, though not always, the little cores have the lowest numbers and the big cores the highest. The trace also shows when a thread moves between cores, which costs time and loses the data in the core's cache.[7] Google also advises testing on screens of low and medium density, which are common on cheaper phones, because phones with such screens tend to have weaker hardware and may need lighter animations and transitions.[2]

## See also

- [[Caches on budget ARM chips|Background/Caches on budget ARM chips]]
- [[Godot's Mobile renderer and draw calls|Background/Godot's Mobile renderer and draw calls]]
- [[Android changes for game developers|Background/Android changes for game developers]]
- [[Memory allocation for games|Background/Memory allocation for games]]

## References

1. ["Android (Go edition)"](https://developer.android.com/guide/topics/androidgo). *Android Developers*. Updated February 26, 2026. Retrieved December 18, 2026.
2. ["Device capacity"](https://developer.android.com/docs/quality-guidelines/build-for-billions/device-capacity). *Android Developers*. Updated September 21, 2026. Retrieved December 18, 2026.
3. ["Optimize app memory"](https://developer.android.com/guide/topics/androidgo/optimize-memory). *Android Developers*. Updated February 26, 2026. Retrieved December 18, 2026.
4. ["big.LITTLE"](https://arm.com/technologies/big-little). *Arm*. Retrieved December 18, 2026.
5. Jeff, Brian (September 11, 2013). ["Ten Things to Know About big.LITTLE"](https://developer.arm.com/community/arm-community-blogs/b/architectures-and-processors-blog/posts/ten-things-to-know-about-big-little). *Arm Community*. Retrieved December 18, 2026.
6. ["CPU frequency and idle states"](https://perfetto.dev/docs/data-sources/cpu-freq). *Perfetto documentation*. Retrieved December 18, 2026.
7. ["Analyze thread scheduling"](https://developer.android.com/agi/sys-trace/threads-scheduling). *Android Developers*. Retrieved December 18, 2026.
8. ["Thermal API"](https://developer.android.com/games/optimize/adpf/thermal). *Android Developers*. Updated November 25, 2026. Retrieved December 18, 2026.
9. Arm Developer (September 29, 2020). ["Android Game Analysis with Arm Mobile Studio"](https://developer.samsung.com/galaxy-gamedev/blog/en/2020/09/29/android-game-analysis-with-arm-mobile-studio). *Samsung Developers*. Retrieved December 18, 2026.
10. Gaskin, Julie (November 26, 2022). ["Best practice principles for mobile game development"](https://developer.arm.com/community/arm-community-blogs/b/mobile-graphics-and-gaming-blog/posts/p2-best-practices-mobile-game-development). *Arm Community*. Retrieved December 18, 2026.
