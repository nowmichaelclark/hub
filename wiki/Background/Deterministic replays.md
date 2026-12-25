# Deterministic replays

---

**Deterministic replays** are replays and tests that run a game's simulation again from the same starting point and get the same result. A physics engine is deterministic when the same inputs, given in the same order, always give the same state. This lets a game store only the player's inputs and a random seed instead of every object's position, and lets a developer rerun a playtest to reproduce a bug.

Determinism is fragile. The Jolt physics engine, which Godot 4.4 added as an option for 3D physics, is deterministic only when the program makes the same calls in the same order with the same compiled code, and it needs a special build option to give the same results on different processors and operating systems. Multithreading, compiler settings for floating-point math and the order of callbacks can all break it. The other way to replay a game is to record its state, which does not need determinism.

**Contents**

- 1 What determinism needs
  - 1.1 Same calls, same order
  - 1.2 Across computers
  - 1.3 Floating-point settings
  - 1.4 Worker threads and containers
- 2 Jolt in Godot
- 3 Recording inputs or states
  - 3.1 Inputs
  - 3.2 States and snapshots
- 4 Seeds
- 5 Reproducing a bug
- 6 Testing determinism
  - 6.1 Runs without real time
- 7 See also
- 8 References

## What determinism needs

### Same calls, same order

Jolt's documentation says that its simulation is deterministic when the calls that change the simulation are made in exactly the same order, so that each step starts from exactly the same state, and when the same binary code runs it. On Windows, for example, the same build gives the same result on an AMD or an Intel processor. Some results are not deterministic even then, because Jolt works on several threads. The order of hits from broad-phase and narrow-phase queries, the order of callbacks from its listener classes and the order of its list of active bodies can all change from run to run, so a program that depends on them has to sort the results itself.[1]

Erin Catto, the author of the Box2D physics engine, writes that determinism matters to game developers because repeatable results make debugging easier. He describes how multithreading in Box2D version 3 made the order of contacts depend on thread timing, and how Box2D keeps a stable order without a costly sort. He also notes that rebuilding a world can change the order of bodies, through the free lists of object pools.[2]

### Across computers

For the same results across platforms, Jolt has a CMake option, `CROSS_PLATFORM_DETERMINISTIC`, which is off by default and makes the library about 8 percent slower. With it, the simulation gives the same result whatever the compiler, build configuration, operating system, processor architecture or word size. The library must still be built from the same source code with the same defines on every platform. The documentation adds that cross-platform determinism is hard to verify and less tested than other features, though every build checks that a number of scenes give the same results on a list of platforms.[1][3]

Catto writes that Box2D is tested for cross-platform determinism on x64 and ARM processors with the MSVC, GCC and Clang compilers. Old x87 floating-point units rounded differently, but modern SIMD and 64-bit math give the same results for basic arithmetic.[2]

### Floating-point settings

Both engines name compiler settings that can break determinism. Jolt asks programs to compile in precise floating-point mode, to turn off floating-point contraction, and to keep the rounding mode and the denormal flags the same on every platform and thread.[1] Catto advises never to use fast-math settings, turns off fused multiply-add with `-ffp-contract=off` because compilers use it in different places, and uses Box2D's own versions of `sinf`, `cosf` and `atan2f`, because each compiler's standard library gives different results. He found `sqrtf` to be deterministic.[2]

### Worker threads and containers

The program around the physics engine has to keep its own order too. When worker threads build pieces of a world, the pieces are ready in an order that depends on the load of the computer. If the main thread adds each body when it arrives, the calls to the engine come in another order on each run, and by Jolt's rule the results may differ.[1] A repeatable run can wait for all the jobs that were started, and then add the results in a fixed order.

Hash maps are a second cause. The documentation of Rust's `HashMap` says that each map gets its own random seed, and that its entries come out in arbitrary order.[8] A loop over such a map that frees or creates bodies can therefore make the calls in a new order each time that the program starts. Sorting the keys first, or using a container that keeps an order, removes the cause. Rayon, a Rust library for parallel work, gives a similar warning about combining results. The order in which its `reduce` applies an operation is not fully specified, so the operation should be associative, or the results will not be deterministic.[9] Floating-point addition is not associative, as [[Floating-point determinism|Background/Floating-point determinism]] explains.

## Jolt in Godot

Godot 4.4 added Jolt as an alternative 3D physics engine, chosen in the project settings under Physics, 3D, Physics Engine. Its documentation calls the integration not finished and experimental, and says that its behavior may change as it develops. It also lists ways in which Jolt gives different results from Godot's own physics engine, such as how it corrects bodies that overlap.[4] The documentation says nothing about determinism. The build script of Godot 4.4's Jolt module adds Jolt's defines for assertions, debug drawing and double precision in some builds, but not the define for cross-platform determinism.[5] By Jolt's own rules, Godot's Jolt can be expected to repeat a simulation only with the same game build on the same platform, and only when the game changes the physics world in the same order.[1][5]

## Recording inputs or states

### Inputs

Jolt's documentation says that because its simulation is deterministic, a program can copy a simulation to another computer by sending only the inputs to the simulation.[3] A replay can work the same way: it stores the inputs for each physics step and runs the simulation again, which works only while every part of the simulation stays deterministic.

