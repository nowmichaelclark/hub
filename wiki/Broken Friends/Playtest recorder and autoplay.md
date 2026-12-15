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

The recorder adds every frame time to a histogram with bins of 0.1 ms, so no hitch is lost and memory does not grow with play time. The research run found that tools mean different things by "1% low", so the report names its formula: the mean of the slowest 1% of frames, beside the 99th percentile frame time. A frame counts as a **hitch** if it is longer than 50 ms and also longer than twice the average frame of the last second. Without the second rule, a slow computer turned every frame into a hitch: a cloud test at 3 frames per second gave 300 hitch events in 100 seconds. The recorder costs about 0.07 ms a frame in the cloud.

## The autoplay bot

The bot plays through the same input as a gamepad. It sends virtual stick and button events to Godot, so it tests the real controls, and it turns a direction in the world into a stick direction with the yaw of the follow camera. Only the teleport at the start of a task and the limb changes use the dev tools. It has two modes:

- **Tour:** 16 tasks on each seed in about 3.5 minutes of game time. It jogs to a far point, climbs the nearest steep face, jumps off a ledge, visits one [[obstacle|Broken Friends/Obstacles]] of each type, walks into the smoke at the zone's edge until the bear dies, and tries the bear with one leg, no legs and one arm.
- **Wander:** seeded random stick and button input, with a jump to a new random place every 40 seconds, sometimes with a limb missing.

It counts a bear below the ground, a bear that the game had to put back on the ground, stuck moments, climb loops, grabs, jumps, deaths and obstacle events, and it has its own camera probe. For 2 seconds after a teleport it ignores a bear below the ground, because Terrain3D makes the ground collision only near the camera.

## Where it runs

- **After each push:** the game build workflow runs the tour headless on seeds 1, 7 and 42. With a fixed 60 frames per second, the game runs faster than real time, and the whole tour takes about 43 seconds in the cloud. The build fails on a crash, an error in the log, a bear that falls through the ground, a zone that does not load, or too many camera clips. A missed task is only reported, because the bot is simple.
- **Each night:** a separate workflow downloads the latest Linux build, wanders for 4 minutes on each of 8 seeds, and puts the report on the game's latest release. The same workflow also runs a world audit on 50 seeds.
- **On Mikey's laptop:** the dev menu's "Tests" page runs the same tour with the real graphics card, which gives speed numbers during real movement.

## Each bug teaches a tool

A bot cannot say whether something is fun or looks right, so Mikey's notes stay the source for feel and taste. In November 2026 Mikey found three bugs that no tool caught: a square water edge, bright haze deep in caves, and a camera that went through the ground. Since then the plan has three layers: rules a number can check (a world audit and probes while the bot plays), pictures a session reads (a look tour of each kind of view), and Mikey. It is fine if Mikey finds a bug first, but the session that fixes it also adds the check that would find that kind of bug next time (decision R29). A replay of a recorded session from its input and seed is planned as row S-124 and was not built as of December 2026.

## Sources

The game repo `nowmichaelclark/brokenfriends`: decisions R22 and R29 in `plan/decisions.md`; `plan/diagnostics.md`; `plan/research/playtest-recorder.md` and `plan/research/autoplay.md`; `game/systems/debug-tools.md`; `.github/workflows/game-build.yml` and `.github/workflows/nightly-autoplay.yml`; and the code in `rust/game/src/recorder.rs`, `rust/game/src/autoplay.rs` and `rust/game/src/playtest/`.

The research notes cite these outside sources, used for ideas only:

- CapFrameX, [Explanation of different performance metrics](https://www.capframex.com/blog/post/Explanation%20of%20different%20performance%20metrics).
- [Framedash Godot SDK](https://github.com/crane-valley/framedash-godot-sdk), MIT.
- Sentry, [Unreal Engine performance metrics](https://blog.sentry.io/unreal-engine-performance-metrics).
- Chickensoft, [GodotTestDriver](https://github.com/chickensoft-games/GodotTestDriver), MIT.
- Unity Automated QA, [Game Crawler](https://docs.unity3d.com/Packages/com.unity.automated-testing@0.6/manual/GameCrawler.html).
- Bergdahl and others, [Augmenting Automated Game Testing with Deep Reinforcement Learning](https://arxiv.org/abs/2103.15819), CoG 2020.

## See also

- [[How the game is built|Broken Friends/How the game is built]]
- [[Desktop freezes|Broken Friends/Desktop freezes]]
- [[Integrated GPU speed|Broken Friends/Integrated GPU speed]]
