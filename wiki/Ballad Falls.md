# Ballad Falls

**Ballad Falls** is a procedural loop machine. It writes and plays relaxing, meditative and nostalgic loops: a tune, chords, a bass, drums and soft textures, made from a [[seed|Background/Seeded randomness]] and played for as long as the listener likes. Nothing is a recording and nothing is downloaded. Every note is decided and every sound is synthesized on the device, in the browser or in the Android app. It was called Driftloom until its 1.0 release on 25 November 2026.

- Live: <https://balladfalls.com/>
- Code and working docs: <https://github.com/nowmichaelclark/balladfalls>
- Everything before 1.0: <https://github.com/nowmichaelclark/driftloom> (archived, read-only)

## How it fits together

A loop is a seed and a request. The request says what the listener asked for, such as a vibe, a tempo or a length, and everything else is drawn from the seed. A small Rust audio core, compiled to [[WebAssembly|Background/WebAssembly]], makes the loop and plays it inside an [[AudioWorklet|Background/Web Audio API]], the browser's [[audio thread|Background/Real-time audio programming]]. The page only sends commands and draws what the core reports. The same core runs natively in [[the Android app|Ballad Falls/The Android app]]. The page has no build step and no dependencies, and it deploys as static files to Cloudflare Workers whenever `main` changes.

The work runs in Claude Code sessions, one job each. Mikey starts each session with its type, a ready-made procedure called a skill: **cycle** picks the next type from the queue, **build** does one queue item from code to merge, **fix** fixes one known issue or a red nightly run, **tune** turns his listening notes into data and defaults, **hygiene** cleans the docs, tests and tools, **research** writes this wiki's articles and measures records, **paint** brings a design into the app, and **birdseye** looks at the whole project, writes the queue and builds listening albums (`AGENTS.md`). `/cycle start` keeps two or three sessions running at once (`docs/DECISIONS.md`, 29 and 30 November 2026). A session merges its own pull request when CI is green. Until late November 2026 the same work ran as roles: the **brain** planned, the **hands** wrote code, the **ears** measured records and the **painter** worked on the look. [[How Mikey works with the projects]] covers the workflow that Ballad Falls shares with the other projects. Mikey's ears are the final test for anything that changes the sound.

## Where to read more

The repo's own docs hold the live, exact state: `AGENTS.md` for the rules, `docs/README.md` for a map of every doc, `docs/DECISIONS.md` for what Mikey has decided, `docs/QUEUE.md` for the work, and `docs/CORE.md` for the core's charter. This wiki holds the explanations that stay true after the next pull request.

- [[How it works|Ballad Falls/How it works]]: a loop from a seed, the profiles, the layers, the player and the codes.
- [[The core|Ballad Falls/The core]]: the Rust engine and the promises it keeps.
- [[Measures and checks|Ballad Falls/Measures and checks]]: how a change is proven before Mikey hears it.
- [[Long pieces|Ballad Falls/Long pieces]]: arcs and wanders, from a minute to an endless piece.
- [[Mood words and vibes|Ballad Falls/Mood words and vibes]]: Mikey's vocabulary and how a vibe steers a loop.
- [[What the ears found|Ballad Falls/What the ears found]]: 32 albums measured against the app, and the yardsticks. Its subpages: [[Stereo, measured|Ballad Falls/What the ears found/Stereo, measured]], [[The sketch rounds|Ballad Falls/What the ears found/The sketch rounds]], [[Measuring a record|Ballad Falls/What the ears found/Measuring a record]] and [[The mix, reviewed|Ballad Falls/What the ears found/The mix, reviewed]].
- [[Experiments|Ballad Falls/Experiments]]: lab tests of one idea each, won or lost.
- [[New methods for the composer|Ballad Falls/New methods for the composer]]: ideas from new research on music and sound, tested on 3,000 loops, with a verdict for each.
- [[Expert guide to procedural generation|Hub/Expert guide to procedural generation]]: how to pick a method, test it and judge it, before a change to the composer.
- [[Loudness and level|Ballad Falls/Loudness and level]]: every loop at one level since 1.1, and the louder level of an export.
- [[Speed on phones|Ballad Falls/Speed on phones]]: where the time goes, and the figures on Mikey's phones.
- [[The Android app|Ballad Falls/The Android app]]: the same core on Android's own audio, the screen off, and the road to F-Droid.
- [[The look|Ballad Falls/The look]]: the one screen, the themes and the design rules that every design keeps.
- [[In Broken Friends|Ballad Falls/In Broken Friends]]: how a game drives the core.
- [[Why it was decided|Ballad Falls/Why it was decided]]: the reasoning behind the larger decisions.
- [[History|Ballad Falls/History]]: from the first commit to 1.0 and 1.1.

## Background reading

- [[Real-time audio programming|Background/Real-time audio programming]]
- [[Web Audio API|Background/Web Audio API]]
- [[WebAssembly|Background/WebAssembly]]
- [[Sample-accurate scheduling|Background/Sample-accurate scheduling]]
- [[Voice budget|Background/Voice budget]]
- [[Seeded randomness|Background/Seeded randomness]]
- [[Floating-point determinism|Background/Floating-point determinism]]

## See also

- [[Broken Friends]]: Mikey's 3D game, the one game that hosts the core.
- [[Bent Fables]]: cutout animations with music from the core.
- [[Hub]]: the repo that holds this wiki and the shared setup of the projects.