### States and snapshots

Unreal Engine's replay system records state instead. It reads the data that the engine's replication system sends in multiplayer games, so a replay has all the replicated information that was there during play. Any project set up to replicate data can use it, even a single-player one, and playback can pause, change speed or jump to a point in time.[6]

Jolt can save its physics state with `PhysicsSystem::SaveState` and restore it with `RestoreState`. Its documentation describes this for rolling a networked game back to an earlier frame and running it again with new inputs. The snapshot holds only what the physics update changes, such as positions and velocities, so other changes, such as a new friction value or a body added or removed, have to be undone and redone by the program. A filter can leave static or inactive bodies out to keep snapshots small.[1] Catto writes that Box2D does not offer this kind of rollback determinism.[2]

## Seeds

Since Godot 4.0, the random seed is set to a random value when a project starts. Calling `seed()` with a fixed number gives the same random numbers on every run. Each `RandomNumberGenerator` object has its own seed and state, so different systems can use their own generators without changing each other's sequences.[7]

## Reproducing a bug

A playtest log that holds the random seed and the input for each physics step can bring a bug back only when the rest of the conditions hold: the same game build on the same platform, the same order of calls that add, remove or change bodies, and no game logic that depends on the unordered results of callbacks or queries.[1][7] When the build or platform differs, or the game uses Godot's Jolt in ways that are not deterministic, a recorded state is the safer way to show what happened.

## Testing determinism

Box2D's continuous integration runs a test scene and checks both the number of steps until the bodies sleep and a hash of all body positions against stored values.[2] Jolt's samples program has a "Check Determinism" setting that records the state before every step, rewinds and runs the step again, to check that both runs agree.[1]

### Runs without real time

A test run is only repeatable when nothing in it reads the real clock. Godot's `--fixed-fps` option forces a fixed number of frames per second and turns off the link to real time, so each frame advances the game by the same amount on a slow and on a fast computer.[10] Work that is still tied to real time then becomes the weak point. Examples are a loader that may use two milliseconds in each frame, a timer that started before the test began, and a job that ends whenever a thread is done.

A game that changes its behavior for such runs has to know that the option was given. `OS.get_cmdline_args()` leaves out the arguments that the engine itself processes, so a search for an engine option there can fail without an error. The class reference advises passing a game's own options after a double dash and reading them with `OS.get_cmdline_user_args()`.[11]

To find the first difference between two runs, a program can write the state of each step to a file and compare the files. The first step that differs points to the cause, while a difference at the end of the run shows only the consequences.

## See also

- [[Fixed-point arithmetic|Background/Fixed-point arithmetic]]
- [[Threads on phones|Background/Threads on phones]]
- [[Data-oriented design|Background/Data-oriented design]]
- [[Profiling Godot on a laptop GPU|Background/Profiling Godot on a laptop GPU]]
- [[Property-based testing|Background/Property-based testing]]
- [[Automated testing of 3D games|Background/Automated testing of 3D games]]

## References

1. ["Architecture and API documentation"](https://github.com/jrouwe/JoltPhysics/blob/master/Docs/Architecture.md), sections "Deterministic Simulation" and "Rolling back a simulation". *Jolt Physics*. GitHub. Retrieved December 16, 2026.
2. Catto, Erin (August 27, 2024). ["Determinism"](https://box2d.org/posts/2024/08/determinism/). *Box2D*. Retrieved December 16, 2026.
3. ["README"](https://github.com/jrouwe/JoltPhysics/blob/master/README.md) and ["CMakeLists.txt"](https://github.com/jrouwe/JoltPhysics/blob/master/Build/CMakeLists.txt). *Jolt Physics*. GitHub. Retrieved December 16, 2026.
4. ["Using Jolt Physics"](https://docs.godotengine.org/en/4.4/tutorials/physics/using_jolt_physics.html). *Godot Engine documentation* (4.4). Retrieved December 16, 2026.
5. ["modules/jolt_physics/SCsub"](https://github.com/godotengine/godot/blob/4.4-stable/modules/jolt_physics/SCsub). *Godot* source (4.4-stable). GitHub. Retrieved December 16, 2026.
6. ["Using the Replay System in Unreal Engine"](https://dev.epicgames.com/documentation/en-us/unreal-engine/using-the-replay-system-in-unreal-engine). *Unreal Engine documentation*. Epic Games. Retrieved December 16, 2026.
7. ["Random number generation"](https://docs.godotengine.org/en/4.4/tutorials/math/random_number_generation.html). *Godot Engine documentation* (4.4). Retrieved December 16, 2026.
8. ["Struct HashMap"](https://doc.rust-lang.org/std/collections/struct.HashMap.html). *The Rust Standard Library*. Retrieved December 26, 2026.
9. ["Trait ParallelIterator"](https://docs.rs/rayon/latest/rayon/iter/trait.ParallelIterator.html). *Rayon documentation*. Docs.rs. Retrieved December 26, 2026.
10. ["Command line tutorial"](https://docs.godotengine.org/en/4.6/tutorials/editor/command_line_tutorial.html). *Godot Engine documentation* (4.6). Retrieved December 26, 2026.
11. ["OS.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/OS.xml). *Godot* class reference source (4.7.1-stable). GitHub. Retrieved December 26, 2026.
