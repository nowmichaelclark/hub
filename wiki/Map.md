# Map

**Map** is the idea map of this wiki: every page, grouped by subject, with one line on what each covers. Each group also says how it connects to the other groups and to the projects. The background groups use the subject names of [[Wanted articles|Background/Wanted articles]]. The project groups follow [[Ballad Falls]], [[Broken Friends]] and [[Bent Fables]]. The [link map](https://nowmichaelclark.github.io/hub/graph/) draws the same wiki as a picture: each page is a dot, and each link is a line.

## How the groups connect

Two projects stand on a small set of background subjects. Ballad Falls stands on the real-time audio group, on synthesis and sound design (with aliasing and dynamics), on generative and adaptive music, on listening and measurement, on WebAssembly and low-level performance, on the Android and Rust changes, and on randomness and determinism. Broken Friends stands on procedural generation, on randomness, determinism and testing, on drawing on weak GPUs, on physics and ragdolls, on animation and movement, and on game design; [[What to read for each job|Broken Friends/What to read for each job]] sorts those pages by the part of the game. The two projects meet in one place: Broken Friends is the one game that proves the Ballad Falls core ([[In Broken Friends|Ballad Falls/In Broken Friends]]). Bent Fables stands on the animation and pictures group, and on randomness for its paper grain. All the projects use the same workflow and this wiki ([[How Mikey works with the projects]]).

## Background

### Real-time audio engines

- [[Real-time audio programming|Background/Real-time audio programming]]: why the audio thread must never wait, and what happens when it misses its deadline.
- [[Web Audio API|Background/Web Audio API]]: the browser's audio graph, the 128-sample render quantum and AudioWorklet.
- [[Sample-accurate scheduling|Background/Sample-accurate scheduling]]: placing a note at an exact sample, and the audio clock against JavaScript timers.
- [[Voice budget|Background/Voice budget]]: the limit on voices that sound at once, and how synthesizers and game engines steal voices.
- [[Audio middleware concepts|Background/Audio middleware concepts]]: the core ideas of Wwise and FMOD: events, parameters, states and switches, containers, buses and inheritance.
- [[Phone speakers|Background/Phone speakers]]: why phone speakers lose the bass, the missing fundamental and virtual bass, mono, and mixing for phones.
- [[Android audio|Background/Android audio]]: AAudio, Oboe, MMAP, the settings for low latency on Android phones, and Web Audio in Chrome.
- [[Godot audio|Background/Godot audio]]: buses, effects, playback types, AudioStreamGenerator, mix rate and latency settings, and Sample playback on the web.
- [[Engines, frameworks and libraries|Background/Engines, frameworks and libraries]]: who calls whom in a library and a framework, how much Godot, Bevy and raylib include, and a shared audio library with two levels of interface.
- [[Data-driven game audio|Background/Data-driven game audio]]: sound behavior kept as designer-edited data, from Valve's operator stacks to Max and Pure Data, and control rate against audio rate.

How it connects: the first four pages are the rules the Ballad Falls core keeps. The core allocates nothing while it plays ([[The core|Ballad Falls/The core]]), runs inside an AudioWorklet, plays each note at its sample, and refuses a note rather than go over its budget ([[How it works|Ballad Falls/How it works]]). [[Speed on phones|Ballad Falls/Speed on phones]] measures the same deadline on Mikey's phones. The core runs in the browser as WebAssembly, the Rust and WebAssembly group below. Its sounds come from the synthesis group, and the listening group measures them.

### Synthesis and sound design

- [[FM synthesis|Background/FM synthesis]]: one oscillator that changes the frequency of another, from John Chowning's discovery to the Yamaha DX7.
- [[Reverb and delay|Background/Reverb and delay]]: echoes and artificial rooms built from delay lines, from Schroeder's designs to feedback delay networks and tape echo.
- [[Plucked strings|Background/Plucked strings]]: physical models of a plucked string, from the Karplus-Strong algorithm to digital waveguides and commuted synthesis.
- [[Aliasing|Background/Aliasing]]: why simple sawtooth and square oscillators sound harsh, and the bandlimited fixes, from BLIT and BLEP to PolyBLEP, with the cost of each.
- [[Dynamics processing|Background/Dynamics processing]]: compressors, limiters, clippers and sidechain compression, and how a master chain keeps a mix from clipping.
- [[Tape and vinyl character|Background/Tape and vinyl character]]: the wow, flutter, saturation, hiss, crackle and bit crushing of old media, and how each is recreated in software.
- [[Bells and struck metal|Background/Bells and struck metal]]: the inharmonic partials, beating and decay of bells and bowls, and their modal and additive synthesis, from Risset's bells on.
- [[Synthetic voices|Background/Synthetic voices]]: the source-filter model, vowel formants and formant synthesis of hums and choir vowels, and why speech is harder.
- [[Procedural sound effects|Background/Procedural sound effects]]: footsteps, water, wind and other effects made by code instead of recordings, and random variation against repetition.
- [[Gibberish voices|Background/Gibberish voices]]: wordless character voices in games, from Banjo-Kazooie and Animalese to Simlish and Undertale, and how they are made.
- [[Sounds from physics|Background/Sounds from physics]]: sounds from physics-engine contacts, with impact strength, material pairs, rolling loops and limits on contact floods.
- [[Subtractive synthesis|Background/Subtractive synthesis]]: oscillator waves shaped by filters, envelopes and LFOs, the method behind classic synth pads, basses and leads.
- [[Optimal transport between sounds|Background/Optimal transport between sounds]]: sliding the partials of one sound into those of another instead of crossfading.
- [[Fitting a synthesizer to a sound|Background/Fitting a synthesizer to a sound]]: finding the settings that match a recording, by search or with derivatives, before the program ships.
- [[Physical models with nonlinear parts|Background/Physical models with nonlinear parts]]: strings that glide after a strong pluck, gongs and collisions, computed in one stable step per sample.
- [[Neural audio models|Background/Neural audio models]]: networks that produce sound on phones, laptops and microcontrollers, with their size, delay and repeatability.
- [[Feedback delay networks|Background/Feedback delay networks]]: reverb from a few delay lines that feed each other, how to keep it stable and free of ringing, and what it costs.

How it connects: these are the sounds and effects inside the Ballad Falls mix. The FM voice plays notes on the melody, and its attack was the click in [[The mix, reviewed|Ballad Falls/What the ears found/The mix, reviewed]] ([[A gentler FM attack|Ballad Falls/Experiments/A gentler FM attack]]). The same review measured the reverb and the echo, and [[Stereo, measured|Ballad Falls/What the ears found/Stereo, measured]] split them into mid and side. A plucked-string model is a delay line in a loop, the same part that reverb and delay are built from. The app has pluck, harp and kalimba sounds ([[How the vibes were tuned|Ballad Falls/Mood words and vibes/How the vibes were tuned]]), but the project pages do not say how they are made. The Ballad Falls mix has a bus compressor and a limiter, and the mix review held the compressor out to show that the click does not come from it ([[The mix, reviewed|Ballad Falls/What the ears found/The mix, reviewed]]). The project decided to fix loudness in each voice's level, not with a limiter or a compressor on the mix ([[The sound and the words|Ballad Falls/Why it was decided/The sound and the words]]). The project pages do not say how the oscillators avoid aliasing. Dynamics processing touches the listening group, because a compressor and a limiter change the loudness that LUFS measures. Each voice and each effect also costs time on the audio thread, so this group connects to the real-time audio group and the voice budget.

### Music theory

- [[Modes|Background/Modes]]: the seven diatonic modes, their characteristic notes, modal chord moves like bVII to I, and their use in folk, film and game music.
- [[Lo-fi and jazz harmony|Background/Lo-fi and jazz harmony]]: seventh and extended chords, ii-V-I, inversions and voice leading, and how lo-fi hip hop uses them.
- [[MIDI|Background/MIDI]]: the standard for sending notes and control data between instruments and programs, with General MIDI and Standard MIDI Files.
- [[Progressions by style|Background/Progressions by style]]: the Andalusian cadence, folk modal progressions, quartal harmony and drones, and why each sounds as it does.
- [[Meter, swing and groove|Background/Meter, swing and groove]]: simple and compound meter, swing and shuffle, microtiming and groove, and J Dilla's loose timing.
- [[Polyrhythm and phase music|Background/Polyrhythm and phase music]]: cycles of different lengths, Reich's phase pieces, Eno's loops and Basinski's Disintegration Loops.
- [[Melody|Background/Melody]]: contour, steps and leaps, motifs and their development, phrases, call and response, and melodic expectation.
- [[Tuning and detuning|Background/Tuning and detuning]]: equal temperament, just intonation, cents and beating, detuned pads and pianos, and Thai and gamelan tunings.
- [[Geometry of chords|Background/Geometry of chords]]: chords as points, the smallest move between two chords, the best voicing of a whole progression, and chords through the Fourier transform.
- [[Balance and evenness in rhythm|Background/Balance and evenness in rhythm]]: four numbers that describe a rhythm on a circle, and two ways to make new rhythms from whole numbers.

How it connects: these pages describe the scales and chords that a piece of music is built from, so they are the raw material of the generative and adaptive music group. Lo-fi harmony meets the synthesis group through the worn sound of tape and vinyl. Ballad Falls exports a loop or an album as a MIDI file that carries the notes, with the drums on the General MIDI drum channel ([[How it works|Ballad Falls/How it works]]).

### Generative and adaptive music

- [[Ambient music and kankyo ongaku|Background/Ambient music and kankyo ongaku]]: music made to be part of the space around the listener, from Satie's furniture music to Brian Eno and Japanese environmental music.
- [[History of generative music|Background/History of generative music]]: from Mozart's dice game to Eno, Koan and the scores of Spore, Minecraft, No Man's Sky and Rain World.
- [[Algorithmic composition|Background/Algorithmic composition]]: Markov chains, grammars, rules and constraints, cellular automata and Euclidean rhythms, with the limits of each.
- [[Pink noise and smooth randomness|Background/Pink noise and smooth randomness]]: 1/f noise in music after Voss and Clarke, random walks, Perlin noise and other randomness that wanders.
- [[Adaptive music|Background/Adaptive music]]: game scores that follow play, with re-sequencing, layering, stingers, beat-timed transitions and iMUSE.
- [[Time, weather and seasons|Background/Time, weather and seasons]]: game music that follows the clock, weather and seasons, from Animal Crossing's hours to Zelda's fields.
- [[Silence in game music|Background/Silence in game music]]: games that leave long journeys without music, songs that arrive at a chosen moment, and experiments with and without music.
- [[Leitmotif and character themes|Background/Leitmotif and character themes]]: recurring themes for characters from Wagner to film and games, and how a theme is varied.
- [[Music-synced sound effects|Background/Music-synced sound effects]]: effects played in time and key with the music, as in Rez, Tetris Effect and Crypt of the NecroDancer.
- [[Lullabies|Background/Lullabies]]: songs that soothe infants, the features they share across cultures, and the research on why they calm.
- [[The Dirichlet distribution|Background/The Dirichlet distribution]]: random weights that add up to one, the concentration parameter, gamma-based sampling and random blends.
- [[Expectation and surprise in music|Background/Expectation and surprise in music]]: surprise and uncertainty in bits, what listeners like, and music that follows a curve of surprise.
- [[Constrained Markov models in music|Background/Constrained Markov models in music]]: melodies in a learned style that also end, fit and never copy as the rules say, with no retries.
- [[Structure in generated music|Background/Structure in generated music]]: repetition in real songs in numbers, how generators miss it, and plans from the top down.
- [[Neural models of written music|Background/Neural models of written music]]: networks that write notes, how large they are, what listeners say, and where they fail.

How it connects: ambient music is one of the sound worlds of the Ballad Falls vibes. The droning world comes from Eno, Steve Roach and kankyo ongaku records ([[How the vibes were tuned|Ballad Falls/Mood words and vibes/How the vibes were tuned]]), and the balance of the app keeps ambient, meandering loops beside tuneful ones ([[Measures and checks|Ballad Falls/Measures and checks]]). The article meets the synthesis group twice: Eno's echo unit and Yoshimura's Yamaha FM synthesizer.

### Listening and measurement

- [[Loudness perception|Background/Loudness perception]]: how people hear loudness, equal-loudness contours, masking, and LUFS measurement with ITU-R BS.1770.
- [[Listening tests|Background/Listening tests]]: ABX, MUSHRA and preference tests, the statistics behind them, and how generative music is evaluated.
- [[Music, emotion and words|Background/Music, emotion and words]]: how music conveys emotion, the valence-arousal model and its cues, and the words people use for timbre.
- [[Audio feature extraction|Background/Audio feature extraction]]: spectral centroid, RMS energy, onset density, tempo and chroma, what each says about music, and the tools that measure them.
- [[Measuring generated music|Background/Measuring generated music]]: distances between sets of music, a score for variety, trained raters, and which of them agree with listeners.

How it connects: these pages are how the Ballad Falls sound is judged. Loudness in LU sets the level of each voice and measures the joins of long pieces ([[Measures and checks|Ballad Falls/Measures and checks]], [[Long pieces|Ballad Falls/Long pieces]]), and the loudness range compares the mix with Mikey's records. Blind A/B albums are listening tests, and Mikey's ears are the acceptance test ([[The core|Ballad Falls/The core]], promise 7). The tests measure what the synthesis group makes.

### Rust and WebAssembly

- [[WebAssembly|Background/WebAssembly]]: the portable code format that runs compiled programs, such as Rust, in the browser.
- [[Building a Rust GDExtension in CI|Background/Building a Rust GDExtension in CI]]: compiling a Rust library for Godot and exporting the game in one automated run on a service such as GitHub Actions.
- [[Rust inside Godot|Background/Rust inside Godot]]: GDExtension, how a godot-rust library plugs into Godot 4, version rules, threads, and builds for Android and the web.
- [[godot-rust in depth|Background/godot-rust in depth]]: classes, properties, the Gd smart pointer, borrow checks, engine calls, threads, panics and hot reloading in godot-rust.
- [[Rust compile times|Background/Rust compile times]]: what cargo builds again and why, profiles, incremental builds, linkers, splitting crates, caches in CI, and measuring with cargo timings.
- [[Fast processor code in Rust|Background/Fast processor code in Rust]]: finding the slow part, loops that the compiler can turn into vector code, and faster versions that give the same bits.
- [[Unloading native libraries|Background/Unloading native libraries]]: why a plug-in with threads can crash a program as it closes, and how to keep a library in memory.
- [[Godot's servers from Rust|Background/Godot's servers from Rust]]: RenderingServer and PhysicsServer3D used directly instead of nodes, RIDs, MultiMesh, and when servers pay off.
- [[New browser features for games|Background/New browser features for games]]: WebGPU, WebCodecs, WebAssembly garbage collection, JSPI, Memory64 and Compression Streams, and which phones get them.

How it connects: WebAssembly is how the Rust core of Ballad Falls plays inside the browser's audio thread ([[How it works|Ballad Falls/How it works]]). Its rules for rounding and NaN values are part of [[Floating-point determinism|Background/Floating-point determinism]]. The recent changes to the Rust WebAssembly targets and tools are in the changes since Claude's training group.

### Low-level performance

- [[SIMD on ARM and WebAssembly|Background/SIMD on ARM and WebAssembly]]: Neon and WebAssembly SIMD, what automatic vectorization does and misses, and SIMD in Rust.
- [[Data-oriented design|Background/Data-oriented design]]: designing a program around its data and the steps that transform it, with structures of arrays and hot and cold fields.
- [[Memory allocation for games|Background/Memory allocation for games]]: object pools, free lists, arenas, per-frame allocators and garbage collection pauses.
- [[Fixed-point arithmetic|Background/Fixed-point arithmetic]]: fractions held in plain integers, the Q format, overflow and saturation, and its use in Doom and on the Game Boy Advance.
- [[Caches on budget ARM chips|Background/Caches on budget ARM chips]]: cache lines, the in-order Cortex-A53 and its stalls on a miss, small level 2 caches, prefetching and slow linked lists.
- [[Spatial partitioning|Background/Spatial partitioning]]: grids, spatial hashing, quadtrees, bounding volume trees and sweep and prune, for finding nearby objects without testing every pair.
- [[Measuring small speed changes|Background/Measuring small speed changes]]: noise between runs, taking turns, the minimum and the spread, and clock speeds of graphics processors.
- [[Threads on phones|Background/Threads on phones]]: game, render and worker threads, job systems and work stealing, big and little cores, false sharing and heat.
- [[Entity component systems|Background/Entity component systems]]: entities as IDs, components as data, archetype and sparse set storage, EnTT, Flecs and Bevy, and when an ECS is not needed.
- [[Low-end Android as a target|Background/Low-end Android as a target]]: Android (Go edition), memory limits and how to detect a low-memory phone, big and little cores, heat, and testing on cheap phones.
- [[Budget phones in use today|Background/Budget phones in use today]]: the chips, memory and Android versions of cheap phones in Africa, Asia and South America, the 2026 memory shortage, and where device statistics come from.
- [[8-bit and 16-bit tricks|Background/8-bit and 16-bit tricks]]: sprite limits and flicker on the NES and Game Boy, palette swaps, tiles, mid-screen scrolling and Mode 7.
- [[Classic engine source code|Background/Classic engine source code]]: the Doom, Quake and Build engine source releases, their licenses, and the Game Engine Black Books.

How it connects: the golden tests of the Rust core run on WebAssembly and on Arm (`aarch64` and `armv7`), the two kinds of target in this article ([[The core|Ballad Falls/The core]]). [[Speed on phones|Ballad Falls/Speed on phones]] measures the core's time on cheap phones. The project pages do not say that the core uses SIMD. Fixed-width WebAssembly SIMD keeps the rounding rules of floating-point determinism, and relaxed SIMD does not, so this group touches the randomness and determinism group. The last two pages are about old consoles and PC engines that ran fast on very little memory and processor time.

### Changes since Claude's training

- [[Android changes for game developers|Background/Android changes for game developers]]: the Android 13 to 17 and Google Play rules for small games, from target API levels and 16 KB pages to background audio and developer verification.
- [[Rust changes for games and WebAssembly|Background/Rust changes for games and WebAssembly]]: the Rust 2024 edition, the renamed and changed WebAssembly targets, the new home of wasm-bindgen, and newly stable features, up to Rust 1.100.
- [[Godot 4 release history|Background/Godot 4 release history]]: what each Godot release from 4.0 to 4.8 changed for 2D, the Compatibility renderer, Android, the web, GDScript, physics and audio, with the renamed and removed APIs.

How it connects: the Ballad Falls Android app runs the Rust core as native code on Android's own audio, so the music goes on with the screen off ([[How it works|Ballad Falls/How it works]]). Native code must support 16 KB pages, and background audio needs a foreground service. The app is on F-Droid first and on Google Play later ([[Platforms and how the work ran|Ballad Falls/Why it was decided/Platforms and how the work ran]]). The audio rules touch the real-time audio group, and the Arm phones touch the low-level performance group. The Rust core is built for the browser target `wasm32-unknown-unknown` ([[The core|Ballad Falls/The core]]), the target whose features, C calling convention and link errors changed from 2024 to 2026. So the Rust changes touch the Rust and WebAssembly group.

### Randomness, hashing and determinism

- [[Seeded randomness|Background/Seeded randomness]]: generators that give the same numbers from the same seed, and separate random streams.
- [[Non-cryptographic hashing|Background/Non-cryptographic hashing]]: fast hashes such as FNV, MurmurHash and xxHash, the avalanche test, stable results and counter-based generators.
- [[Floating-point determinism|Background/Floating-point determinism]]: why the same math can give different results on different machines, and how programs keep it identical.
- [[Deterministic replays|Background/Deterministic replays]]: what Jolt and Box2D need to repeat a simulation, Jolt in Godot 4.4, recording inputs or states, seeds, and testing determinism.
- [[Automated testing of 3D games|Background/Automated testing of 3D games]]: headless runs, test frameworks with simulated input, simulation checks, recorded frames and benchmarks.
- [[Property-based testing|Background/Property-based testing]]: rules checked on many random inputs, generators, shrinking a failure, saved seeds, how many cases to run, and proptest.
- [[Comparing rendered images|Background/Comparing rendered images]]: exact and fuzzy comparison, RMSE, SSIM and FLIP, limits, reference pictures, and checks that need no reference.
- [[Software Vulkan drivers|Background/Software Vulkan drivers]]: lavapipe and SwiftShader, which draw on the processor, how a test runs Godot on them without a screen, and what they can and cannot show.
- [[Native crashes|Background/Native crashes]]: exit codes, crash dumps, names in a call stack, Godot's crash handler and crashes that appear in only some runs.
- [[Parallel work in Git|Background/Parallel work in Git]]: merges that are clean but broken, trial merges, ignore rules that hide files, and checks on GitHub.

How it connects: Seeded randomness and Floating-point determinism are what make a Ballad Falls code play the same notes and samples on every device ([[The core|Ballad Falls/The core]], promise 3). They also make one Broken Friends seed give the same zone, caves and water on every computer ([[Caves|Broken Friends/Caves]], [[Water bodies|Broken Friends/Water bodies]]). The testing pages are the background of its bot and its picture checks ([[Playtest recorder and autoplay|Broken Friends/Playtest recorder and autoplay]]).

### Procedural generation

A session that will change a generator starts at the [[Expert guide to procedural generation|Hub/Expert guide to procedural generation]], which leads to these pages.

- [[Procedural generation|Background/Procedural generation]]: the overview: what it is, its families of methods, the questions that sort generators, and where it is used.
- [[Constraint-based generation|Background/Constraint-based generation]]: a designer states what is valid and a solver finds it, with proofs of play, the costs, and the limits from tiling theory.
- [[Measuring variety|Background/Measuring variety]]: numbers for how different a generator's results are, and which of them agree with people.
- [[Uses of procedural generation|Background/Uses of procedural generation]]: what it does outside games, from film forests and spacecraft parts to nerve cells and exam questions.
- [[Grammars and rewriting|Background/Grammars and rewriting]]: results grown by replacing parts: building fronts, graphs of quests and maps, MarkovJunior, and rules that a program finds.
- [[Sampling in procedural generation|Background/Sampling in procedural generation]]: drawing results at random so that good ones are likely, and the exact methods for fair mazes, trees and varied sets.
- [[Quality diversity search|Background/Quality diversity search]]: filling a map with many good results that differ, before release, and what it costs.
- [[Neural cellular automata|Background/Neural cellular automata]]: one tiny learned rule for every cell that grows textures and shapes and heals damage.
- [[Reaction-diffusion patterns|Background/Reaction-diffusion patterns]]: spots, stripes and mazes from two spreading substances: the conditions, a short program, and the coats of animals.
- [[Open-ended generation|Background/Open-ended generation]]: why generators stop surprising, and systems that try to keep making new challenges.
- [[Machine learning for game levels|Background/Machine learning for game levels]]: models that learn to make levels from a few examples or a reward, and how many of their levels can be finished.
- [[Programs that write generators|Background/Programs that write generators]]: finding the rules behind a shape, and language models that write and improve generators as ordinary code.
- [[Generated worlds for training machines|Background/Generated worlds for training machines]]: scenes and games made so that robots and agents can practice, and what they teach about variety.
- [[Neural world models|Background/Neural world models]]: networks that draw a game or make its land as it is visited, and which of them obey a seed.
- [[Generated puzzles|Background/Generated puzzles]]: making puzzles that can be solved, have no shortcut and are as hard as wanted, and which measures agree with people.
- [[Generation in any order|Background/Generation in any order]]: how each part of a world comes out the same whichever part is made first, and what cannot be made that way.
- [[Learning taste from choices|Background/Learning taste from choices]]: finding the settings that a person likes from a few choices, and how many questions it takes.
- [[Depression filling|Background/Depression filling]]: raising each closed hollow of a height grid to its spill level, as Priority-Flood does.
- [[Flow accumulation|Background/Flow accumulation]]: how much of a height grid drains through each cell, and the D8 and split-flow methods.
- [[Noise for terrain and placement|Background/Noise for terrain and placement]]: value, Perlin, simplex and OpenSimplex2 noise, fractal layers, domain warping, and Poisson disk sampling for scattering objects.
- [[Wave function collapse|Background/Wave function collapse]]: building tilemaps and levels whose every small patch matches an example, and the games that shipped with it.
- [[2D level generation|Background/2D level generation]]: Spelunky's room templates, rhythm-based platformer levels, mission and space grammars, and keeping generated levels playable.
- [[Seeded variety that stays good|Background/Seeded variety that stays good]]: rules, templates and weighted choices that keep generated planets, creatures and loot varied and good, and measuring a generator's expressive range.
- [[Generated names and text|Background/Generated names and text]]: Markov chains from Shannon's letter approximations, Tracery grammars, and filters against rude generated names.
- [[The demoscene and size-coding|Background/The demoscene and size-coding]]: 4K and 64K intros, procedural content, executable packers, and Farbrausch's tools and .kkrieger.
- [[Tilemaps and autotiling|Background/Tilemaps and autotiling]]: tile sets, autotiling by sides and corners, the 47-tile blob set, Wang tiles and Godot's TileMapLayer.
- [[Aperiodic tilings|Background/Aperiodic tilings]]: floors of one or a few stones that never repeat, and how to find any tile from a short address.
- [[Terrain erosion|Background/Terrain erosion]]: how rivers, frost and slides wear land into ridges, valleys and fans, and the hydraulic, thermal and stream-power methods that imitate them.
- [[Landscape evolution solvers|Background/Landscape evolution solvers]]: land worn by rivers from one equation: the steady state in one pass, the implicit step with its pseudocode, a formula for any time, and the methods of 2024 to 2026 for graphics cards.
- [[River channel patterns|Background/River channel patterns]]: straight, meandering, braided and anabranching rivers, cutoffs and oxbow lakes, steps and pools, deltas, fans, and how lakes form.
- [[River network laws|Background/River network laws]]: the numbers that nearly all rivers share, networks that lose the least energy, random trees, and how to turn a network into land.
- [[Measuring terrain realism|Background/Measuring terrain realism]]: numbers that say how much generated land resembles real land, with the method and its blind spots.
- [[Fitting a generator to examples|Background/Fitting a generator to examples]]: finding the settings that make a generator match a real place or a wish: a short search program, tolerances and newer neural methods.
- [[Waterfalls in nature|Background/Waterfalls in nature]]: how falls form over hard rock and hanging valleys and retreat upstream, their kinds, plunge pools, spray zones and ice.
- [[Caves in nature|Background/Caves in nature]]: karst, lava, sea, glacier and talus caves, sinkholes, phreatic tubes and vadose canyons, speleothems, cave water, light zones and the giant chambers.
- [[Soil and rock color|Background/Soil and rock color]]: why soil is red, yellow, brown, black, gray or white, Munsell color notation, red beds and dark basalt, desert varnish, and the black char and white ash of burned ground.
- [[Procedural plants|Background/Procedural plants]]: L-systems and turtle drawing, space colonization, Leonardo's rule and the pipe model for branch thickness, meshes from branch skeletons, and SpeedTree.
- [[Plant communities by program|Background/Plant communities by program]]: stands of plants that grew up together: a short model of shade, death and seeds, and how to use it as stored tiles.
- [[Procedural caves|Background/Procedural caves]]: caves from noise, cellular automata, grammars and paths through rock, passage shapes, and what Minecraft and Deep Rock Galactic do.
- [[Percolation in random fields|Background/Percolation in random fields]]: why a noise cave above about 16 percent of open space is one connected system, and how to find the exact level for one cave.
- [[Procedural rivers and lakes|Background/Procedural rivers and lakes]]: rivers cut from drainage or grown first, channel size from discharge, beds, confluences and engine water tools.
- [[Procedural waterfalls|Background/Procedural waterfalls]]: kinds of fall by slope and flow, the path and break-up of falling water, plunge pool depth, and ground that fits the water.
- [[Procedural rock formations|Background/Procedural rock formations]]: weathering rules, implicit arches and hoodoos on height fields, cliffs from blocks, and rock piles.
- [[Cracks, fragments and soft cells|Background/Cracks, fragments and soft cells]]: how cracks age, why the average broken stone is a cube and how to make such stones, and soft cells that fill space with no corners.
- [[Rock landforms in nature|Background/Rock landforms in nature]]: how layers and joints make hoodoos, arches, mesas, tors, domes, basalt columns and yardangs.
- [[Landscape types and their sizes|Background/Landscape types and their sizes]]: how high, how steep and how far apart: even valleys, badlands, karst cones, canyons, pillars, cinder cones and fans.
- [[Crystal shapes|Background/Crystal shapes]]: crystal systems and habits, minerals with their usual forms and colors, geodes, the giant crystals of Naica, color zones, and salt mines.
- [[Colored lakes and rivers|Background/Colored lakes and rivers]]: why some water is pink, red, bright green or blue, from salt algae and metals to the rings of a hot spring.
- [[Rocks with unusual colors|Background/Rocks with unusual colors]]: green and blue over copper ore, orange on rock from the mantle, red salt, lilac lithium rock, and the iron that makes stripes.
- [[Mineral chimneys|Background/Mineral chimneys]]: black smokers, the white towers of Lost City, tufa towers and salt pillars, with their heights.
- [[Penitentes|Background/Penitentes]]: blades of snow and ice that point at the noon sun, on Earth, Pluto and perhaps Europa, and sharp crests in salt.
- [[Surfaces of other worlds|Background/Surfaces of other worlds]]: the sulfur of Io, metal frost on Venus, the smog and dunes of Titan, and what a carbon planet might be.
- [[Tar seeps and asphalt lakes|Background/Tar seeps and asphalt lakes]]: the Pitch Lake, the pits of Los Angeles, and how asphalt holds animals.
- [[Geysers and hot springs|Background/Geysers and hot springs]]: how a geyser fills, boils and erupts, why some keep time, and how terraces and mudpots form.
- [[Dry lakes and salt flats|Background/Dry lakes and salt flats]]: rings of minerals, mud cracks, salt polygons, and the stones that ice pushes across a playa.
- [[Sand dunes and ripples|Background/Sand dunes and ripples]]: which wind makes which dune, the two angles of the steep side, and grid methods that build dunes.
- [[Self-organized ground patterns|Background/Self-organized ground patterns]]: plant bands, fairy circles, stone rings and frost polygons: which slope and climate gives which, with sizes and short equations.
- [[Paths and trails on terrain|Background/Paths and trails on terrain]]: the way of least effort over hills, when a path should zigzag, road networks, and trails that grow from many walks.
- [[Quicksand|Background/Quicksand]]: a loose stack of sand that turns liquid, how deep a body sinks, and how to get out.
- [[Natural light in dark places|Background/Natural light in dark places]]: glowworms, flashing seawater, stones that glow under ultraviolet light, and blue sulfur flames.
- [[Erosion-like noise|Background/Erosion-like noise]]: gullies and ridges from stripes along the slope with no simulation, and a direct solution of an erosion law.
- [[Voronoi diagrams|Background/Voronoi diagrams]]: cells around points, evening them out with Lloyd's method, cellular noise and cracked rock.
- [[Gyroids|Background/Gyroids]]: a repeating surface that splits space into two tunnel networks, with its simple formula.
- [[Layered world generation|Background/Layered world generation]]: the order of generation stages in Dwarf Fortress and Minecraft, and layers with padding for endless worlds.
- [[Checking generated worlds|Background/Checking generated worlds]]: property tests, stored hashes, statistics and automatic players that test a generator over many seeds.
- [[Persistent homology|Background/Persistent homology]]: telling real peaks, lakes and cave loops from small bumps, with a short algorithm and a formula that counts loops.
- [[Blue noise and hyperuniformity|Background/Blue noise and hyperuniformity]]: random points and masks without clumps or gaps, how to measure them, and a small tile that spreads things evenly at every density.
- [[Noise from waves and impulses|Background/Noise from waves and impulses]]: noise with a chosen size, direction and roughness, crisp stripes from a formula, and what each kind costs.
- [[Divergence-free noise|Background/Divergence-free noise]]: swirling flow for dust, smoke and water from noise, around obstacles and along surfaces, with no fluid simulation.

How it connects: the first two pages are the drainage step of the Broken Friends world generator. Priority-Flood fills the basins and D8 flow carves the riverbeds. From them come the lakes, rivers and ponds ([[Water bodies|Broken Friends/Water bodies]]) and the waterfalls ([[Waterfalls|Broken Friends/Waterfalls]]). The seed decides which basins hold water, so this group also uses seeded randomness. Noise and wave function collapse are the general tools of world generation, and 2D level generation is the craft of making generated levels fair. The pages named procedural give published methods for the caves, rivers, falls and rocks that the game makes in its own way ([[How a zone is made|Broken Friends/How a zone is made]], [[Rivers and falls as one shape|Broken Friends/Rivers and falls as one shape]], [[Cave shapes in code|Broken Friends/Cave shapes in code]], [[Rock forms|Broken Friends/Rock forms]]). The five nature pages (erosion, rivers, waterfalls, caves and rock landforms) and the page on soil and rock color describe the real places that the Broken Friends terrain, water and cave recipes imitate ([[Zone recipe|Broken Friends/Zone recipe]], [[Caves|Broken Friends/Caves]]). Procedural plants is the method family behind the seeded shrubs of the ground scatter ([[Ground scatter|Broken Friends/Ground scatter]]).

### Drawing on weak GPUs

- [[Surface nets|Background/Surface nets]]: building a mesh from a 3D grid of values, with one vertex in each cell that the surface crosses.
- [[Meshes from distance samples|Background/Meshes from distance samples]]: methods of 2023 to 2026 that get sharp edges and thin walls out of the same grid of distances.
- [[Marching squares and marching cubes|Background/Marching squares and marching cubes]]: contour lines and surfaces from a grid of numbers, the case tables and their ambiguous cells.
- [[Cracks and seams in generated meshes|Background/Cracks and seams in generated meshes]]: gaps between blocks and levels of detail, T-junctions, transition cells, skirts and holes in terrain.
- [[Smooth blending of distance fields|Background/Smooth blending of distance fields]]: soft unions of shapes, their side effects, and what they do to the distance.
- [[Lipschitz bounds for distance fields|Background/Lipschitz bounds for distance fields]]: why one value of a distance can clear a whole block, the bounds of blends, noise and bends, and exactly how thin a tunnel a grid can lose.
- [[Horizon maps and sky visibility|Background/Horizon maps and sky visibility]]: precomputed light from the sky and the sun for land that does not change.
- [[Shader compilation stutter|Background/Shader compilation stutter]]: hitches when a pipeline compiles at first draw, and pipeline caches, precompiling, ubershaders and Godot's shader baker.
- [[Color and transparency|Background/Color and transparency]]: sRGB and linear color, straight and premultiplied alpha, and the dark fringes and halos at soft sprite edges.
- [[Drawing only what changed|Background/Drawing only what changed]]: dirty rectangles, damage regions, on-demand rendering, frame rate caps and idling when hidden, for battery and heat.
- [[Screens, scaling and notches|Background/Screens, scaling and notches]]: base resolutions, stretch modes, aspect ratios, integer scaling for pixel art, pixel density and safe areas around notches.
- [[Particles on a budget|Background/Particles on a budget]]: processor and graphics processor particles, overdraw from blended layers, update rates, culling and animated textures.
- [[Text and fonts in games|Background/Text and fonts in games]]: glyph caches, signed distance field and MSDF fonts, text shaping with HarfBuzz and line breaking for Thai.
- [[Vector graphics on the GPU|Background/Vector graphics on the GPU]]: exact curves in shaders, stencil-then-cover, antialiasing edges, and the Skia, NanoVG and Vello libraries.
- [[Cheap 2D lighting|Background/Cheap 2D lighting]]: lights, normal maps, shadows and cheaper glows on weak GPUs
- [[Godot's Mobile renderer and draw calls|Background/Godot's Mobile renderer and draw calls]]: what the Mobile renderer leaves out, its light limits, what adds draw calls, and MultiMesh, culling and visibility ranges.
- [[Profiling Godot on a laptop GPU|Background/Profiling Godot on a laptop GPU]]: where frame time goes in a Godot 4 game on a laptop: the profiler, monitors, command-line options, RenderDoc, Intel GPA, Vulkan timestamps, and how to tell CPU-bound from GPU-bound.
- [[Integrated laptop GPUs|Background/Integrated laptop GPUs]]: how GPUs built into laptop processors share memory and power, and why fill rate, transparent layers and full-screen effects cost the most.
- [[Frame pacing and hitches on PC|Background/Frame pacing and hitches on PC]]: why uneven frames feel rough, V-Sync modes and variable refresh rate, 1% lows, loading off the main thread, and laptop power.
- [[A 2D renderer from scratch|Background/A 2D renderer from scratch]]: a minimal sprite renderer on OpenGL ES or WebGL: buffers, batching, texture atlases, instancing and calls that stall.
- [[GPU driver quirks on Android|Background/GPU driver quirks on Android]]: known OpenGL ES driver bugs on Adreno, Mali and PowerVR, shader precision, limits and extensions, and ANGLE.
- [[Art without imported files in 3D|Background/Art without imported files in 3D]]: meshes, patterns and colors made in code (distance functions, surface nets, shader noise, vertex colors) and their cost.
- [[Wet fur, dirt and tears|Background/Wet fur, dirt and tears]]: why wet surfaces look darker, and showing wetness, dirt and wounds with vertex colors, masks and decals.
- [[Depth testing and overdraw|Background/Depth testing and overdraw]]: the depth buffer, early depth tests, the depth prepass, draw order, kinds of transparency, tile-based GPUs and reverse-Z.
- [[Mipmaps and texture seams|Background/Mipmaps and texture seams]]: smaller copies of a texture, how the level is chosen, and the dotted lines where a texture position jumps.
- [[Real-time water rendering|Background/Real-time water rendering]]: Fresnel reflection, absorption with depth, Gerstner and FFT waves, flow maps, shore foam, reflections, and water on weak GPUs.
- [[Fog and aerial perspective|Background/Fog and aerial perspective]]: Rayleigh and Mie scattering, fog, mist, haze and smog, distance and height fog in games, volumetric fog and sky models, and their cost.
- [[Light shafts and volumetric light|Background/Light shafts and volumetric light]]: crepuscular rays and the Tyndall effect, beam meshes, screen-space light scattering, ray marching and froxel fog, and their cost.
- [[Terrain texturing by slope and height|Background/Terrain texturing by slope and height]]: splat maps, ground materials chosen by height and slope, height-based blending, triplanar mapping, breaking up tiling, and the texture cost on weak GPUs.
- [[Procedural meshes in Godot|Background/Procedural meshes in Godot]]: the mesh classes of Godot, vertex formats, winding, normals and tangents, seams between pieces, bounding boxes, levels of detail and upload.
- [[Changing terrain while a game runs|Background/Changing terrain while a game runs]]: the copies of the ground that a crater has to change, the calls in Unity and Terrain3D, collision, holes, and lids over pits.
- [[Geometry clipmaps|Background/Geometry clipmaps]]: nested grids that follow the viewer over a height map, the blend between levels, reach and cost, and Terrain3D.
- [[Shadow maps|Background/Shadow maps]]: the depth picture from the light, saw-toothed edges, acne, detached and crawling shadows, cascades, cost, and the settings in Godot.
- [[Loading worlds in the background|Background/Loading worlds in the background]]: streaming on other threads, time limits for each frame, steps that cannot be split, thread pools, and how games hide a load.

How it connects: surface nets mesh the Broken Friends caves from a signed distance field, and the bear model uses the same crate ([[Caves|Broken Friends/Caves]]). The project side of drawing on a weak GPU is in [[Integrated GPU speed|Broken Friends/Integrated GPU speed]] and [[Water rendering|Broken Friends/Water rendering]]. The water, overdraw, fog and light-shaft pages are the background of the Broken Friends water cost rows and of [[Smog and the smoke edge|Broken Friends/Smog and the smoke edge]] and [[Cave light|Broken Friends/Cave light]]. Clipmaps, shadow maps and meshes made in code are the background of [[How the game is built|Broken Friends/How the game is built]].

### Animation and pictures

- [[Cutout animation|Background/Cutout animation]]: animation made by moving flat cut-out figures, from Lotte Reiniger's silhouettes to Monty Python and digital puppets.
- [[Shadow play|Background/Shadow play]]: puppetry with flat, jointed figures held between a light and a screen, the old craft behind silhouette animation.
- [[Background removal|Background/Background removal]]: cutting a figure out of a photo, from blue screens and matting to deep models such as BiRefNet, and the fringes they leave.
- [[Picture licenses|Background/Picture licenses]]: public domain, the Creative Commons licenses, stock photo licenses and what each asks of a reuser.
- [[Animating on twos|Background/Animating on twos]]: holding each drawing for two frames, frame rates and judder, film grain and boil.
- [[Animating a drawn figure by program|Background/Animating a drawn figure by program]]: from one flat picture to a moving figure, with a view chosen for each limb, and models that draw hidden parts.
- [[Automatic anticipation and follow-through|Background/Automatic anticipation and follow-through]]: formulas that add a wind-up, an overshoot and late parts to a plain movement, and a way to bend a paper part.
- [[Timing of natural movement|Background/Timing of natural movement]]: how fast a hand moves from rest to rest and along a curve, which moment meets the beat, and small movements at rest.
- [[Falling leaves and paper|Background/Falling leaves and paper]]: why leaves flutter or tumble, and a small model that does both.

How it connects: these pages are the craft and the rules behind Bent Fables. The app cuts its puppets from photos with a background removal model, moves them as cutouts, holds each drawing for two or three frames and lays a paper grain over them ([[How it works|Bent Fables/How it works]]). Its pictures must have licenses that allow the use. Synthetic grain draws its noise from seeded random numbers, so this group touches the randomness and determinism group.

### Physics

- [[Fixed timesteps|Background/Fixed timesteps]]: physics on a fixed step with an accumulator, interpolation for smooth drawing, the spiral of death, and screens above 60 Hz.
- [[Ragdoll joints and solver stability|Background/Ragdoll joints and solver stability]]: why ragdolls jitter or blow up, and how iterations, substeps, mass ratios, joint limits, soft constraints and sleeping help.
- [[Tunneling and CCD|Background/Tunneling and CCD]]: fast bodies passing through thin ones, sweep-based CCD and speculative contacts, Jolt's motion quality, and their costs.
- [[Cheap physics in a large 3D world|Background/Cheap physics in a large 3D world]]: collision layers, the broad phase, sleeping, simple shapes, height fields against meshes, and simulating only near the player.
- [[Buoyancy and drag in game physics|Background/Buoyancy and drag in game physics]]: Archimedes' principle, stability, the drag equation, sample points and submerged volume in engines, damping as drag, and floating bodies of many parts.
- [[Jolt Physics in Godot|Background/Jolt Physics in Godot]]: how Godot's default 3D physics engine differs from the older one, height maps and mesh shapes, ghost collisions, character queries, limits and warnings.
- [[Height queries on terrain|Background/Height queries on terrain]]: why the nearest point, a blend and two triangles give different ground heights, in Jolt and in Terrain3D.

How it connects: these pages are about the rigid-body step that the ragdoll and cloth group below builds on. A fixed step also keeps a simulation repeatable, so this group touches the randomness and determinism group. Broken Friends runs on Jolt ([[How the game is built|Broken Friends/How the game is built]]).

### Ragdolls, soft bodies and cloth

- [[Active ragdolls|Background/Active ragdolls]]: ragdolls whose joints are driven by motors, so they can stand, balance and react, from SIMBICON to Euphoria and Human: Fall Flat.
- [[Verlet and position-based dynamics|Background/Verlet and position-based dynamics]]: particles that keep their last position, constraints solved by relaxation, and PBD and XPBD for cloth, rope and soft bodies.
- [[Rope simulation|Background/Rope simulation]]: one exact distance, chains of points that stretch, long range attachments, small steps, and ropes that bend around corners.
- [[Plush squish and secondary motion|Background/Plush squish and secondary motion]]: squash and stretch and follow-through from animation, shape matching, and spring bones such as Godot's SpringBoneSimulator3D.
- [[Cloth, thread and seams|Background/Cloth, thread and seams]]: mass-spring and constraint-based cloth, Provot's stretch limit, implicit integration, rope as a chain of particles, and tearing by splitting vertices.
- [[Ragdolls and dismemberment in 3D|Background/Ragdolls and dismemberment in 3D]]: ragdolls built from bodies and joints, switching from animation, partial ragdolls, breaking off limbs and settling.

How it connects: these pages are the physics of the Broken Friends teddy bear. The bear tumbles as a ragdoll of capsules joined by cone-twist joints, and a dangling limb is a chain of Verlet points on a thread, and a seam frays and tears under hits ([[Coming apart|Broken Friends/Coming apart]]). The bear should feel soft and plush ([[The bear|Broken Friends/The bear]]), which is the subject of squash, stretch and secondary motion. The group touches the animation and pictures group, because the animation principles come from hand-drawn animation.

### Animation, movement and AI

- [[Procedural animation|Background/Procedural animation]]: animation that code computes during play, inverse kinematics from two-bone IK to FABRIK, feet on uneven ground and Rain World's creatures.
- [[Third-person character movement|Background/Third-person character movement]]: how Super Mario 64, Overgrowth, Shadow of the Colossus, Uncharted, Horizon Zero Dawn, Death Stranding, Grow Home and Gibbon move their heroes.
- [[Momentum in player movement|Background/Momentum in player movement]]: friction, speed in the air, slopes and slides, from Quake, Source and Team Fortress 2 to Tribes, Titanfall and Super Mario 64.
- [[Skeletal animation|Background/Skeletal animation]]: bones, skinning, blend spaces, layers, state machines, root motion and sliding feet.
- [[Gaits for a body with missing limbs|Background/Gaits for a body with missing limbs]]: how three-legged dogs, insects with lost legs, damaged robots and Spore's creatures find a way to move.
- [[Body size and gait|Background/Body size and gait]]: the Froude number, why small bodies take quick steps, running with a foot always on the ground, toddlers and bears.
- [[Swimming in land mammals|Background/Swimming in land mammals]]: drag-based paddling, the dog paddle against land gaits, mink, muskrats and polar bears, wave drag at the surface, and water therapy after limb loss.
- [[Cuteness in character design|Background/Cuteness in character design]]: the baby schema and its tests, Mickey Mouse and the teddy bear, characters of cloth and yarn, and clumsy movement.
- [[Virtual pets|Background/Virtual pets]]: creatures with needs and wishes of their own, from Tamagotchi and The Sims to Trico, and how children treat a robot dog and a stuffed one.
- [[Teddy bear|Background/Teddy bear]]: mohair, disk joints, wood wool and stitched faces, how the bear's shape changed after 1903, and how old bears wear out and are repaired.
- [[Getting up after a fall|Background/Getting up after a fall]]: how people, cockroaches and robots right themselves, blending from a ragdoll into animation, and simulated characters that learn to stand.
- [[Platformer controllers|Background/Platformer controllers]]: variable jump height, gravity in phases, coyote time, jump buffering and corner correction, from Celeste and Psychonauts 2 to physics-based jumps.
- [[Character controllers|Background/Character controllers]]: collide and slide, skin and margin, recovery from overlap, capsules, slope limits, steps and ground snapping in PhysX, Jolt, Rapier, Unity and Godot.
- [[Pathfinding and steering|Background/Pathfinding and steering]]: the A* search, navigation meshes, flow fields for large crowds, and Reynolds' boids.
- [[AI for many simple agents|Background/AI for many simple agents]]: state machines, behavior trees, utility systems and goal-oriented planning, with their cost when many characters run at once.
- [[Third-person cameras|Background/Third-person cameras]]: following with dead zones and damped springs, keeping walls out of the view with ray and sphere casts, and John Nesky's "50 Camera Mistakes".
- [[Springs and smoothing|Background/Springs and smoothing]]: smoothing that does not depend on the frame rate, damped springs, and when they become unstable or too fast.
- [[Hysteresis|Background/Hysteresis]]: two limits instead of one, so that a state does not flicker near the edge.
- [[Gamepad-first controls|Background/Gamepad-first controls]]: radial dead zones and response curves, buttons and menus with no mouse, context actions such as climbing in Breath of the Wild, and rumble.
- [[Game feel and juice|Background/Game feel and juice]]: Swink's six parts of game feel, "Juice It or Lose It", screen shake, hit-stop, easing and particles, and the case against too much juice.
- [[Responsiveness of game controls|Background/Responsiveness of game controls]]: what a delay costs the player in experiments, and ways to show weight without a slow answer.
- [[Gaits from oscillators|Background/Gaits from oscillators]]: one clock for each leg that feels the load, so that walks, trots and gaits with a lost leg appear by themselves.
- [[Motion matching|Background/Motion matching]]: playing the recorded frame that fits best, and cutting between motions without a pop.
- [[Learned controllers for simulated characters|Background/Learned controllers for simulated characters]]: networks trained to move a simulated body, what they cost, and how one game used them.

How it connects: the Broken Friends bear has no skeleton and no animation clips; code places each part in every physics step, and the limbs it still has choose its gait, so it walks, hops, crawls or drags itself ([[The bear|Broken Friends/The bear]]). On a wall, each hand and foot holds a place of its own ([[Climbing|Broken Friends/Climbing]]). This group touches the ragdolls group, because a hard hit turns the moving bear into a ragdoll. The camera, the gamepad and juice decide how moving the bear feels to the player.

### Game design

- [[Fairness in physics games|Background/Fairness in physics games]]: QWOP, Happy Wheels, Getting Over It, Fall Guys and Totally Accurate Battle Simulator, failure as comedy, exact controls against chaos, and repeatable physics.
- [[Ability-based design|Background/Ability-based design]]: design that starts from what a person or a character can do, statistics derived from a body, movement that comes from physics, and the Xbox input guideline.
- [[Teaching without words|Background/Teaching without words]]: World 1-1 of Super Mario Bros., the four steps of kishōtenketsu in Mario levels, and Portal 2's test chambers.
- [[Telegraphing hazards|Background/Telegraphing hazards]]: anticipation, attack startup and tells, delayed attacks, warnings for sight and sound, human reaction time, and platforms that sink or break.
- [[Playtesting|Background/Playtesting]]: watching, thinking aloud, questionnaires and play records, and the RITE method, which fixes a problem and tests the fix with the next player.
- [[Motion sickness in games|Background/Motion sickness in games]]: why a moving camera makes people sick, what studies of ordinary screens found, and the camera settings that help.
- [[Tuning games from feedback|Background/Tuning games from feedback]]: how a player's note becomes a changed number: the cause under a request, Sid Meier's double or halve, a test space, and a program that searches.
- [[Difficulty and flow in games|Background/Difficulty and flow in games]]: the idea of flow, experiments for and against a middle level of difficulty, hidden adjustment, assists, and pacing in waves.
- [[Failure and respawning in games|Background/Failure and respawning in games]]: what a mistake costs, from arcade coins to instant retries, setbacks kept on purpose, falls, and what players and designers say about failure.
- [[Boundaries of game worlds|Background/Boundaries of game worlds]]: how games end their maps, from invisible walls to deadly storms, and why PUBG changed its zone to hurt by time and not by distance.
- [[Climbing in games|Background/Climbing in games]]: climb-anywhere walls, one control for each hand, stamina bars, routes and rest, and falls, from Shadow of the Colossus to Peak and Cairn.
- [[Swinging and grappling in games|Background/Swinging and grappling in games]]: who picks the hook point, pendulums against pulling, letting go, and how players learn it, from Bionic Commando and Spider-Man 2 to Halo Infinite.
- [[Obstacle courses in games|Background/Obstacle courses in games]]: the parts of a course, rhythm and rest, ideas taught in four steps, and how Fall Guys balanced skill, chaos and funny falls.
- [[Traversal in games|Background/Traversal in games]]: travel as the game itself: the loads and slopes of Death Stranding, the mud of SnowRunner, the legs of Baby Steps, and hills that hide what is behind them.
- [[Wayfinding in games|Background/Wayfinding in games]]: how players find their way: mental maps, landmarks with different sides, light, the guiding wind of Ghost of Tsushima, and the argument about yellow paint.
- [[Curiosity and exploration in games|Background/Curiosity and exploration in games]]: gaps in knowledge, fog and odd things that draw players off the path, goals that hold them on it, and Outer Wilds, where knowledge is the only reward.
- [[Deliveries in games|Background/Deliveries in games]]: carrying things and people, from Crazy Taxi's clock to the quiet mail round of Lake, and why escorts annoy players.
- [[Launching a character|Background/Launching a character]]: jump pads and cannons: the arc, the launch velocity as Quake III, Xonotic and Unreal find it, and steering in the air.
- [[Mini-games|Background/Mini-games]]: small games inside a larger one, from WarioWare and Gwent to fishing, how hard the first try should be, and whether players may skip them.
- [[Repair as play|Background/Repair as play]]: surgery with a stylus, sewing dresses, a car that needs care, washing dirt away, and the value people give to their own work.
- [[Opening minutes of a game|Background/Opening minutes of a game]]: why new players stop or stay, tutorials tested with 45,000 players, and tips from Plants vs. Zombies.
- [[Dreamlike game worlds|Background/Dreamlike game worlds]]: how strange real dreams are, and how LSD: Dream Emulator, Yume Nikki and Paper Beast build a world that feels like one.
- [[Small characters in large worlds|Background/Small characters in large worlds]]: how people judge size by body, eye height and blur, how Pikmin 4, Grounded and Smalland make players feel tiny, and how falls and water differ for a small animal.
- [[Color palettes for game worlds|Background/Color palettes for game worlds]]: what makes a palette rate well, palettes made by rules, blends that turn purple or dull, color scripts, and contrast with the hero.
- [[Visual styles for small teams|Background/Visual styles for small teams]]: flat color and haze, large pixels, two colors and yarn, with what each look leaves out and has to put back.
- [[Health and injury in games|Background/Health and injury in games]]: hit points, recharging shields, injuries that change movement, the hero of NeverDead who loses his limbs, and harm without death.
- [[Diegetic interfaces|Background/Diegetic interfaces]]: information shown in the game world and in a character's body and breath, and tests of when it beats a HUD and when it does not.
- [[User-generated content platforms|Background/User-generated content platforms]]: Garry's Mod, LittleBigPlanet, Dreams and Super Mario Maker, uploading and deleting courses, and how Roblox and the Minecraft Marketplace pay creators.
- [[Fantasy consoles|Background/Fantasy consoles]]: PICO-8 and TIC-80, their deliberate limits such as the 8192-token cap, cartridges as pictures, and Celeste's start on PICO-8.
- [[Machinima|Background/Machinima]]: films made in game engines, from Quake movies and Red vs. Blue to Halo 3's saved films, replay systems and Source Filmmaker.
- [[Embedding a scripting language|Background/Embedding a scripting language]]: Lua and its C interface, Luau, Wren and WebAssembly as runtimes for player scripts, and how to get the same result on every machine.
- [[Sandboxing untrusted content|Background/Sandboxing untrusted content]]: the threats a script sandbox must stop, Luau's removed libraries, Wasmtime fuel and epochs, and memory limits.
- [[Recording gameplay to video|Background/Recording gameplay to video]]: canvas capture and MediaRecorder, WebCodecs, GIF against modern video, and video made later from deterministic replays.
- [[Save systems|Background/Save systems]]: what to save, JSON or binary, writing a file that survives a crash, changing the format safely, and cloud saves on Steam and Google Play.
- [[Time and offline progress|Background/Time and offline progress]]: wall-clock and monotonic clocks, Animal Crossing's time travel, and how an idle game works out what happened while it was closed.
- [[Gyms, sandboxes and debug tools|Background/Gyms, sandboxes and debug tools]]: metrics test maps and playgrounds, drawing collision shapes and rays, pausing, frame stepping, slow motion and tuning panels.
- [[Game file formats and share codes|Background/Game file formats and share codes]]: JSON, MessagePack and FlatBuffers, formats that change safely, base64 and base32 share codes, and QR codes.
- [[Compression for small games|Background/Compression for small games]]: LZ4, Zstandard and Brotli compared, dictionaries for small files, and updates that send only the difference.
- [[Netcode basics|Background/Netcode basics]]: lockstep, client-server prediction and lag compensation, and rollback.
- [[Browser networking|Background/Browser networking]]: WebSockets, WebRTC data channels, NAT traversal with STUN and TURN, and signaling.
- [[Asynchronous multiplayer|Background/Asynchronous multiplayer]]: ghosts in Trackmania and Mario Kart, messages in Dark Souls, and traces and likes in Death Stranding.
- [[Licenses for open-source games|Background/Licenses for open-source games]]: MIT, the GPL and Creative Commons, license compatibility, Godot's license, the App Store and F-Droid.

How it connects: the Broken Friends bear tumbles and loses limbs, and what it can still do follows from the body it has left ([[The bear|Broken Friends/The bear]]). These pages are about how such falls can feel fair, how abilities can come from a body, and how a game can show its rules without text. The pages on playtesting, difficulty, failure, climbing, health and diegetic interfaces are about judging and tuning play: Mikey plays a build and says what he feels, and a session changes the default values ([[How the game is built|Broken Friends/How the game is built]]). The next six pages are about what players make, share and record: building platforms, small consoles, films, scripts, sandboxes for those scripts, and video of play. The next two are about keeping a player's progress safe between sessions, and the last is about the test levels and debug tools that a team uses to tune a game. The file format and compression pages are about storing and sharing game data in few bytes. The two networking pages are about playing one game on several machines, and about how a browser game reaches a server or another player. Asynchronous multiplayer is about players who share a game without being online at the same time, and the license page is about what others may do with a game's code and art.

## Ballad Falls

[[Ballad Falls]] is a procedural loop machine that makes and plays relaxing loops on the device, in the browser and on Android. It was called Driftloom until 1.0. It stands on the real-time audio, synthesis and sound design, generative and adaptive music, listening and measurement, WebAssembly, low-level performance, Android changes, and randomness and determinism groups.

### The engine

- [[How it works|Ballad Falls/How it works]]: the path from a seed and a request to a plan, notes and samples.
- [[The core|Ballad Falls/The core]]: the Rust engine and its eleven promises.
- [[Speed on phones|Ballad Falls/Speed on phones]]: where the time goes on cheap phones, and when the app picks Lite.
- [[Measures and checks|Ballad Falls/Measures and checks]]: the numbers and the golden hashes that prove a change before Mikey hears it.
- [[Loudness and level|Ballad Falls/Loudness and level]]: every loop at one loudness since 1.1, the trim and the limiter, and the louder level of an export.
- [[In Broken Friends|Ballad Falls/In Broken Friends]]: how a game hosts the core and changes the music at a musical moment.

How it connects: these pages are where the real-time audio rules and determinism become code. In Broken Friends is the bridge to the other project.

### The music

- [[Long pieces|Ballad Falls/Long pieces]]: pieces from a minute to endless, with the arc and the wander.
  - [[How long pieces were built|Ballad Falls/Long pieces/How long pieces were built]]: how the design changed while it was built, and pieces to hear.
- [[Mood words and vibes|Ballad Falls/Mood words and vibes]]: Mikey's mood words and how a vibe steers a loop.
  - [[How the words were tested|Ballad Falls/Mood words and vibes/How the words were tested]]: how the words were sorted, ranked and turned into vibes.
  - [[How the vibes were tuned|Ballad Falls/Mood words and vibes/How the vibes were tuned]]: how the vibe recipes were drafted and measured.
  - [[The mood pilot, measured|Ballad Falls/Mood words and vibes/The mood pilot, measured]]: ten words measured, a mix of three, and the plan for the lab.
  - [[Happy|Ballad Falls/Mood words and vibes/Happy]]: good mood on a porch, in a toy box, from a radio.
  - [[Joyful|Ballad Falls/Mood words and vibes/Joyful]]: gladness that rises and spills over.
  - [[Merry|Ballad Falls/Mood words and vibes/Merry]]: a dance, bells in the snow, a music box, a tavern.
  - [[Glacial|Ballad Falls/Mood words and vibes/Glacial]]: cold, vast and slow, with or without a beat.
  - [[Bubbly|Ballad Falls/Mood words and vibes/Bubbly]]: small round sounds that pop.
  - [[Adventurous|Ballad Falls/Mood words and vibes/Adventurous]]: setting out, by road, by sea or into the unknown.
  - [[Moonlit|Ballad Falls/Mood words and vibes/Moonlit]]: a silvery night with somebody awake in it.
  - [[Peaceful|Ballad Falls/Mood words and vibes/Peaceful]]: content, and moving gently.
  - [[Heartwarming|Ballad Falls/Mood words and vibes/Heartwarming]]: closeness, felt in the chest.
  - [[Mysterious|Ballad Falls/Mood words and vibes/Mysterious]]: something hidden, on the gentle side of eerie.

How it connects: a long piece draws each section from random streams salted by its number, so it needs seeded randomness and costs the same memory at any length. The vibes lean the draw toward the arc or the wander.

### Listening and experiments

- [[What the ears found|Ballad Falls/What the ears found]]: 32 of Mikey's albums measured against the app, and the yardsticks.
  - [[Measuring a record|Ballad Falls/What the ears found/Measuring a record]]: how a session reads an album by numbers and drafts an album card.
  - [[Stereo, measured|Ballad Falls/What the ears found/Stereo, measured]]: the four rounds that found the app's stereo sound.
  - [[The sketch rounds|Ballad Falls/What the ears found/The sketch rounds]]: the offline tries at new sounds before 1.0.
  - [[The mix, reviewed|Ballad Falls/What the ears found/The mix, reviewed]]: why some loops sound muddy, and where the click comes from.
  - [[The third synthesis|Ballad Falls/What the ears found/The third synthesis]]: the ideas of the album cards made on moose, ranked by how many records share them, and the sketches for Mikey's ears.
- [[Experiments|Ballad Falls/Experiments]]: lab tests of one idea each, won or lost.
- [[New methods for the composer|Ballad Falls/New methods for the composer]]: ideas from new research on music and sound, tested on 3,000 loops, with a verdict for each.
- [[Patches for the music|Ballad Falls/Patches for the music]]: one ready patch for each change to tunes, chords and long pieces that waits for Mikey's yes, and the steps to take it.
  - [[A gentler FM attack|Ballad Falls/Experiments/A gentler FM attack]]: rounding the top of the FM voice's attack to remove a click.
  - [[Less work on phones, the same sound|Ballad Falls/Experiments/Less work on phones, the same sound]]: a cheaper saturator and cheaper envelopes, with the same samples. It lost.
  - [[Several ways for each word|Ballad Falls/Experiments/Several ways for each word]]: 42 ways for ten mood words, three mixes, and what a loop can carry.

How it connects: these pages measure the sound, and [[Measures and checks|Ballad Falls/Measures and checks]] turns their yardsticks into checks. The voice budget appears here too: a sketch must not make it refuse notes.

### The app and its look

- [[The Android app|Ballad Falls/The Android app]]: the website's page in a WebView, with the Rust core played natively, so the music goes on with the screen off.
- [[The look|Ballad Falls/The look]]: the design rules that every screen keeps: one screen, nine color themes, calm motion and controls for touch, keys and screen readers.

How it connects: the Android app plays [[The core|Ballad Falls/The core]] natively, and the [[Android changes for game developers|Background/Android changes for game developers]] article covers the platform rules behind it.

### History and decisions

- [[History|Ballad Falls/History]]: from a browser toy in September 2026 to the 1.0 release.
  - [[The design spec|Ballad Falls/History/The design spec]]: the HTML page that showed the app as one phone.
- [[Why it was decided|Ballad Falls/Why it was decided]]: the reasons for the engine, the codes, space, the games and 1.0.
  - [[The sound and the words|Ballad Falls/Why it was decided/The sound and the words]]: tone, long pieces, batch 6 and the vibes.
  - [[Codes, exports and screens|Ballad Falls/Why it was decided/Codes, exports and screens]]: the codes after the first design, exports and screen words.
  - [[Platforms and how the work ran|Ballad Falls/Why it was decided/Platforms and how the work ran]]: devices, Android, the new name and merging.

How it connects: the first speed baseline was part of the case for the Rust core ([[Speed on phones|Ballad Falls/Speed on phones]]). The decision that a code is a recipe is why the project needs seeded randomness and floating-point determinism.

## Broken Friends

[[Broken Friends]] is a 3D game for PC about a small teddy bear in a procedural, smoggy world. It must run at 60 frames per second on integrated graphics. It stands on the procedural generation, randomness and determinism, drawing on weak GPUs, physics, ragdolls, animation and game design groups.

- [[What to read for each job|Broken Friends/What to read for each job]]: the way in for a session that changes the game: the code files of each part, with the project pages and background pages that help there.

### The bear and the zone

- [[The bear|Broken Friends/The bear]]: the jointed teddy bear that the player is, built in code and moved by procedural animation.
- [[Coming apart|Broken Friends/Coming apart]]: fraying seams, dangling and lost limbs, and ragdoll tumbles in place of a health bar.
- [[Zone recipe|Broken Friends/Zone recipe]]: every value that a seed chooses for one zone, made first and read by each part of the world generator.
- [[Ground scatter|Broken Friends/Ground scatter]]: the seeded rocks, pebbles and dead shrubs on each zone's ground, made in code within a 4 ms budget.
- [[Obstacles|Broken Friends/Obstacles]]: seeded dangers and helps in each zone, from crumbling crust and gusts to traps that rip off limbs.

How it connects: the zone recipe is where seeded randomness enters the world, and the water and cave pages below build their parts from it. Coming apart changes how the bear moves, so it touches the bear's animation and climbing.

### How it is built and tested

- [[How the game is built|Broken Friends/How the game is built]]: the Godot 4 project for the screen and physics, and the Rust library for the world and nearly all the game logic.
- [[Findings for the game's sessions|Broken Friends/Findings for the game's sessions]]: faults, stale lines and dead ends in the game's repo that the wiki's sessions noticed, the most useful first.
- [[New methods for the generator|Broken Friends/New methods for the generator]]: ideas from new research for the ground, caves and props, each with a first test or a test to run.
- [[Approaches to movement|Broken Friends/Approaches to movement]]: four ways to build the bear's movement with lab tests, a pick, and how each takes a rope.
- [[New methods for movement|Broken Friends/New methods for movement]]: a change of limbs without a jump, weight before timing, and what the bear does not need.
- [[Patches for the worlds|Broken Friends/Patches for the worlds]]: nine ready changes to the ground, the caves and the look of the land, with their order, a check for each, and a test for the laptop.
- [[Patches for the bear|Broken Friends/Patches for the bear]]: two ready changes to the bear's movement, for a lost limb and for the crawl.
- [[Unverified lines of the plan|Broken Friends/Unverified lines of the plan]]: the lines marked unverified in the plans and the code, with an answer or with who can settle them.
- [[Open technical choices|Broken Friends/Open technical choices]]: the renderer, the terrain renderer and the pinned Godot and godot-rust versions that still wait on Mikey's decision.
- [[Playtest recorder and autoplay|Broken Friends/Playtest recorder and autoplay]]: the recorder that writes each play session to a zip file, the bot that plays the bear by itself, and the replay of a recorded run.
- [[Faults in the running game|Broken Friends/Faults in the running game]]: the faults that the engine, the physics and the build caused, with their causes and fixes.
- [[Cutout cutscenes|Broken Friends/Cutout cutscenes]]: the planned story scenes of paper cutouts, made later in Bent Fables from the same files.

How it connects: the Rust library is built as a GDExtension, as in [[Building a Rust GDExtension in CI|Background/Building a Rust GDExtension in CI]]. The cutscenes join Broken Friends to [[Bent Fables]].

### Demo 2: water and caves

- [[Water bodies|Broken Friends/Water bodies]]: lakes, ponds and rivers from the drainage of the heightmap.
- [[Water rendering|Broken Friends/Water rendering]]: cheap water in Godot's Mobile renderer, with the depth baked into the mesh, and what it cost on the Intel GPU.
- [[Waterfalls|Broken Friends/Waterfalls]]: the plan for tall and wide falls, with foam and mist.
- [[Swimming|Broken Friends/Swimming]]: floating, thick water, banks and wet fur.
- [[Caves|Broken Friends/Caves]]: the cave graph, the signed distance field and the surface nets meshes.
- [[Cave mouths|Broken Friends/Cave mouths]]: holes in Terrain3D, and the one curve that cuts both the ground and the cave mesh.
- [[Cave light|Broken Friends/Cave light]]: darkness with depth, light stored in the mesh, and the switch that saves 5 ms deep underground.
- [[How a zone is made|Broken Friends/How a zone is made]]: the order of the generator's steps, what a change moves, and how the caves were kept steady.
- [[Rivers and falls as one shape|Broken Friends/Rivers and falls as one shape]]: one smooth curve for the ground, the water and the mesh of each river and fall.
- [[Cave shapes in code|Broken Friends/Cave shapes in code]]: how the cave field is joined and meshed, and where the field and the mesh can differ.
- [[Rock forms|Broken Friends/Rock forms]]: arches, hoodoos, basalt columns and stranger shapes from distance fields.
- [[Mineral worlds|Broken Friends/Mineral worlds]]: the worlds of copper, salt, sulfur, carbon and other chemistry, held against sources.
- [[Faults in generated zones|Broken Friends/Faults in generated zones]]: the fault families of the generator, with cause, cure and audit rule.
- [[World simulations|Broken Friends/World simulations]]: the planned layer of sand, rock, water, lava and weather that change while the game runs, not built as of December 2026.

How it connects: the water pages stand on depression filling and flow accumulation, and the cave pages on surface nets. The real places behind them are in [[River channel patterns|Background/River channel patterns]], [[Waterfalls in nature|Background/Waterfalls in nature]] and [[Caves in nature|Background/Caves in nature]]. All of them use the zone's seed. The bear climbs and swims through these places, so they link to the demo 1 pages below.

### Demo 1: the bear and the frame

- [[Climbing|Broken Friends/Climbing]]: the wall-climbing state of the Rust character controller.
- [[Smog and the smoke edge|Broken Friends/Smog and the smoke edge]]: the brown haze, the moving smoke wall and the detail budget.
- [[Integrated GPU speed|Broken Friends/Integrated GPU speed]]: how the GPU time fell from about 80 ms to 12 ms on an Intel GPU.
- [[Desktop freezes|Broken Friends/Desktop freezes]]: long stops that came from the desktop compositor, not the game.

How it connects: Integrated GPU speed sets the budget that the water, the waterfalls and the cave light must fit. The smog hides small far ponds and colors the mist of the falls.

## Bent Fables

[[Bent Fables]] is a desktop app that cuts paper puppets from photos and animates them into short black and white cutout videos. It stands on the animation and pictures group.

- [[How it works|Bent Fables/How it works]]: from a photo to a puppet, a rig, a scene and a rendered video, part by part.
- [[New methods for motion|Bent Fables/New methods for motion]]: leaves that flutter, the beat at the end of a movement, and other ideas from research, with a verdict for each.
- [[Georgia fall woods|Bent Fables/Georgia fall woods]]: the place of the first video, a skunk in fallen leaves in the north Georgia mountains.

How it connects: How it works links each step to its background article. The Georgia fall woods are the reference for the first video's background.

## Lab

- [[Lab]]: experiments on the math of generated worlds and sounds, with the question, the answer and the code of each.
  - [[Cave walls in a band|Lab/Cave walls in a band]]: caves with noise only where a wall is, 2.5 to 6.5 times as fast.
  - [[One seed on two systems|Lab/One seed on two systems]]: the same worlds with two math libraries, and a cure.
  - [[Rooms that no one can reach|Lab/Rooms that no one can reach]]: a flood from the cave mouths, the sealed halls that it found, and four cures.
  - [[Sponge rooms that join themselves|Lab/Sponge rooms that join themselves]]: the known ways of a gyroid in real rooms, sponges from noise, and rooms with twice the rock.
  - [[Dunes made by the wind|Lab/Dunes made by the wind]]: why the formula stays, and a cure for dunes that end in blocks.
  - [[The camera in tight caves|Lab/The camera in tight caves]]: the game's camera rules tried at 63,000 places in tunnels, and an alarm that is wrong.
  - [[Echo filters for the reverb|Lab/Echo filters for the reverb]]: dense echoes in Ballad Falls for 2% more work, and a table that failed.
  - [[Tunes that end at home|Lab/Tunes that end at home]]: one moved note, and why a fifth of the tunes still float.
  - [[Endings that are heard|Lab/Endings that are heard]]: the last note that sounds goes home, a simpler rule than the first.
  - [[A tune that grows|Lab/A tune that grows]]: a ladder of small edits over a long piece, and back.
  - [[An exam from Mikey's ears|Lab/An exam from Mikey's ears]]: his old answers as notes, and two measures that agree with them.
  - [[Chords that stay near|Lab/Chords that stay near]]: the nearest inversion, a smaller gain than thought.
  - [[Tunes that fit their chords|Lab/Tunes that fit their chords]]: an exact method that loses the repeats, and bars that move whole and keep them.
  - [[A second voice under the tune|Lab/A second voice under the tune]]: a harmony planned for the whole tune at once.
  - [[All the winners at once|Lab/All the winners at once]]: a last chord that lets the tune come home, and five changes to the music turned on together.
  - [[Cameras that glide|Lab/Cameras that glide]]: an idea for Bent Fables that its scenes do not need.
  - [[Leaves that flutter|Lab/Leaves that flutter]]: leaves with the physics of a falling strip, and what they cost in keys.
  - [[Landings on the beat|Lab/Landings on the beat]]: a rule from a listening study that gains nothing.
  - [[Losing a limb without a jump|Lab/Losing a limb without a jump]]: where the bear's arm jumps from, and three small cures.
  - [[Steps on six grounds|Lab/Steps on six grounds]]: the sound of a felt paw on sand, snow, water and more, made by code.
  - [[One walk for many bodies|Lab/One walk for many bodies]]: today's walk on friends with other legs, arms and feet.
  - [[A paw that stays on the ground|Lab/A paw that stays on the ground]]: why the crawling bear's paw sinks, the one number that cures it on a floor, and a body that lies along a slope.
  - [[Hills that matter to the walk|Lab/Hills that matter to the walk]]: five rules of movement on the game's own land, and a slide over steep edges.
  - [[Stiff legs on real ground|Lab/Stiff legs on real ground]]: why knees would not help the bear, and what makes it float on a slope.
  - [[A bear moved by physics|Lab/A bear moved by physics]]: a body that physics moves all the time, and a way out of a tumble.
  - [[A rope with a spike|Lab/A rope with a spike]]: what a spike can hook, how to simulate the rope, and what the air does to a swing.
  - [[Gullies sixteen at a time|Lab/Gullies sixteen at a time]]: a plain zone in about half the time with the same bits.
  - [[Water that finds its way faster|Lab/Water that finds its way faster]]: hollows, lakes and rivers in half the time with the same bits.
  - [[Rivers that made the mountains|Lab/Rivers that made the mountains]]: a range that rivers wore down in 0.3 s, and what still breaks.
  - [[A way back from each place|Lab/A way back from each place]]: caves that the bear can enter and not leave, in 99 of 100 worlds, and a cure.
  - [[Rock that fell from the walls|Lab/Rock that fell from the walls]]: broken stones at the foot of each wall of a real world.
  - [[Ways over the land|Lab/Ways over the land]]: the easiest ways between the places of a world, and a start that is no trap.
  - [[Plants in rings and bands|Lab/Plants in rings and bands]]: the patterns of dry ground, as the game's plan asks for them.
  - [[Dripstone along the cracks|Lab/Dripstone along the cracks]]: stalactites and stalagmites by two laws of physics, where water would drip.
  - [[Counting landforms|Lab/Counting landforms]]: ten numbers that miss most faults, direct tests that see some, and a search of 220 worlds for stairs in the ground.
  - [[A shelf of the best seeds|Lab/A shelf of the best seeds]]: a score of variety, tested against a blind look before it picks.
  - [[Stones that lie evenly|Lab/Stones that lie evenly]]: rocks and plants with no clumps by chance, from a small table.
  - [[Tiles that never line up|Lab/Tiles that never line up]]: salt, sand and lava with no visible squares, and why sixteen clever tiles lost.

## The workflow and the wiki

- [[Home]]: the front page of the wiki.
- [[How Mikey works with the projects]]: the shared workflow with Claude Code, its sessions and where things are.
- [[Hub]]: the repo that holds this wiki, the website tools and the shared skills, standards and tools of the four repos.
  - [[Shared standards and drift|Hub/Shared standards and drift]]: the standard copy of each shared piece, and the tool that finds where a repo drifted from it.
  - [[Workflow sessions|Hub/Workflow sessions]]: the `/workflow` session that looks after how the four repos work together.
  - [[Expert guide to procedural generation|Hub/Expert guide to procedural generation]]: which questions to ask, how to pick a method, the faults that come back, how to judge the results, and what to try next in each program.
- [[Background]]: what background articles are, and the list of them.
  - [[Wanted articles|Background/Wanted articles]]: the background articles still to write, by subject.
- [[Wiki]]: pages about the wiki itself.
  - [[How this wiki works|Wiki/How this wiki works]]: reading, listening, exporting to Discord and editing.
  - [[Otterwiki editor|Wiki/Otterwiki editor]]: the setup steps for an optional editor, which Mikey does not use.
  - [[Writing guide|Wiki/Writing guide]]: the rules every page follows.
  - [[DeepSeek article guide|Wiki/DeepSeek article guide]]: the five-step method DeepSeek uses to write background articles.

How it connects: the research sessions of the projects write the background articles and the project pages, and the Wanted articles list says which subjects come next. The hub holds this wiki and the shared setup that every project's sessions follow.
