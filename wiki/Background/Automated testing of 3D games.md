# Automated testing of 3D games

Automated tests let a program check a game for faults with no person at the controls. A game engine can run with no window and no sound, run at a fixed number of frames per second that is not tied to real time, and quit after a set number of frames. Test frameworks add tools that are made for games: they load a scene, send it mouse, keyboard or touch input, and wait for events. A physics simulation that is deterministic can be stepped from a known start and compared with stored results. Frames can be recorded at a fixed rate to compare pictures, and benchmark projects write their times to a file.

**Contents**
- 1 Kinds of test
- 2 Running with no window
- 3 Tests in Godot
- 4 Checking a simulation
- 5 Pictures and movies
- 6 Speed
- 7 See also
- 8 References

## Kinds of test

The Unreal Engine documentation sorts automated tests into kinds. Unit tests are "API level verification tests". Feature tests check whole systems, such as play in the editor, in-game statistics and a change of screen resolution. Smoke tests are tests that the author promises will run fast. Content stress tests check one system more fully to find crashes, for example by loading every map. Screenshot comparison lets testers compare screenshots quickly to find faults in rendering.[1]

Unreal's functional tests do "gameplay level testing". A developer puts a Functional Test Actor in a level, and the test's own logic decides whether a result passes or fails. One example from the documentation gives an object a fixed amount of time to travel. The documentation also describes ground truth data: a stored object that a test can compare in any way with the matching object in the live simulation.[2]

## Running with no window

Godot's command line has options for tests. `--headless` starts the engine with no display and a dummy audio driver, and the documentation names servers and scripts as its uses. `--quit` stops the engine after the first frame, and `--quit-after` stops it after a given number of frames. `--fixed-fps` forces a fixed number of frames per second and turns off the link to real time. `--script` runs a script, and with `--check-only` the engine only parses the script for errors and quits.[3]

## Tests in Godot

GdUnit4 is a unit test framework that runs inside the Godot editor and tests GDScript, C# and scenes. Its scene runner simulates mouse clicks and movement, keyboard input, touch input and custom input actions, and it can wait for a signal or for a function to return a value. It can mock or spy on classes and scenes, run one test with many sets of inputs, and fuzz tests with random inputs to find edge cases. It finds orphan nodes and lists them with stack traces. It can run a failed test again and mark failures that are not deterministic, which helps with flaky tests.[4]

For continuous integration, GdUnit4 has a command line tool that runs tests outside the editor, writes HTML reports and JUnit XML reports, and has an action for GitHub's build servers.[4]

## Checking a simulation

A test can step a physics world from a known start and compare the result with stored values. Erin Catto writes that the continuous integration for his Box2D physics engine runs a test scene and checks both the number of steps until the bodies go to sleep and a hash of the positions of all bodies.[5] The samples program of the Jolt physics engine has a "Check Determinism" setting: it records the state before each step, goes back, runs the step again and checks that the two runs agree.[6]

Such checks work only while the simulation is deterministic. Jolt is deterministic only when a program makes the same calls in the same order with the same compiled code, and the order of some callbacks and query results can change from run to run on several threads.[6] [[Deterministic replays|Background/Deterministic replays]] has more about what breaks determinism.

## Pictures and movies

Godot's Movie Maker mode records video and audio from a 2D or 3D project at a fixed frame rate, with no dropped frames, whatever the speed of the computer. A faster computer only finishes the recording sooner, and the pictures stay the same. It writes an AVI file with Motion JPEG video, which is lossy, or a sequence of PNG pictures with a WAV file, which is lossless. The documentation names one use as comparing the output of graphics settings, shaders or rendering methods in an animated scene. The `--write-movie` option starts Movie Maker mode from the command line, and `--quit-after` closes the recording correctly. Stopping a recording with F8 or Ctrl+C leaves an AVI file with no length in it.[7][3]

## Speed

Godot's godot-benchmarks project holds a set of benchmarks for parts of the engine such as rendering and scripting. From the command line it runs the benchmarks, quits and prints its results as JSON, which `--save-json` writes to a file. `--include-benchmarks` runs only the named benchmarks, and `--json-results-prefix` puts the results of a run under one name so that the results of separate runs can be merged.[8] The Godot editor also has the options `--benchmark` and `--benchmark-file`, which measure the run time, and the second saves it to a file in JSON format.[3]

## See also
- [[Seeded randomness|Background/Seeded randomness]]
- [[Profiling Godot on a laptop GPU|Background/Profiling Godot on a laptop GPU]]
- [[Frame pacing and hitches on PC|Background/Frame pacing and hitches on PC]]
- [[Listening tests|Background/Listening tests]]
- [[Playtesting|Background/Playtesting]]
- [[Property-based testing|Background/Property-based testing]]
- [[Checking generated worlds|Background/Checking generated worlds]]
- [[Native crashes|Background/Native crashes]]
- [[Hysteresis|Background/Hysteresis]]
- [[Comparing rendered images|Background/Comparing rendered images]]
- [[Software Vulkan drivers|Background/Software Vulkan drivers]]

## References
1. ["Automation Test Framework"](https://dev.epicgames.com/documentation/en-us/unreal-engine/automation-test-framework-in-unreal-engine). *Unreal Engine documentation* (5.9). Epic Games. Retrieved December 16, 2026.
2. ["Functional Testing"](https://dev.epicgames.com/documentation/en-us/unreal-engine/functional-testing-in-unreal-engine). *Unreal Engine documentation* (5.9). Epic Games. Retrieved December 16, 2026.
3. ["Command line tutorial"](https://docs.godotengine.org/en/4.4/tutorials/editor/command_line_tutorial.html). *Godot Engine documentation* (4.4). Retrieved December 16, 2026.
4. ["README"](https://github.com/MikeSchulze/gdUnit4/blob/master/README.md). *GdUnit4*. GitHub. Retrieved December 16, 2026.
5. Catto, Erin (August 27, 2024). ["Determinism"](https://box2d.org/posts/2024/08/determinism/). *Box2D*. Retrieved December 16, 2026.
6. ["Architecture and API documentation"](https://github.com/jrouwe/JoltPhysics/blob/master/Docs/Architecture.md), section "Deterministic Simulation". *Jolt Physics*. GitHub. Retrieved December 16, 2026.
7. ["Creating movies"](https://docs.godotengine.org/en/4.4/tutorials/animation/creating_movies.html). *Godot Engine documentation* (4.4). Retrieved December 16, 2026.
8. ["README"](https://github.com/godotengine/godot-benchmarks/blob/main/README.md). *godot-benchmarks*. GitHub. Retrieved December 16, 2026.
