# Playtest recorder and autoplay

**The playtest recorder and autoplay** are the two tools that let Claude see how Broken Friends plays without asking Mikey technical questions. The recorder runs in every build that has a window and writes what happened in one zip file. The autoplay bot plays the bear by itself, on GitHub after each push, each night, and on Mikey's laptop. Mikey decided that Claude must not ask him technical questions about play sessions, that the game records what Claude needs, and that he gives notes about feel and taste only (decision R22). Row S-123 built the recorder and row S-133 built the bot in November 2026.

## What Mikey does

Mikey plays a build, taps the Back button on the gamepad (or F9) whenever something looks or feels wrong, quits, and sends the newest zip from the `playtests/` folder next to the game. He can add notes in his own words. Each tap is a **mark**: the game saves a screenshot and the last 10 seconds of samples, and shows a short note such as "Mark 3 saved.", so a note like "at mark 3 the bear looked strange" points Claude to that moment.

## What the recorder writes

- **The session:** the build commit, the hardware, the graphics driver, the settings that change speed, the seed and the [[zone recipe|Broken Friends/Zone recipe]].
- **Each second:** frames per second, the average, 95th percentile and worst frame time, how the average frame splits into drawing, idle, physics and scripts, draw calls, memory, and the state of the bear, the camera and the input.
- **Events with a place:** hitches, low frame rates, a bear that is stuck or falls through the ground, climb loops, the camera clipping into the ground or a shape, the bear's state changes and deaths, new zones, every obstacle tell, hit, launch, fall, tear and pin, and the errors and warnings from Godot's log.
- **Screenshots:** one every 30 seconds, one at each mark, and one at a hitch or a stuck moment, with limits on how many.
- **A report:** when the game quits, `report.md` sums it all up for Claude and everything is packed into one zip.

The files hold no names, accounts or paths outside the game folder.

## Counting frames

The recorder adds every frame time to a histogram with bins of 0.1 ms, so no hitch is lost and memory does not grow with play time. The research run found that tools mean different things by "1% low": CapFrameX lists the 99th percentile frame time given as frames per second, the mean of the slowest 1% of frames, and an "integral" that adds the slowest frames until they fill 1% of the run time ([[Frame pacing and hitches on PC|Background/Frame pacing and hitches on PC]]). So the report names its formula: the mean of the slowest 1% of frames, beside the 99th percentile frame time. A frame counts as a **hitch** if it is longer than 50 ms and also longer than twice the average frame of the last second. Without the second rule, a slow computer turned every frame into a hitch: a cloud test at 3 frames per second gave 300 hitch events in 100 seconds. The recorder costs about 0.07 ms a frame in the cloud. Each second also gets its own average, 95th percentile and worst frame time, and each event carries the bear's position, an idea taken from the Framedash Godot SDK, which sends such events to a cloud service for heat maps. A vendor blog from Sentry described the opposite trade: sampling frame times at a low rate loses any hitch that falls between samples.

## Reading Godot's log

Godot writes its own log file, `user://logs/godot.log`, on desktop by default, also in release builds, and keeps five old logs. It flushes the file at each error line, but flushes ordinary print lines only when a project setting is on, and that setting is off in release builds. So the recorder reads the errors and warnings from this file once each second. Godot 4.5 added a way to register a logger that receives every error and message directly, but it can call in from other threads, and a Rust class that Godot calls from another thread needs extra care in godot-rust, so as of December 2026 the recorder does not use it. The zip is written with Godot's `ZIPPacker`, which compresses with Deflate at level 6 by default.

## The autoplay bot

The bot plays through the same input as a gamepad. It sends virtual stick and button events to Godot, so it tests the real controls, and it turns a direction in the world into a stick direction with the yaw of the follow camera. Only the teleport at the start of a task and the limb changes use the dev tools. Godot treats such an event from code as input from the first gamepad, even when no gamepad is connected and when the game runs headless. Because Godot gathers input once each frame, the bear sees the new stick state one frame later. Chickensoft's GodotTestDriver drives Godot games in the same way, with scripted tests rather than a search of the world. It has two modes:

- **Tour:** 16 tasks on each seed in about 3.5 minutes of game time. It jogs to a far point, climbs the nearest steep face, jumps off a ledge, visits one [[obstacle|Broken Friends/Obstacles]] of each type, walks into the smoke at the zone's edge until the bear dies, and tries the bear with one leg, no legs and one arm.
- **Wander:** seeded random stick and button input, with a jump to a new random place every 40 seconds, sometimes with a limb missing.

It counts a bear below the ground, a bear that the game had to put back on the ground, stuck moments, climb loops, grabs, jumps, deaths and obstacle events, and it has its own camera probe. For 2 seconds after a teleport it ignores a bear below the ground, because Terrain3D makes the ground collision only near the camera.

## Where it runs

- **After each push:** the game build workflow runs the tour headless on seeds 1, 7 and 42. With a fixed 60 frames per second, the game runs faster than real time, and the whole tour takes about 43 seconds in the cloud. The build fails on a crash, an error in the log, a bear that falls through the ground, a zone that does not load, or too many camera clips. A missed task is only reported, because the bot is simple.
- **Each night:** a separate workflow downloads the latest Linux build, wanders for 4 minutes on each of 8 seeds, and puts the report on the game's latest release. The same workflow also runs a world audit on 50 seeds, a kind of [[property-based test|Background/Property-based testing]].
- **On Mikey's laptop:** the dev menu's "Tests" page runs the same tour with the real graphics card, which gives speed numbers during real movement.

## Autoplay at scale

