# Threads on phones

---

In mobile game development, **threads on phones** covers how a game splits its work across the several processor cores of a phone, and the limits that phones place on doing so. A typical game runs a main thread for input and game logic, a render thread that prepares drawing work for the graphics processor, and worker threads for smaller tasks such as animation or audio. Many engines hand those smaller tasks to a job system, a pool of worker threads that take short jobs from shared queues.

Phones differ from desktop computers in two ways that matter here. Their processors usually mix large, fast cores with small, efficient ones, and the operating system decides which thread runs on which core. Sustained heavy work also makes them hot, and they then slow their processors down. More threads do not always help: threads that write to the same cache line slow each other down, threads moved between cores lose their cached data, and work forced onto the large cores drains the battery and heats the phone.

**Contents**

- 1 Threads in a game
- 2 Job systems and work stealing
- 3 Large and small cores
  - 3.1 Core affinity
- 4 False sharing
- 5 Heat and throttling
- 6 See also
- 7 References

## Threads in a game

Android's documentation for its game profiler describes a common arrangement of game threads: a game thread for input and game logic, a render thread that prepares objects to draw and submits them, and worker threads for other tasks such as animation or audio. It suggests running the game thread and the render thread at least partly at the same time on different cores, which can lower the processor time per frame and allow a higher frame rate. It also notes that this is not always possible when the threads depend on shared data.[1]

Unity's Android documentation names the same kinds of thread in its engine. The main thread runs all scripts and usually carries a high load, worker threads run the jobs of the engine and of the C# Job System, and a separate render thread is used when multithreaded rendering is on. The number of worker threads can be set when the game starts.[2]

## Job systems and work stealing

A job system breaks work into many small tasks and lets a fixed set of worker threads run them, rather than starting a thread for each task. One way to share the tasks out is work stealing. Robert Blumofe and Charles Leiserson analyzed it in their paper "Scheduling Multithreaded Computations by Work Stealing". In their scheduler, each processor keeps its own double-ended queue of ready work and pushes and pops work at one end, much like a call stack. A processor whose queue is empty becomes a thief: it picks another processor at random and takes the work at the far end of that processor's queue.[3]

The authors contrast this with work sharing, in which the scheduler pushes new work to other processors as soon as it is created. Under work stealing, work moves only when a processor runs out, so when every processor is busy no work moves at all. They write that work-sharing schedulers come close to the worst case for communication between processors. For a class of computations they prove that the expected run time on `P` processors is `T1/P + O(T∞)`, where `T1` is the total work and `T∞` is the length of the longest chain of steps that must run in order.[3]

## Large and small cores

Most phone processors mix core types. Android's documentation describes big cores, which give the highest peak speed but use more power, little cores, which are slower but more efficient, and on some chips mid cores between the two. It notes that little cores usually have the lowest index numbers and big cores the highest, but that this is a convention and not a guarantee.[1]

The scheduler of the operating system moves threads between cores as load changes. Android's documentation points out that such moves cost time for the context switch and lose the data that the thread had in the old core's cache and registers. Its profiler shows which cores each thread ran on, so a developer can see whether the main and render threads keep moving.[1] Unity sorts every core into big or little even on chips with mid cores: by default it counts a core as big if it has at least twice the capacity of the slowest core on the chip.[2]

### Core affinity

A thread's affinity is the set of cores it may run on. Android's documentation explains that setting a thread's affinity makes the system schedule it on the chosen cores while the game is in the foreground, but it lists several costs. The system can no longer move the work in response to load or heat. Phones differ widely, so a task that fits a little core on a new phone may need a big core on an older one. Forcing threads onto big cores can drain the battery and heat the phone for no gain. The documentation concludes that it is generally best not to set affinity by hand.[1]

Unity gives the same advice for games that target many Android devices, while offering settings for the affinity and priority of its main, worker and render threads. Its documentation warns that such changes can make performance worse on other devices, or on the same devices under later Android versions, and that some devices ignore the settings.[2]

## False sharing

Processor caches move memory in blocks called cache lines, and the cores keep their copies of each line consistent. The Linux kernel documentation describes false sharing as the slowdown that occurs when unrelated data shares one cache line and at least one thread writes to it. Each write makes the other cores' copies of the whole line stale, so cores that only read other data in the same line must reload it again and again. The problem grows with the number of cores.[4]

The same documentation lists ways to avoid it. Data that is written often can be padded or aligned so that it has a cache line to itself, at a cost in memory. Fields that are mostly read can be grouped apart from fields that are often written, a thread can check a value before writing it so that it writes only when needed, and counters can be kept per processor and combined into a shared total less often. On Linux, the tool `perf c2c` finds the cache lines with the most false sharing.[4] The article [[Caches on budget ARM chips|Background/Caches on budget ARM chips]] covers cache lines in more detail.

## Heat and throttling

Android's documentation for its Thermal API explains that a phone can keep up a high level of performance only for a limited time before it is thermally throttled, and that once it is hot, its workload must fall below the level it can sustain so that the heat can leave. How long this takes depends on the weather, the recent use of the phone and its thermal design.[5] The Thermal API is part of the Android Dynamic Performance Framework, a set of interfaces that let games work with the power and heat systems of a device. Android's documentation gives the reason for it as the more changeable behavior of phone chips compared with desktop computers and consoles: thermal management, changing processor clock speeds and different types of core.[6]

The Thermal API reports a thermal headroom from 0.0, for no throttling, to 1.0, for heavy throttling, and can forecast the headroom a set number of seconds ahead. The documentation advises calling it at most once every ten seconds. It suggests that a game reduce its workload before the phone throttles, by lowering its frame rate, lowering its graphics quality or resolution, moving work to smaller cores, using fewer worker threads or doing less network work. It also advises finding a level of quality that the phone can sustain, rather than rising and falling around the limit.[5]

## See also

- [[Real-time audio programming|Background/Real-time audio programming]]
- [[Data-oriented design|Background/Data-oriented design]]
- [[Android changes for game developers|Background/Android changes for game developers]]
- [[Loading worlds in the background|Background/Loading worlds in the background]]

## References

1. ["Analyze thread scheduling"](https://developer.android.com/agi/sys-trace/threads-scheduling). *Android Developers*. Retrieved December 13, 2026.
2. ["Android thread configuration"](https://docs.unity.com/en-us/engine/6000.5/manual/platform-specific/android/developing/optimization/thread-configuration). *Unity 6.5 Manual*. Retrieved December 13, 2026.
3. Blumofe, Robert D.; Leiserson, Charles E. ["Scheduling Multithreaded Computations by Work Stealing"](https://klasses.cs.uchicago.edu/archive/2011/winter/32102-1/reading/steal.pdf). Retrieved December 13, 2026.
4. ["False Sharing"](https://docs.kernel.org/kernel-hacking/false-sharing.html). *The Linux Kernel documentation*. Retrieved December 13, 2026.
5. ["Thermal API"](https://developer.android.com/games/optimize/adpf/thermal). *Android Developers*. Retrieved December 13, 2026.
6. ["Optimize thermal and CPU performance with the Android Dynamic Performance Framework"](https://developer.android.com/games/optimize/adpf). *Android Developers*. Retrieved December 13, 2026.