On December 13, 2026 the bot's runner, `tools/bot-run.sh`, was timed in a cloud container with 4 cores, 16 GB of memory and no graphics card. Wandering 16 seeds for 8 minutes of game time each, 4 at a time, took 238 seconds of real time for 128 minutes of game time. One process needed 36 to 46 seconds for 8 minutes of play, 13 to 19 seconds of which was making the zone, and four processes used about 1.2 GB together. A headless run draws nothing, so it needs only processor time.

The same day a plan described three steps for running far more seeds. As of December 2026 none of them has started, and Mikey decides if and when to rent a machine.

1. **Many headless runs.** One Godot process for each seed on a machine with many cores, or more GitHub runners in a matrix, which needs no new account. If the time grows in a straight line, 1,000 seeds of 8 minutes would take about 21 minutes on 32 processes. A short summary would sort seeds by their number of finds and keep only the worst places.
2. **Runs with a graphics card.** Only a run with a real display driver draws the picture, so many look tours on many seeds would let the look review find faults in more places ([[Comparing rendered images|Background/Comparing rendered images]]). [[Software Vulkan drivers|Background/Software Vulkan drivers]] can draw without a card, but slowly. A rented graphics card is not Mikey's laptop, so its frame times would not count as speed results.
3. **A bot that learns.** A learning bot would be rewarded for reaching ground it has not visited and for the finds of the checks, see the bear's state and the ground and obstacles near it, and act through the same virtual gamepad, so it still tests the real controls. Godot RL Agents connects Godot 4 to Python trainers such as Stable Baselines3, but the plan keeps the game side in Rust and uses it for ideas only. A learning bot needs a run with the same seed and the same input to give the same result, which still has to be checked, because Jolt and Godot's threads can make small differences ([[Deterministic replays|Background/Deterministic replays]]).

The plan's main risks are that a bot's find is not always a bug, that long runs make long reports, and that a rented machine costs money for every hour it stays on.

## Each bug teaches a tool

A bot cannot say whether something is fun or looks right, so Mikey's notes stay the source for feel and taste. In November 2026 Mikey found three bugs that no tool caught: a square water edge, bright haze deep in caves, and a camera that went through the ground. Since then the plan has three layers: rules a number can check (a world audit and probes while the bot plays), pictures a session reads (a look tour of each kind of view), and Mikey. It is fine if Mikey finds a bug first, but the session that fixes it also adds the check that would find that kind of bug next time (decision R29). A replay of a recorded session exists too, as the next section says.

## Replay

Since December 19, 2026, the game can play a recorded run again (row S-124, `game/systems/replay.md`). Each playtest zip holds a file `replay.tape` with the input of the bear for each physics step, the look of the camera, and the changes that come from outside the controls, such as a teleport. The tool `tools/replay.sh` makes the same zones and gives the bear the same input. Each second it compares the position of the bear with the tape.

In the cloud, the runs of the bot repeat to the last bit. Three things had to be the same for that: the look of the camera, because the ground has collision only near it, the step in which a teleport happens, and the clock of the smoke wall. A replay on another computer than the play has not been measured yet (row S-255), and a build that moves the bear or the world in another way drifts. The rules behind this are on [[Deterministic replays|Background/Deterministic replays]].

## Related pages

- [[Faults in the running game|Broken Friends/Faults in the running game]]
- [[Checking generated worlds|Background/Checking generated worlds]]
- [[Gyms, sandboxes and debug tools|Background/Gyms, sandboxes and debug tools]]

## Sources

The game repo `nowmichaelclark/brokenfriends`: decisions R22 and R29 in `plan/decisions.md`; `plan/diagnostics.md`; the research notes of rows S-123 and S-133 and the plan for autoplay at scale of December 13, 2026, which this page replaced in December 2026; `tools/bot-run.sh` and `tools/replay.sh`; `game/systems/debug-tools.md` and `game/systems/replay.md`; `.github/workflows/game-build.yml` and `.github/workflows/nightly-autoplay.yml`; and the code in `rust/game/src/recorder.rs`, `rust/game/src/autoplay.rs` and `rust/game/src/playtest/`.

The research notes cite these outside sources, used for ideas only:

- CapFrameX, [Explanation of different performance metrics](https://www.capframex.com/blog/post/Explanation%20of%20different%20performance%20metrics).
- [Framedash Godot SDK](https://github.com/crane-valley/framedash-godot-sdk), MIT.
- Sentry, [Unreal Engine performance metrics](https://blog.sentry.io/unreal-engine-performance-metrics).
- Chickensoft, [GodotTestDriver](https://github.com/chickensoft-games/GodotTestDriver), MIT.
- Unity Automated QA, [Game Crawler](https://docs.unity3d.com/Packages/com.unity.automated-testing@0.6/manual/GameCrawler.html).
- Bergdahl and others, [Augmenting Automated Game Testing with Deep Reinforcement Learning](https://arxiv.org/abs/2103.15819), CoG 2020.
- Edward Beeching and others, [Godot RL Agents](https://github.com/edbeeching/godot_rl_agents), MIT, studied only.

## See also

- [[How the game is built|Broken Friends/How the game is built]]
- [[Desktop freezes|Broken Friends/Desktop freezes]]
- [[Integrated GPU speed|Broken Friends/Integrated GPU speed]]
- [[Automated testing of 3D games|Background/Automated testing of 3D games]]
- [[Deterministic replays|Background/Deterministic replays]]
- [[Playtesting|Background/Playtesting]]
- [[Faults in the running game|Broken Friends/Faults in the running game]]
- [[Tuning games from feedback|Background/Tuning games from feedback]]
