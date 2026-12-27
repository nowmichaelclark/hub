# Wanted articles

Background articles still to write, sorted by subject. A ticked line has an article; the others have a Write it link on the website, which opens the DeepSeek helper with that topic filled in. Each line is also ready to paste into the helper's topic box by hand.

The letter in each number shows which list the topic came from. Claude drew up the D list after reading the Driftloom repo, the B list after reading the Broken Friends repo, and the G list for low-level game work in general, aimed at what Claude is least likely to know or apply unprompted. The B list is written for the 3D PC game of Broken Friends and was last sorted in November 2026. A few D and B topics overlap; the B versions go deeper.

**Subjects**

- [Changes since Claude's training](#changes-since-claudes-training)
- [Cheap hardware](#cheap-hardware)
- [Low-level performance](#low-level-performance)
- [Randomness, hashing and determinism](#randomness-hashing-and-determinism)
- [Godot](#godot)
- [Rust and WebAssembly](#rust-and-webassembly)
- [Engine architecture and tools](#engine-architecture-and-tools)
- [Drawing on weak GPUs](#drawing-on-weak-gpus)
- [Real-time audio engines](#real-time-audio-engines)
- [Synthesis and sound design](#synthesis-and-sound-design)
- [Music theory](#music-theory)
- [Generative and adaptive music](#generative-and-adaptive-music)
- [Listening and measurement](#listening-and-measurement)
- [Physics](#physics)
- [Ragdolls, soft bodies and cloth](#ragdolls-soft-bodies-and-cloth)
- [Animation, movement and AI](#animation-movement-and-ai)
- [Procedural generation](#procedural-generation)
- [Views and cameras](#views-and-cameras)
- [Game feel, controls and design](#game-feel-controls-and-design)
- [Player-made games and video](#player-made-games-and-video)
- [Multiplayer](#multiplayer)
- [Saving, sharing and licensing](#saving-sharing-and-licensing)
- [History and inspiration](#history-and-inspiration)

## Changes since Claude's training

Claude's knowledge stops at a fixed date, and these subjects keep moving. Without these articles, Claude can write code for an older version and not notice.

- [x] **G1. Godot 4 release history:** What changed in each Godot 4 release from 4.0 to the latest, focusing on 2D, the Compatibility renderer, Android and web exports, GDScript, physics and audio, including removed or renamed APIs. See [[Background/Godot 4 release history]].
- [x] **G2. Android changes for game developers:** Android and Google Play changes since 2023 that affect small games: target API requirements, the 16 KB page size rule, edge-to-edge display, predictive back, new permission rules, and what each one requires. See [[Background/Android changes for game developers]].
- [x] **G3. Rust changes for games and WebAssembly:** Changes to Rust since 2024 that matter for games and WebAssembly: the Rust 2024 edition, renamed WebAssembly targets, changes to wasm-bindgen and wasm-pack, newly stable features, and common older code that no longer compiles. See [[Background/Rust changes for games and WebAssembly]].
- [x] **G4. New browser features for games:** Support for WebGPU, WebCodecs, WebAssembly GC, JSPI (JavaScript Promise Integration), memory64 and the Compression Streams API in Android browsers, and which of them work on old phones. See [[Background/New browser features for games]].
- [x] **G5. Budget phones in use today:** Which chips, GPUs, amounts of RAM and Android versions are common on cheap phones in Southeast Asia, India, Africa and Latin America, and where device share statistics come from. See [[Background/Budget phones in use today]].

## Cheap hardware

- [x] **D9. Low-end Android as a target:** What "low-end Android phone" means in practice: Android Go, budget ARM chips with big.LITTLE cores, limited RAM, thermal throttling and battery drain, and how developers profile and test games and audio apps on budget devices. See [[Background/Low-end Android as a target]].
- [x] **B2. Integrated laptop GPUs:** How integrated GPUs such as Intel UHD and Iris Xe and AMD's Radeon APUs differ from discrete GPUs: shared system memory and bandwidth, fill rate and overdraw at 1080p, why transparent layers (water, mist, smoke) and full-screen effects cost the most, and how drivers and power settings change speed. See [[Background/Integrated laptop GPUs]].
- [x] **B4. Frame pacing and hitches on PC:** Smooth frames on PC: frame pacing and why a steady 60 fps feels better than an average of 60 with spikes, V-Sync and variable refresh rate, measuring hitches (1% lows, frame-time graphs), stutter from loading or generating on the main thread, and thermal and battery throttling on laptops. See [[Background/Frame pacing and hitches on PC]].
- [x] **B3. Profiling Godot on a laptop GPU:** Finding where frame time goes in a Godot 4 3D game: the built-in profiler and monitors, the --gpu-profile command-line option, RenderDoc, Intel Graphics Performance Analyzers and Vulkan timestamp queries, choosing the GPU on a laptop that has two, and how to tell whether a frame is CPU-bound or GPU-bound. See [[Background/Profiling Godot on a laptop GPU]].
- [x] **D8. Android audio:** Audio on Android: output latency, the AAudio API and Google's Oboe library, low-latency versus power-saving modes, audio in Chrome on Android compared to native apps, playing audio with the screen off, and differences between budget and flagship phones. See [[Background/Android audio]].

## Low-level performance

- [x] **G6. Data-oriented design:** Data-oriented design: arrays of structs compared to structs of arrays, cache lines, splitting hot and cold data, Mike Acton's CppCon 2014 talk, and why it matters most on cheap ARM cores. See [[Background/Data-oriented design]].
- [x] **G7. Caches on budget ARM chips:** CPU caches and memory bandwidth on in-order ARM cores such as the Cortex-A53 and A55: cache sizes, cache misses, prefetching, and why linked lists and pointer-heavy code run slowly there. See [[Background/Caches on budget ARM chips]].
- [x] **G8. Memory allocation for games:** Memory allocation strategies in games: arenas, pools, per-frame allocators, free lists, fragmentation, and avoiding garbage collector pauses. See [[Background/Memory allocation for games]].
- [x] **G9. SIMD on ARM and WebAssembly:** NEON and WebAssembly SIMD: what automatic vectorization does and misses, writing SIMD in Rust, and when hand-written SIMD is worth the effort. See [[Background/SIMD on ARM and WebAssembly]].
- [x] **G11. Threads on phones:** Multithreading on mobile: job systems, work stealing, how big.LITTLE cores are scheduled, false sharing, and why more threads can make a phone game slower or hotter. See [[Background/Threads on phones]].
- [x] **G13. Spatial partitioning in 2D:** Uniform grids, spatial hashing, quadtrees, sweep and prune and bounding volume hierarchies, and how to choose between them by object count and size. See [[Background/Spatial partitioning]].
- [x] **G10. Fixed-point arithmetic:** Fixed-point numbers: Q formats, overflow, multiplication and division, their use in Doom, the PlayStation and the Game Boy Advance, and as a way to get identical results on every platform. See [[Background/Fixed-point arithmetic]].
- [x] **B114. Measuring small speed changes:** Sources of noise, order of the runs, the minimum and the spread, clocks of graphics processors, and tests in the cloud. See [[Background/Measuring small speed changes]].

## Randomness, hashing and determinism

- [x] **D6. Seeded randomness:** Pseudorandom number generators used in procedural generation (Mulberry32, xorshift, PCG, SplitMix), seeding, why adding one random call shifts every later result, techniques like separate random streams per subsystem or hash-based randomness that prevent this, and how games like Minecraft dealt with seeds producing different worlds after updates. See [[Background/Seeded randomness]].
- [x] **D7. Floating-point determinism:** Floating-point determinism across platforms: why the same math can give slightly different results in JavaScript, Rust, WebAssembly and native ARM code, which operations are safe, and how games with replays or lockstep networking keep results identical. See [[Background/Floating-point determinism]].
- [x] **G14. Non-cryptographic hashing:** Hash functions used in games (FNV, xxHash, wyhash, Murmur), avalanche and hash quality, stable IDs, and hashing in place of random number streams. See [[Background/Non-cryptographic hashing]].
- [x] **B40. Deterministic replays:** Physics determinism for replays and testing in a 3D game: what Godot's Jolt physics does and doesn't guarantee across runs and computers, recording inputs compared to recording states, ghost replays, and reproducing a playtest bug from a seed and an input log. See [[Background/Deterministic replays]].

## Godot

- [x] **B1. Godot's Mobile renderer and draw calls:** How Godot 4's Mobile renderer draws a 3D scene: which passes it has and which it leaves out compared to Forward+, its light limits per mesh, draw calls and what multiplies them (materials, shadow cascades, transparent objects), MultiMesh, visibility ranges, and how to measure and lower the draw call count. See [[Background/Godot's Mobile renderer and draw calls]].
- [x] **B6. Godot's servers from Rust:** Using Godot's low-level servers (RenderingServer, PhysicsServer3D) directly from Rust through godot-rust, instead of nodes, to draw and simulate thousands of props cheaply; what MultiMesh already gives; and when the extra complexity pays off. See [[Background/Godot's servers from Rust]].
- [x] **B67. Procedural meshes in Godot:** ArrayMesh, SurfaceTool and the server, vertex formats, winding, normals and tangents, seams, bounding boxes, levels of detail, and upload. See [[Background/Procedural meshes in Godot]].
- [x] **D10. Godot audio:** The Godot 4 audio system: AudioServer, buses and effects, AudioStreamPlayer, AudioStreamGenerator for procedurally generated sound, mix rate and buffer settings, and audio issues when exporting to Android and the web. See [[Background/Godot audio]].

## Rust and WebAssembly

- [x] **D3. Rust and WebAssembly for audio:** Using Rust compiled to WebAssembly for real-time audio in the browser, including passing buffers between JavaScript and WebAssembly, performance compared to JavaScript, WebAssembly SIMD, and keeping the .wasm file small. See [[Background/WebAssembly]].
- [x] **D11. Rust inside Godot:** GDExtension and the godot-rust (gdext) project: how a Rust library plugs into Godot 4, threading and audio, building for Android and the web, and the pitfalls people commonly hit. See [[Background/Rust inside Godot]].
- [x] **B10. godot-rust in depth:** The godot-rust (gdext) library for Godot 4: defining classes in Rust, exported properties, the Gd<T> smart pointer and who owns what across the boundary, the cost of each call into the engine and how to batch calls, worker threads that hand finished data to the main thread, what happens when Rust panics, and hot reloading. See [[Background/godot-rust in depth]].
- [x] **B11. Building a Rust GDExtension in CI:** Building one Rust GDExtension for Linux and Windows in GitHub Actions and exporting the Godot game in the same workflow: toolchains and targets, pinning the Rust and Godot versions, release profiles and panic settings, caching cargo builds, and what Android or web builds would add later. See [[Background/Building a Rust GDExtension in CI]].
- [x] **B73. Rust compile times:** Cargo profiles, incremental compilation, linkers, crate structure, unneeded rebuilds, caches in continuous integration, and measuring a build. See [[Background/Rust compile times]].
- [x] **B115. Fast processor code in Rust:** Sampling profilers, doing less work, automatic vectorization and what prevents it, batches, equal bits, and build settings. See [[Background/Fast processor code in Rust]].
- [x] **B116. Unloading native libraries:** Reference counts, threads that outlive a library, Rayon's global pool, thread-local values, pinning a library, and Godot extensions. See [[Background/Unloading native libraries]].

## Engine architecture and tools

- [x] **D12. Engines, frameworks and libraries:** The difference between a game engine, a framework and a library, why developers choose one over another, when building your own engine makes sense, and how a reusable subsystem like an audio engine is designed to be shared between multiple games. See [[Background/Engines, frameworks and libraries]].
- [x] **G12. Entity component systems:** Entity component system architecture: archetypes compared to sparse sets, EnTT, Flecs and Bevy, and when an ECS helps a small 2D game and when plain arrays are better. See [[Background/Entity component systems]].
- [x] **B39. Gyms, sandboxes and debug tools:** Test levels and debug tools in 3D game development: level designers' "metrics gyms" (step heights, gaps, climbable slopes), physics sandboxes for designing new mechanics, dev menus that work on a gamepad, live tuning panels, debug drawing of shapes, contacts and rays, slow motion and frame stepping. See [[Background/Gyms, sandboxes and debug tools]].
- [x] **B41. Automated testing of 3D games:** Testing a physics-heavy, procedurally generated 3D game automatically: headless runs, bots that play the game, invariant checks over many seeds (nothing falls through the ground, ragdolls stay in one piece), golden screenshots and image comparison, and catching speed regressions in CI. See [[Background/Automated testing of 3D games]].
- [x] **B70. Software Vulkan drivers:** Lavapipe and SwiftShader, choosing a driver, running without a screen, validation layers, speed, and differences from a real card. See [[Background/Software Vulkan drivers]].
- [x] **B71. Comparing rendered images:** Exact and fuzzy comparison, RMSE, SSIM and FLIP, limits and regions, reference pictures, and checks without a reference. See [[Background/Comparing rendered images]].
- [x] **B72. Property-based testing:** Properties, generators, shrinking, saved failures, the number of cases, metamorphic and model tests, proptest, and use on generated worlds. See [[Background/Property-based testing]].
- [x] **B74. Loading worlds in the background:** Background threads and the last step on the main thread, time limits for each frame, steps that cannot be split, thread pools, and hiding a load. See [[Background/Loading worlds in the background]].
- [x] **B117. Native crashes:** Exit codes, core dumps on Linux and Windows, names in a call stack, Godot's crash handler, rare crashes, and sanitizers. See [[Background/Native crashes]].
- [x] **B118. Parallel work in Git:** Working folders, semantic conflicts, trial merges, ignore rules that hide files, stored test results, and checks on GitHub. See [[Background/Parallel work in Git]].

## Drawing on weak GPUs

- [x] **G15. A 2D renderer from scratch:** Writing a minimal 2D sprite renderer on OpenGL ES or WebGL: vertex buffers, batching into one draw call, instancing, texture atlases and streaming buffer updates. See [[Background/A 2D renderer from scratch]].
- [x] **G16. GPU driver quirks on Android:** Known OpenGL ES and WebGL driver bugs on Mali, Adreno and PowerVR GPUs, shader precision surprises, missing extensions, and how engines work around them. See [[Background/GPU driver quirks on Android]].
- [x] **G17. Shader compilation stutter:** Why effects hitch the first time they appear: shader compilation, pipeline caches, warming shaders at load time, and Godot's work on ubershaders and shader baking. See [[Background/Shader compilation stutter]].
- [x] **B55. Depth testing and overdraw:** The depth buffer and early depth tests, the depth prepass, draw order, blended, cutout, dithered and alpha-to-coverage transparency, tile-based GPUs and reverse-Z. See [[Background/Depth testing and overdraw]].
- [x] **B56. Real-time water rendering:** Fresnel reflection, absorption with depth, Gerstner and FFT waves, flow maps, depth-based shore color and foam, reflections, and cheap water on weak GPUs. See [[Background/Real-time water rendering]].
- [x] **B57. Fog and aerial perspective:** Rayleigh and Mie scattering, fog, mist, haze and smog, linear, exponential and height fog, Godot's fog settings, volumetric fog, sky and atmosphere models, and their cost. See [[Background/Fog and aerial perspective]].
- [x] **B58. Light shafts and volumetric light:** Crepuscular rays and the Tyndall effect, beam meshes, screen-space light scattering, ray marching, froxel volumetric fog and Godot's FogVolume, and their cost on weak GPUs. See [[Background/Light shafts and volumetric light]].
- [x] **G18. Vector graphics on the GPU:** Drawing shapes and strokes on the GPU: triangulation, antialiasing methods (MSAA, analytic coverage, signed distance fields), and libraries such as Skia, NanoVG and Vello, with their costs on phones. See [[Background/Vector graphics on the GPU]].
- [x] **G19. Screens, scaling and notches:** Integer and fractional scaling, stretch modes, pixel density, aspect ratios, safe areas and notches, and keeping a 2D game sharp on every phone. See [[Background/Screens, scaling and notches]].
- [x] **G20. Color and transparency:** sRGB and linear color, gamma, premultiplied alpha, and why semi-transparent edges get dark fringes or halos. See [[Background/Color and transparency]].
- [x] **G21. Cheap 2D lighting:** Normal-mapped sprites, visibility polygons for 2D shadows, baked light and fake ambient occlusion, with their costs on weak GPUs. See [[Background/Cheap 2D lighting]].
- [x] **G22. Particles on a budget:** CPU and GPU particles, overdraw, pooling, particle budgets, and effects that look rich with few particles. See [[Background/Particles on a budget]].
- [x] **G23. Text and fonts in games:** Glyph atlases, signed distance field and MSDF fonts, text shaping with HarfBuzz, and scripts such as Thai that need complex shaping and line breaking without spaces. See [[Background/Text and fonts in games]].
- [x] **G24. Drawing only what changed:** Dirty rectangles, on-demand rendering, frame rate caps and idling when nothing moves, and their effect on battery life and heat. See [[Background/Drawing only what changed]].
- [x] **G25. Tilemaps and autotiling:** Tile engines, Wang tiles, the 47-tile blob set, autotiling rules, splitting large maps into chunks, and Godot's TileMapLayer. See [[Background/Tilemaps and autotiling]].
- [x] **B48. Art without imported files in 3D:** Making all of a 3D game's art in code: meshes from signed distance functions and surface nets, procedural textures and noise in shaders, vertex colors and low-poly shapes, and the trade-offs in look, memory and GPU cost on integrated graphics. See [[Background/Art without imported files in 3D]].
- [x] **B49. Wet fur, dirt and tears:** Showing changing wetness, dirt and damage on a 3D character: per-part values in vertex colors or mask textures, decals in Godot's Mobile renderer, shader tricks for wet cloth and fur (darker, glossier, matted), and the cost for each character. See [[Background/Wet fur, dirt and tears]].
- [x] **B61. Terrain texturing by slope and height:** Splat maps, rules from height, slope and curvature, height-based blending, triplanar mapping, tiling repetition, vertex colors, and cost on weak GPUs. See [[Background/Terrain texturing by slope and height]].
- [x] **B68. Geometry clipmaps:** Nested grids around the viewer, blending between levels, height data on the graphics card, reach and cost, and Terrain3D. See [[Background/Geometry clipmaps]].
- [x] **B69. Shadow maps:** The two passes, saw-toothed edges, acne, detached and crawling shadows, cascades, soft edges, cost, Godot settings, and shadows of distant terrain. See [[Background/Shadow maps]].
- [x] **B95. Marching squares and marching cubes:** Contours from grids, the case tables, ambiguous cells, tetrahedra, and moving vertices onto the surface. See [[Background/Marching squares and marching cubes]].
- [x] **B96. Cracks and seams in generated meshes:** T-junctions, stitching, transition cells, skirts, non-manifold edges, normals, and holes in terrain. See [[Background/Cracks and seams in generated meshes]].
- [x] **B97. Smooth blending of distance fields:** Smooth unions, the BlobTree, side effects of blending, distance bounds, and gradient-based blends. See [[Background/Smooth blending of distance fields]].
- [x] **B98. Horizon maps and sky visibility:** Precomputed horizons of a terrain, ambient occlusion, bent normals, and their limits. See [[Background/Horizon maps and sky visibility]].
- [x] **B119. Mipmaps and texture seams:** How a level is chosen, seams where a position jumps, reads inside a condition, atlases, filters in Godot, and textures that hold data. See [[Background/Mipmaps and texture seams]].

## Real-time audio engines

- [x] **D1. Real-time audio programming:** Real-time audio programming rules: why the audio thread must never allocate memory, take locks, do file or network I/O, or wait on anything; what happens when it misses its deadline (underruns, clicks, dropouts); denormal numbers; and how audio developers avoid these problems. See [[Background/Real-time audio programming]].
- [x] **D2. Web Audio and AudioWorklet:** The Web Audio API and AudioWorklet: the 128-frame render quantum, how the main thread and the audio thread talk to each other, running WebAssembly inside a worklet, browser autoplay rules, and known quirks of Chrome on Android. See [[Background/Web Audio API]].
- [x] **D4. Scheduling notes in time:** How music software schedules notes with sample accuracy, including the lookahead scheduler pattern from Chris Wilson's "A Tale of Two Clocks," the audio clock compared to JavaScript timers, and why timing jitters when the main thread is busy. See [[Background/Sample-accurate scheduling]].
- [x] **D5. Voice budgets:** Voice allocation and polyphony limits in synthesizers and game audio engines: voice-stealing strategies (oldest, quietest, lowest priority), per-voice CPU budgets, and how game studios and middleware like Wwise and FMOD keep voice counts under control. See [[Background/Voice budget]].
- [x] **D36. Audio middleware concepts:** Core concepts of game audio middleware like Wwise and FMOD: events, parameters (RTPCs), states and switches, buses, containers and property inheritance, explained for someone who has never used either. See [[Background/Audio middleware concepts]].
- [x] **D37. Data-driven game audio:** Data-driven and node-based game audio design: Valve's Source 2 sound system (sound events, soundstacks, operators and mix graphs) as described in Valve's talk on its audio engine, plus Max/MSP and Pure Data, and the split between control-rate and audio-rate processing. See [[Background/Data-driven game audio]].
- [x] **D42. Phone speakers:** Mixing for phone speakers: the limited frequency range of small speakers, the missing fundamental (hearing bass notes that aren't really there), mono compatibility, and techniques developers use so audio sounds good on phones. See [[Background/Phone speakers]].

## Synthesis and sound design

- [x] **D13. Subtractive synthesis:** Subtractive synthesis basics: oscillator waveforms, filters (low-pass, high-pass, cutoff, resonance), ADSR envelopes and LFOs, and how classic synth pads, basses and leads are built. See [[Background/Subtractive synthesis]].
- [x] **D14. Aliasing:** Aliasing in digital synthesis: why naive sawtooth and square waves sound harsh, and band-limited techniques like PolyBLEP, wavetables and oversampling, with the CPU cost of each. See [[Background/Aliasing]].
- [x] **D15. FM synthesis:** FM synthesis: John Chowning's discovery, the Yamaha DX7, carrier and modulator ratios, and how FM makes bells, electric pianos, marimbas and other sounds cheaply. See [[Background/FM synthesis]].
- [x] **D16. Plucked strings:** Physical modeling of plucked strings: the Karplus-Strong algorithm and digital waveguides, and how harps, guitars, kalimbas and similar instruments are imitated with very little CPU. See [[Background/Plucked strings]].
- [x] **D17. Bells and struck metal:** Modal and additive synthesis of bells, singing bowls and struck metal: inharmonic partials, beating between close frequencies, decay times, and Jean-Claude Risset's synthesized bells. See [[Background/Bells and struck metal]].
- [x] **D18. Synthetic voices:** Formant synthesis and the source-filter model of the voice: vowel formant frequencies, synthesizing wordless humming and "ahh" and "ooh" choir sounds, and why intelligible speech synthesis is a different, harder problem. See [[Background/Synthetic voices]].
- [x] **D19. Reverb and delay:** Algorithmic reverb and delay: Schroeder and Freeverb designs, feedback delay networks, tape echo, dub-style delay with filtered feedback, and the CPU cost of each. See [[Background/Reverb and delay]].
- [x] **D20. Tape and vinyl character:** How lo-fi recordings get their sound: tape wow and flutter, tape saturation, hiss, vinyl crackle, bit crushing and sample-rate reduction, and how each is recreated digitally. See [[Background/Tape and vinyl character]].
- [x] **D21. Dynamics:** Dynamics processing in music: compressors, limiters, soft clipping and sidechain compression (the "pumping" or "breathing" against a kick drum), and how a master bus chain keeps a mix from clipping. See [[Background/Dynamics processing]].
- [x] **D22. Procedural sound effects:** Procedural audio for sound effects: synthesizing footsteps, water, wind, fabric tearing and squishy objects from code instead of recordings, including Andy Farnell's book "Designing Sound," random pitch and volume variation to avoid repetition, and games that used procedural effects. See [[Background/Procedural sound effects]].
- [x] **B17. Sounds from physics:** Contact sounds driven by a 3D physics engine such as Jolt: mapping impact strength to volume, pitch and sound choice, material pairs (plush on rock, wet fur on mud), rolling and sliding loops, and throttling the flood of tiny contacts that ragdolls produce. See [[Background/Sounds from physics]].
- [x] **D40. Gibberish voices:** Gibberish character voices in games: Animal Crossing's Animalese, Banjo-Kazooie's mumbling, Simlish and Undertale's text blips, and how procedural babble gives characters personality without real words. See [[Background/Gibberish voices]].
- [x] **B207. Optimal transport between sounds:** Sliding one spectrum into another in one pass, whole partials and phase, and the same distance as a guide for tuning a synthesizer. See [[Background/Optimal transport between sounds]].
- [x] **B208. Fitting a synthesizer to a sound:** Loss functions, evolution search, differentiable synthesizers, why pitch is hard, and a working recipe. See [[Background/Fitting a synthesizer to a sound]].
- [x] **B209. Physical models with nonlinear parts:** Strings that glide, gongs and collisions, solved in one step per sample with the scalar auxiliary variable. See [[Background/Physical models with nonlinear parts]].
- [x] **B210. Neural audio models:** Networks that make sound on phones, laptops and microcontrollers, their size, delay and speed, and whether they repeat exactly. See [[Background/Neural audio models]].
- [x] **B218. Feedback delay networks:** Reverb from delay lines that feed each other, equal decay, echo density and color, searched and exactly flat networks, and their cost. See [[Background/Feedback delay networks]].

## Music theory

- [x] **D23. Modes:** The musical modes (Ionian, Dorian, Phrygian, Lydian, Mixolydian, Aeolian, Locrian): their characteristic notes, the moods associated with them, modal progressions like bVII to I, and their use in folk, film and video game music. See [[Background/Modes]].
- [x] **D24. Lo-fi and jazz harmony:** Extended chords and voice leading in jazz and lo-fi hip hop: seventh, ninth and eleventh chords, progressions like ii-V-I, inversions, and how smooth voice leading makes progressions feel relaxed. See [[Background/Lo-fi and jazz harmony]].
- [x] **D25. Progressions by style:** Characteristic harmony of different traditions: the Andalusian cadence in flamenco, modal progressions in Celtic and folk music, quartal harmony, and drones, and what makes each sound the way it does. See [[Background/Progressions by style]].
- [x] **D26. Meter, swing and groove:** Meter and feel: simple and compound meter, the waltz in 3/4 and the jig in 6/8, swing and shuffle, microtiming and humanized timing, including J Dilla's influence on lo-fi hip hop. See [[Background/Meter, swing and groove]].
- [x] **D27. Polyrhythm and phase music:** Polyrhythm, polymeter and phase music: Steve Reich's phasing pieces, Brian Eno's tape loops of different lengths in "Music for Airports," William Basinski's "Disintegration Loops," and how cycles of coprime lengths create patterns that rarely repeat. See [[Background/Polyrhythm and phase music]].
- [x] **D28. Melody:** How melodies are built: contour, steps and leaps, motifs and how they're developed (repetition, sequence, inversion), phrase structure, call and response, and what makes a melody feel intentional rather than random. See [[Background/Melody]].
- [x] **D29. Tuning and detuning:** Tuning systems and detuning: equal temperament, just intonation, cents, beating, chorus and detuned pads, deliberately out-of-tune pianos, and non-Western tunings like Thai classical music's roughly equal seven-tone scale and Javanese gamelan. See [[Background/Tuning and detuning]].
- [x] **D47. MIDI:** The MIDI standard and Standard MIDI Files: messages, channels, General MIDI instruments and channel 10 drums, file types 0 and 1, ticks per quarter note, tempo events, and how MIDI moves between programs. See [[Background/MIDI]].
- [x] **B200. Geometry of chords:** Chords as points, the smallest voice leading in code, the best voicing of a progression, and chords through the Fourier transform. See [[Background/Geometry of chords]].
- [x] **B204. Balance and evenness in rhythm:** Balance, evenness, entropy of gaps and syncopation as formulas, rhythms from polygons and well-formed rhythms, and what listeners like. See [[Background/Balance and evenness in rhythm]].

## Generative and adaptive music

- [x] **D30. History of generative music:** The history of generative and procedural music: Mozart's musical dice game, Brian Eno's generative work and Koan, Spore's procedural score, No Man's Sky and 65daysofstatic, Minecraft's sparse music by C418, and Rain World's dynamic soundtrack. See [[Background/History of generative music]].
- [x] **D31. Algorithmic composition:** Algorithmic composition techniques: Markov chains, generative grammars, rule and constraint systems, cellular automata, and Euclidean rhythms (Godfried Toussaint, the Bjorklund algorithm), with the strengths and weaknesses of each. See [[Background/Algorithmic composition]].
- [x] **D32. 1/f noise and smooth randomness:** 1/f (pink) noise in music, including Voss and Clarke's research on pitch and loudness fluctuations in music, plus random walks, Perlin noise and other ways to make randomness that wanders smoothly instead of jumping. See [[Background/Pink noise and smooth randomness]].
- [x] **D33. The Dirichlet distribution:** The Dirichlet distribution explained simply: how it produces random weights that add up to one, how its concentration parameter makes results even or lopsided, and how it's used for random blending in procedural generation. See [[Background/The Dirichlet distribution]].
- [x] **D34. Ambient music and kankyō ongaku:** Ambient music and Japanese kankyō ongaku (environmental music): Erik Satie's furniture music, Brian Eno, Hiroshi Yoshimura, Midori Takada, and the idea of music designed to be "as ignorable as it is interesting." See [[Background/Ambient music and kankyo ongaku]].
- [x] **D35. Adaptive music:** Adaptive music in video games: horizontal re-sequencing, vertical layering, transitions timed to bar or beat boundaries, stingers, LucasArts' iMUSE system, and how music follows game state without abrupt jumps. See [[Background/Adaptive music]].
- [x] **D38. Time, weather and seasons:** Video game music that changes with time of day, weather and seasons: Animal Crossing's hourly music, day and night themes in Zelda games, and how designers keep long play sessions from feeling repetitive. See [[Background/Time, weather and seasons]].
- [x] **D39. Leitmotif and character themes:** Leitmotif from Wagner to film and video games (Zelda, Final Fantasy, Undertale): giving characters musical themes, and how a theme is varied through key, tempo, instruments and harmony to reflect what's happening to that character. See [[Background/Leitmotif and character themes]].
- [x] **D41. Music-synced sound effects:** Sound effects that play in time and in key with the music in games like Rez, Tetris Effect and Crypt of the NecroDancer, and how quantizing player actions to the beat makes them feel musical. See [[Background/Music-synced sound effects]].
- [x] **D48. Lullabies:** Lullabies around the world: the features they share across cultures (slow tempo, repetition, falling melodies), research on why they calm infants, and what they suggest about music meant to soothe. See [[Background/Lullabies]].
- [x] **B125. Silence in game music:** Games that leave travel without music, songs that arrive at a chosen moment, and experiments on play with and without music. See [[Background/Silence in game music]].
- [x] **B201. Expectation and surprise in music:** Information content and entropy, the IDyOM model, the inverted U of liking, and generating music along a curve of surprise. See [[Background/Expectation and surprise in music]].
- [x] **B202. Constrained Markov models in music:** Exact sampling of melodies in a style under rules: a fixed ending, a total length, no copying, and memory of varying length. See [[Background/Constrained Markov models in music]].
- [x] **B203. Structure in generated music:** What repetition in real songs looks like in numbers, how generators miss it, plans from the top down, grammars, and measures. See [[Background/Structure in generated music]].
- [x] **B205. Neural models of written music:** Transformers and diffusion models for notes, their sizes, listening tests, rules, copying, and the cost of running them. See [[Background/Neural models of written music]].

## Listening and measurement

- [x] **D43. Loudness perception:** How people perceive loudness: equal-loudness contours (Fletcher-Munson), LUFS measurement, auditory masking, and why two sounds at the same level can seem very different in loudness. See [[Background/Loudness perception]].
- [x] **D44. Music, emotion and words:** How music expresses emotion and how people describe sound in words: the valence-arousal model, research linking tempo, mode, register and timbre to moods, and studies of timbre words like "bright," "warm," "dark" and "hollow." See [[Background/Music, emotion and words]].
- [x] **D45. Audio feature extraction:** Music information retrieval features: spectral centroid, RMS energy, onset density, tempo estimation and chroma, what each says about a piece of music, and common tools for measuring them. See [[Background/Audio feature extraction]].
- [x] **D46. Listening tests:** How audio and music are evaluated with listening tests: ABX and blind tests, MUSHRA, preference and ranking tests, and how researchers judge generative music for quality, variety and coherence. See [[Background/Listening tests]].
- [x] **B206. Measuring generated music:** Fréchet distances and their bias, the Vendi Score of variety in code, trained raters, and which numbers agree with listeners. See [[Background/Measuring generated music]].

## Physics

- [x] **B20. Fixed timesteps:** Game loops and physics timing: Glenn Fiedler's "Fix Your Timestep!", physics ticks per second, interpolating between physics steps for smooth drawing (including Godot 4's 3D physics interpolation setting), animation on screens faster than 60 Hz, and the "spiral of death" on slow computers. See [[Background/Fixed timesteps]].
- [x] **B21. Ragdoll joints and solver stability:** Why 3D physics jitters and explodes, with ragdolls as the main case: solver iterations and substeps, sleeping, mass ratios (a light limb on a heavy body), joint types and angle limits (hinge, cone-twist), soft constraints described by frequency and damping ratio, breaking a joint when the force on it passes a limit, and how Jolt handles each. See [[Background/Ragdoll joints and solver stability]].
- [x] **B22. Tunneling and CCD:** Fast objects passing through thin ones in 3D physics engines: how continuous collision detection and speculative contacts prevent it, Jolt's motion quality settings, falls from great heights onto heightmap terrain and thin cave walls, what each fix costs, and side effects such as extra bounce or snagging. See [[Background/Tunneling and CCD]].
- [x] **B23. Cheap physics in a large 3D world:** Keeping 3D physics cheap: collision layers and masks, the broadphase, sleeping bodies, heightmap shapes compared to triangle meshes for terrain and caves, simple collision shapes for props, whether ragdoll parts collide with each other, and simulating only near the player. See [[Background/Cheap physics in a large 3D world]].
- [x] **B59. Buoyancy and drag in game physics:** Archimedes' principle, floating and stability, the drag equation and lift, sample points and submerged volume in engines, damping as drag, and floating bodies of many parts. See [[Background/Buoyancy and drag in game physics]].
- [x] **B65. Jolt Physics in Godot:** Differences from Godot Physics, height maps and mesh shapes, ghost collisions, character movement, limits and warnings, threads and debugging. See [[Background/Jolt Physics in Godot]].
- [x] **B66. Character controllers:** Kinematic and dynamic controllers, collide and slide, skin and recovery, shapes, slopes, steps and snapping, and CharacterBody3D. See [[Background/Character controllers]].
- [x] **B120. Height queries on terrain:** Nearest point, bilinear blend and two triangles, the size of the difference, Jolt, PhysX and Terrain3D, safe bounds, and ground with caves. See [[Background/Height queries on terrain]].

## Ragdolls, soft bodies and cloth

- [x] **B25. Ragdolls and dismemberment in 3D:** How 3D games build ragdolls from bodies and joints, including partial ragdolls that take over only some bones, with examples like Stair Dismount, Toribash and Soldier of Fortune: switching between animation and ragdoll, removing limbs by breaking joints, and letting a ragdoll settle and freeze. See [[Background/Ragdolls and dismemberment in 3D]].
- [x] **B34. Active ragdolls:** Characters that keep their balance under physics, as in Gang Beasts, Human: Fall Flat and NaturalMotion's Euphoria: PD controllers, motorized joints, blending procedural animation with physics, and getting up after a tumble. See [[Background/Active ragdolls]].
- [x] **B26. Verlet and position-based dynamics:** Verlet integration and position-based dynamics: Thomas Jakobsen's "Advanced Character Physics" (the Hitman ragdolls), PBD and XPBD (Müller, Macklin), and why these methods are popular for cloth, rope, dangling parts and soft bodies on weak hardware. See [[Background/Verlet and position-based dynamics]].
- [x] **B27. Plush squish and secondary motion:** Making a 3D character look and feel soft without a full soft-body simulation: shape matching (Müller 2005), spring-mass and pressure models, squish in the vertex shader from velocity and contact, and jiggle and spring bones. Also Disney's animation principles (squash and stretch, follow-through, overlapping action) applied to ears and loose limbs in Godot's Skeleton3D, and how games fake softness cheaply. See [[Background/Plush squish and secondary motion]].
- [x] **B28. Cloth, thread and seams:** Simulating thread, rope and cloth cheaply in a 3D game: Verlet rope, a limb that hangs on a thread from a torn seam, tearable cloth, sewing a part back on, and keeping it stable with few points. See [[Background/Cloth, thread and seams]].

## Animation, movement and AI

- [x] **B32. Procedural animation:** Procedural animation for game characters: David Rosen's "An Indie Approach to Procedural Animation" (Overgrowth), Rain World's creatures (Joar Jakobsson's GDC talk), inverse kinematics in 3D (two-bone, FABRIK, CCD) and Godot's SkeletonModifier3D, feet that find uneven ground, and hands that find holds on a climbing wall. See [[Background/Procedural animation]].
- [x] **B33. Gaits for a body with missing limbs:** Procedural movement from whatever limbs a body has left: hopping on one leg, crawling without legs, dragging with one arm, gait patterns and timing, and how games and robotics research make many body plans move without hand-made animation for each. See [[Background/Gaits for a body with missing limbs]].
- [x] **G40. Platformer controllers:** Coyote time, jump buffering, variable jump height and corner correction, as described in Maddy Thorson's notes on Celeste and similar talks. See [[Background/Platformer controllers]].
- [x] **G41. Pathfinding and steering:** A*, flow fields, navigation meshes in 2D, and Craig Reynolds' steering behaviors and boids for crowds of simple creatures. See [[Background/Pathfinding and steering]].
- [x] **G42. AI for many simple agents:** Finite state machines, behavior trees, utility AI and goal-oriented action planning, compared for cost and for how easy each is to tune. See [[Background/AI for many simple agents]].
- [x] **B60. Swimming in land mammals:** Drag-based paddling, the dog paddle and land gaits, mink, muskrats, rats and polar bears, wave drag and buoyancy at the surface, and swimming after limb loss. See [[Background/Swimming in land mammals]].
- [x] **B107. Cuteness in character design:** The baby schema, its effects on people, characters that became cuter, craft materials, fragility and clumsy movement. See [[Background/Cuteness in character design]].
- [x] **B108. Teddy bear:** How classic jointed bears are built, their mohair, disk joints, stuffing and stitched faces, how their shape changed, and how they wear and are repaired. See [[Background/Teddy bear]].
- [x] **B109. Getting up after a fall:** How people, insects and robots right themselves, blending from a ragdoll to animation, and simulated characters that learn to stand. See [[Background/Getting up after a fall]].
- [x] **B113. Virtual pets:** Tamagotchi, needs as chemicals in Creatures, objects that advertise in The Sims, Trico's own wishes, and studies of owners and children. See [[Background/Virtual pets]].
- [x] **B121. Hysteresis:** Switches with two limits, waiting times, smoother inputs, and flicker in levels of detail, decisions and cameras. See [[Background/Hysteresis]].
- [x] **B122. Springs and smoothing:** Smoothing that does not depend on the frame rate, half-life, damped springs, stability, large distances, and hard limits. See [[Background/Springs and smoothing]].
- [x] **B211. Motion matching:** Searching recorded motion for the best next frame, cuts without a pop, networks in place of the database, and obstacles. See [[Background/Motion matching]].
- [x] **B212. Learned controllers for simulated characters:** How DeepMimic and its followers train a body to move, lost limbs, *ARC Raiders*, and what they cost to run. See [[Background/Learned controllers for simulated characters]].
- [x] **B213. Gaits from oscillators:** One clock for each leg that feels the load, gaits that appear by themselves, lost legs, and how three-legged dogs move. See [[Background/Gaits from oscillators]].
- [x] **B214. Timing of natural movement:** The smoothest path from rest to rest, speed on a curve, the beat of the music, and small movements at rest. See [[Background/Timing of natural movement]].
- [x] **B215. Automatic anticipation and follow-through:** The cartoon animation filter, splines that swing, loose parts, and bending a flat picture. See [[Background/Automatic anticipation and follow-through]].
- [x] **B216. Falling leaves and paper:** Fluttering, tumbling and chaos from six numbers, and how to use them in a scene. See [[Background/Falling leaves and paper]].
- [x] **B217. Animating a drawn figure by program:** From one picture to a moving figure, the best view for each limb, and models that fill in hidden parts. See [[Background/Animating a drawn figure by program]].

## Procedural generation

- [x] **B180. Procedural generation:** What it is, its families of methods, the questions that sort generators, how results are judged, and its uses. See [[Background/Procedural generation]].
- [x] **B181. Constraint-based generation:** Answer set programming, SAT solvers, levels without softlocks, endless maps, and what theory says can be made locally. See [[Background/Constraint-based generation]].
- [x] **B160. Landscape evolution solvers:** The stream power law solved fast: the steady state in one pass, the implicit step, a formula for any time, graphics cards, and random particles that meander. See [[Background/Landscape evolution solvers]].
- [x] **B161. River network laws:** Hack's law, areas, slopes and orders with their real values, optimal channel networks, random trees, and heights from a network. See [[Background/River network laws]].
- [x] **B162. Lipschitz bounds for distance fields:** One value that clears a whole block of space, bounds of blends, noise and warps, leaving out parts of a large shape, rays with local bounds, and what a grid can miss. See [[Background/Lipschitz bounds for distance fields]].
- [x] **B163. Meshes from distance samples:** The empty ball around each sample, contact points, sharp edges without normals, and counting the crossings of thin sheets. See [[Background/Meshes from distance samples]].
- [x] **B164. Percolation in random fields:** The share of open space at which a noise cave becomes one system, the formula that predicts it, and the level that joins two mouths in one pass. See [[Background/Percolation in random fields]].
- [x] **B165. Persistent homology:** Real peaks, lakes and cave loops told from bumps, their order by size, removing small features at the lowest price, and counting loops with sums. See [[Background/Persistent homology]].
- [x] **B166. Blue noise and hyperuniformity:** Even random patterns measured by waves and counts, a tile that holds every density, points that push apart, and tiles that fit on an endless plane. See [[Background/Blue noise and hyperuniformity]].
- [x] **B167. Aperiodic tilings:** The hat and the spectre, floors that never repeat, addresses that find any tile from a seed, and slices of higher grids. See [[Background/Aperiodic tilings]].
- [x] **B168. Noise from waves and impulses:** Noise with chosen frequencies and direction: wave noise from tables, sparse convolution, and phasor noise for crisp stripes. See [[Background/Noise from waves and impulses]].
- [x] **B169. Divergence-free noise:** Curl noise, walls and rivers, two crossed fields, and keeping particles on their paths. See [[Background/Divergence-free noise]].
- [x] **B170. Reaction-diffusion patterns:** Why spots and stripes appear, the Gray-Scott model in code, coats of animals, surfaces, and trails of slime molds. See [[Background/Reaction-diffusion patterns]].
- [x] **B171. Self-organized ground patterns:** Bands and spots of plants in dry land, fairy circles, stone rings and stripes from frost, and which pattern fits which slope. See [[Background/Self-organized ground patterns]].
- [x] **B172. Paths and trails on terrain:** The effort of a slope as a formula, the cheapest way over a height grid, networks of roads, and trails that form by use. See [[Background/Paths and trails on terrain]].
- [x] **B173. Measuring terrain realism:** Landforms from lines of sight, a score from human judgments, what the score cannot see, and comparing with a real place. See [[Background/Measuring terrain realism]].
- [x] **B174. Plant communities by program:** Where a species can live, a short model of growth and shade, plants with erosion and animals, and copying the distances of an example. See [[Background/Plant communities by program]].
- [x] **B175. Fitting a generator to examples:** Numbers to match, search without slopes, all settings that fit, fast stand-ins, and networks that guess settings from a picture. See [[Background/Fitting a generator to examples]].
- [x] **B176. Cracks, fragments and soft cells:** Two numbers that sort all divisions, cracks from T to Y, stones that average a cube, and cells without corners. See [[Background/Cracks, fragments and soft cells]].
- [x] **B190. Measuring variety:** Expressive range, the Vendi score, agreement with human eyes, and why more results are cheap and richer ones are not. See [[Background/Measuring variety]].
- [x] **B191. Uses of procedural generation:** Film, cities, engineering, art, science, medicine, training data, software tests and exam questions. See [[Background/Uses of procedural generation]].
- [x] **B182. Grammars and rewriting:** Split grammars for buildings, graph rules for dungeons and maps, MarkovJunior, rules learned from examples, and the order of rules. See [[Background/Grammars and rewriting]].
- [x] **B183. Sampling in procedural generation:** Markov chain Monte Carlo, annealing, layouts, grammars under a goal, and exact methods for mazes, trees and unlike sets. See [[Background/Sampling in procedural generation]].
- [x] **B185. Quality diversity search:** MAP-Elites and its relatives, constrained versions, features learned from people, and fast generators trained on the result. See [[Background/Quality diversity search]].
- [x] **B187. Neural cellular automata:** A learned local rule that grows shapes and textures in a few hundred bytes, in 3D and on meshes, and versions made of logic gates. See [[Background/Neural cellular automata]].
- [x] **B192. Open-ended generation:** A definition through novelty and learnability, POET, tasks written as code, and searches for artificial life. See [[Background/Open-ended generation]].
- [x] **B184. Machine learning for game levels:** Models trained on few levels, search inside a model, design as a game with a reward, language models, and learning only the rules. See [[Background/Machine learning for game levels]].
- [x] **B186. Programs that write generators:** Rules worked out from finished shapes, FunSearch, language models that evolve level generators and extend Infinigen, and how to divide the work. See [[Background/Programs that write generators]].
- [x] **B188. Generated worlds for training machines:** Domain randomization, Procgen, ProcTHOR, Infinigen, worlds that fit the learner, and how many worlds are enough. See [[Background/Generated worlds for training machines]].
- [x] **B189. Neural world models:** GameNGen and Genie 3, Terrain Diffusion with its seeds, and what a game needs that frame models lack. See [[Background/Neural world models]].
- [x] **B193. Generated puzzles:** Playing backward from the solution, ruling out shortcuts, exhaustive search, measures of difficulty against people, order of puzzles, and generated rules. See [[Background/Generated puzzles]].
- [x] **B194. Generation in any order:** Random ranks, repair in rounds, colored corners, local computation algorithms, and what is proved to need the whole map. See [[Background/Generation in any order]].
- [x] **B195. Learning taste from choices:** Preferential Bayesian optimization, sliders and grids, music, ranking a fixed set, and how steady taste is. See [[Background/Learning taste from choices]].
- [x] **B50. Seeded variety that stays good:** Weighted parameter spaces in procedural generation: how No Man's Sky's planets and creatures and Spore's creatures choose values from a seed, rules that rule out ugly or broken combinations, rare and extreme values, and keeping variety meaningful instead of random noise. See [[Background/Seeded variety that stays good]].
- [x] **G43. Wave function collapse:** Wave function collapse and constraint-based generation of tilemaps and levels: how it works, where it fails, and games that shipped with it. See [[Background/Wave function collapse]].
- [x] **G44. 2D level generation:** Spelunky's room templates, rhythm-based platformer generation, Joris Dormans' mission and space grammars, and keeping generated levels fair. See [[Background/2D level generation]].
- [x] **G45. Noise for terrain and placement:** Value, Perlin, simplex and OpenSimplex2 noise, domain warping, and Poisson disk sampling and blue noise for scattering objects naturally. See [[Background/Noise for terrain and placement]].
- [x] **G46. Generated names and text:** Markov-chain names, Tracery-style grammars, and how games name thousands of generated creatures without repeats or accidental rude words. See [[Background/Generated names and text]].
- [x] **B51. Terrain erosion:** Fluvial, thermal and mass-wasting erosion in nature, and the hydraulic, particle, thermal and stream-power methods that terrain generators use to imitate it, with their cost. See [[Background/Terrain erosion]].
- [x] **B52. River channel patterns:** Straight, meandering, braided and anabranching rivers, meander cutoffs and oxbow lakes, riffles, pools and steps, floodplains, deltas and fans, and how lakes form. See [[Background/River channel patterns]].
- [x] **B53. Waterfalls in nature:** How waterfalls form and retreat, their kinds, the lip, curtain, plunge pool and spray zone, and how seasons and ice change them. See [[Background/Waterfalls in nature]].
- [x] **B54. Caves in nature:** Karst, lava, sea, glacier and talus caves, sinkholes, phreatic tubes and vadose canyons, breakdown, speleothems, water and light zones in caves, and giant chambers. See [[Background/Caves in nature]].
- [x] **B62. Soil and rock color:** Iron oxides, organic matter, gleying and salts in soil, Munsell notation, rock colors and weathering, and the colors of burned ground. See [[Background/Soil and rock color]].
- [x] **B63. Procedural plants:** L-systems, parameter models, space colonization, branch thickness, meshes from skeletons, SpeedTree, and cost and variety. See [[Background/Procedural plants]].
- [x] **B85. Procedural caves:** Caves from noise, cellular automata, grammars and shortest paths through a geological model, passage shapes, and the caves of Minecraft and Deep Rock Galactic. See [[Background/Procedural caves]].
- [x] **B86. Procedural rivers and lakes:** Rivers from drainage, terrain from a river network, channel size from discharge, bed carving, and the water tools of game engines. See [[Background/Procedural rivers and lakes]].
- [x] **B87. Procedural waterfalls:** Kinds of fall by slope and flow, a network with constant flow, the path and break-up of a jet, plunge pool depth, and fitting the ground to the water. See [[Background/Procedural waterfalls]].
- [x] **B88. Procedural rock formations:** Weathering by bubbles of air, implicit shapes on height fields, cliffs from blocks, and rock piles. See [[Background/Procedural rock formations]].
- [x] **B89. Rock landforms in nature:** Hoodoos, arches, natural bridges, mesas, tors, domes, basalt columns, yardangs and stone forests. See [[Background/Rock landforms in nature]].
- [x] **B90. Erosion-like noise:** Gullies from stripes along the slope, Johansen's erosion filter, controlled patterns, and direct solutions of the stream power law. See [[Background/Erosion-like noise]].
- [x] **B91. Voronoi diagrams:** Cells around points, Lloyd's method, Worley's cellular noise, and columnar joints. See [[Background/Voronoi diagrams]].
- [x] **B92. Gyroids:** The gyroid surface, its formula, networks and sheets, and where it occurs. See [[Background/Gyroids]].
- [x] **B93. Layered world generation:** The order of generation stages in Dwarf Fortress and Minecraft, layers in chunks, padding and effect distance. See [[Background/Layered world generation]].
- [x] **B94. Checking generated worlds:** Property tests, measures from nature, stored hashes, statistics over many worlds, and automatic players. See [[Background/Checking generated worlds]].
- [x] **B134. Colored lakes and rivers:** Water made pink, red, green or blue by salt algae, metals, clay, sulfur and hot-spring mats. See [[Background/Colored lakes and rivers]].
- [x] **B135. Crystal shapes:** Crystal systems and habits, a table of minerals, geodes, giant crystals, color zones, salt mines, and crystals as geometry. See [[Background/Crystal shapes]].
- [x] **B136. Geysers and hot springs:** How a geyser erupts, its timing, terraces of travertine and sinter, mudpots and fumaroles. See [[Background/Geysers and hot springs]].
- [x] **B137. Dry lakes and salt flats:** Playas, rings of minerals, mud cracks, salt polygons, the Salar de Uyuni, and stones that ice pushes. See [[Background/Dry lakes and salt flats]].
- [x] **B138. Sand dunes and ripples:** Ripples and megaripples, kinds of dune, slip faces, booming sand, and dunes on a grid. See [[Background/Sand dunes and ripples]].
- [x] **B139. Quicksand:** What it is made of, why a body stops sinking at the waist, getting out, and dry quicksand. See [[Background/Quicksand]].
- [x] **B140. Natural light in dark places:** Glowworms, light in the sea, fungi, fluorescent minerals and blue fire. See [[Background/Natural light in dark places]].

## Views and cameras

- [x] **B38. Third-person cameras:** Camera design for a 3D third-person game: follow cameras and smoothing, keeping the camera out of terrain and cave walls with ray and shape casts, framing a very small character in a big world, cameras for climbing and swimming, camera control on a gamepad, and John Nesky's "50 Game Camera Mistakes" talk. See [[Background/Third-person cameras]].

## Game feel, controls and design

- [x] **B43. Game feel and juice:** Game feel and "juice": Steve Swink's "Game Feel", the talk "Juice It or Lose It" (Jonasson and Purho), Vlambeer's "The Art of Screenshake", hit-stop, easing and particles, and which of these stay cheap on integrated graphics. See [[Background/Game feel and juice]].
- [x] **B44. Fairness in physics games:** Making chaotic physics games feel fair: Happy Wheels, Getting Over It, QWOP, Fall Guys and Totally Accurate Battle Simulator; making failure funny instead of frustrating; controlling randomness; and when to script outcomes instead of simulating them. See [[Background/Fairness in physics games]].
- [x] **B46. Gamepad-first controls:** Designing a 3D game to play with only a gamepad: stick dead zones and response curves, the camera on the right stick, context actions such as the automatic climbing of Breath of the Wild, button combos and menus without a mouse, and rumble. See [[Background/Gamepad-first controls]].
- [x] **B47. Ability-based design:** Designing a character around abilities that come from its body: deriving speed, grip, jump, climb and swim from the limbs and state a character has (lost limbs, wet fur), derived stats in RPGs, and lessons from accessibility design. See [[Background/Ability-based design]].
- [x] **G49. Teaching without words:** Wordless tutorials: World 1-1 of Super Mario Bros., Portal's test chambers, Nintendo's kishōtenketsu level design, and onboarding without text. See [[Background/Teaching without words]].
- [x] **B64. Telegraphing hazards:** Anticipation, attack startup and tells, cues for more than one sense, reaction time, hazards in the level, and teaching a hazard. See [[Background/Telegraphing hazards]].
- [x] **B101. Difficulty and flow in games:** Csikszentmihalyi's flow, the GameFlow criteria, experiments for and against a middle level of difficulty, dynamic adjustment, assists, and pacing. See [[Background/Difficulty and flow in games]].
- [x] **B102. Failure and respawning in games:** What a mistake costs: lives, checkpoints, instant retries, setbacks on purpose, failure in the story, falls, and research with players and designers. See [[Background/Failure and respawning in games]].
- [x] **B103. Playtesting:** Watching, thinking aloud, questionnaires, records of play, the RITE method of fast fixes, testers and timing, and automated play. See [[Background/Playtesting]].
- [x] **B104. Climbing in games:** Climb-anywhere walls, one control for each hand, limb-by-limb climbing, stamina, routes and rest, and falling. See [[Background/Climbing in games]].
- [x] **B105. Health and injury in games:** Hit points, regeneration, injuries that change the body, heroes who lose limbs, and harm without death. See [[Background/Health and injury in games]].
- [x] **B106. Diegetic interfaces:** Information shown in the game world, in objects, bodies and sound, and experiments that compare it with a HUD. See [[Background/Diegetic interfaces]].
- [x] **B110. Traversal in games:** Travel over land as the game itself: walking with a load, mud, a clumsy body, speed and mood, hills that hide things, and fast travel. See [[Background/Traversal in games]].
- [x] **B111. Boundaries of game worlds:** Invisible walls, story reasons, danger at the edge, pushing the player back, and moving zones that hurt by distance or by time. See [[Background/Boundaries of game worlds]].
- [x] **B112. Obstacle courses in games:** The parts of a course, rhythm and rest, the order of ideas in a level, and how Fall Guys mixed skill, chaos and funny failure. See [[Background/Obstacle courses in games]].
- [x] **B123. Motion sickness in games:** Theories of the cause, how common it is on ordinary screens, and what helps: less shake and bob, field of view, calmer turns and a fixed point. See [[Background/Motion sickness in games]].
- [x] **B124. Tuning games from feedback:** From a player's complaint to the number behind it: causes under requests, doubling or halving, a test space, small numbers, and whose feedback counts. See [[Background/Tuning games from feedback]].
- [x] **B126. Mini-games:** Small games inside a larger one: what they are for, one idea that explains itself, the first try, and prizes that nobody has to win. See [[Background/Mini-games]].
- [x] **B127. Repair as play:** Surgery, sewing, machines and cleaning as the main action, how much of the real work to keep, and why work ties a person to a thing. See [[Background/Repair as play]].
- [x] **B128. Opening minutes of a game:** Why players stop or stay, a strong start, tutorials tested with thousands of players, and a first area. See [[Background/Opening minutes of a game]].
- [x] **B129. Deliveries in games:** Carrying a thing from one place to another: the clock, the load, the route, rewards, and escorts who walk. See [[Background/Deliveries in games]].
- [x] **B130. Wayfinding in games:** Mental maps, rules for landmarks, light, wind, painted marks, and a beacon instead of a list. See [[Background/Wayfinding in games]].
- [x] **B131. Curiosity and exploration in games:** Gaps in knowledge, four level patterns tested with players, goals that stop exploring, and knowledge as the reward. See [[Background/Curiosity and exploration in games]].
- [x] **B132. Launching a character:** The arc of a thrown body, three ways to find the launch velocity, arcs that cannot work, and steering in the air. See [[Background/Launching a character]].
- [x] **B133. Dreamlike game worlds:** What real dreams are like, LSD: Dream Emulator, Yume Nikki, and strange things that keep clear rules. See [[Background/Dreamlike game worlds]].
- [x] **B141. Small characters in large worlds:** How people judge size, what the makers of Pikmin, Grounded and Smalland do, and physics at small sizes. See [[Background/Small characters in large worlds]].
- [x] **B142. Color palettes for game worlds:** Studies of rated palettes, palettes from rules, mixing in Oklab, color scripts, and contrast with the hero. See [[Background/Color palettes for game worlds]].
- [x] **B143. Changing terrain while a game runs:** The copies of the ground, uploads, collision, holes, and lids over pits, in Unity and Terrain3D. See [[Background/Changing terrain while a game runs]].
- [x] **B144. Penitentes:** How the sun cuts blades into snow, their spacing, other worlds, and sharp crests in salt. See [[Background/Penitentes]].
- [x] **B145. Mineral chimneys:** Black smokers, Lost City, tufa towers and salt pillars, and how tall each kind grows. See [[Background/Mineral chimneys]].
- [x] **B146. Rocks with unusual colors:** Iron stripes, copper ore, rock from the mantle, beds of salt, lithium rock and sulfur. See [[Background/Rocks with unusual colors]].
- [x] **B147. Surfaces of other worlds:** Io, Venus, Titan and the idea of carbon planets. See [[Background/Surfaces of other worlds]].
- [x] **B148. Tar seeps and asphalt lakes:** The Pitch Lake, La Brea, animals in asphalt, and swimming in thick liquids. See [[Background/Tar seeps and asphalt lakes]].
- [x] **B149. Landscape types and their sizes:** Heights, slopes and distances of even valleys, badlands, karst cones, canyons, pillars, cinder cones and fans. See [[Background/Landscape types and their sizes]].
- [x] **B150. Body size and gait:** The Froude number, speed and step rate by size, running without a jump, toddlers and bears. See [[Background/Body size and gait]].
- [x] **B152. Third-person character movement:** How known games move a hero: code that leads, animation that leads, and bodies computed in play. See [[Background/Third-person character movement]].
- [x] **B153. Momentum in player movement:** Friction, strafe jumping, slopes, skiing and chains of moves. See [[Background/Momentum in player movement]].
- [x] **B154. Swinging and grappling in games:** Hook points, pendulums, pulling, letting go and learning. See [[Background/Swinging and grappling in games]].
- [x] **B155. Rope simulation:** One distance, chains, long range attachments, corners and engine parts. See [[Background/Rope simulation]].
- [x] **B156. Skeletal animation:** Skeletons, skinning, blend spaces, state machines, root motion and feet. See [[Background/Skeletal animation]].
- [x] **B157. Responsiveness of game controls:** Experiments with delay, and motion that is quick and still has weight. See [[Background/Responsiveness of game controls]].
- [x] **B151. Visual styles for small teams:** Flat color and haze, pixels, one color, materials, and what each look had to put back. See [[Background/Visual styles for small teams]].

## Player-made games and video

- [x] **G30. User-generated content platforms:** How Roblox, Minecraft, Garry's Mod, Dreams, LittleBigPlanet and Super Mario Maker let players make games: editors, sharing, discovery, moderation and paying creators. See [[Background/User-generated content platforms]].
- [x] **G31. Embedding a scripting language:** Lua, Luau, Wren and WebAssembly as runtimes for player-made games: embedding, speed, sandboxing, and whether scripts give identical results everywhere. See [[Background/Embedding a scripting language]].
- [x] **G32. Sandboxing untrusted content:** Limiting the CPU time and memory of player scripts: instruction counting, WebAssembly fuel metering, Luau's sandbox, and the attacks a sandbox must stop. See [[Background/Sandboxing untrusted content]].
- [x] **G27. Fantasy consoles:** PICO-8, TIC-80 and other fantasy consoles: deliberate limits, cartridge formats, token limits, and how their communities share thousands of small games. See [[Background/Fantasy consoles]].
- [x] **G35. Machinima:** Filmmaking inside game engines: Quake movies, Red vs. Blue, Garry's Mod, Source Filmmaker, in-game cameras and replay-based video tools. See [[Background/Machinima]].
- [x] **G36. Recording gameplay to video:** Capturing video on phones and in browsers (MediaRecorder, MediaCodec, WebCodecs), exporting GIF and WebM, and rendering video from deterministic replays. See [[Background/Recording gameplay to video]].

## Multiplayer

- [x] **G37. Netcode basics:** Client-server and peer-to-peer designs, lockstep, rollback (GGPO) and state synchronization, with the bandwidth and latency of mobile data. See [[Background/Netcode basics]].
- [x] **G38. Browser networking:** WebSockets and WebRTC data channels for browser games: NAT traversal, signaling, and free or very cheap hosting options. See [[Background/Browser networking]].
- [x] **G39. Asynchronous multiplayer:** Ghost races, shared messages and asynchronous play in Trackmania, Dark Souls and Death Stranding, which need little or no live server. See [[Background/Asynchronous multiplayer]].

## Saving, sharing and licensing

- [x] **G47. Save systems:** What to save, atomic writes, versioned saves, migrating old saves, protecting against corruption, and cloud saves. See [[Background/Save systems]].
- [x] **G48. Time and offline progress:** Wall-clock and monotonic time, players changing their phone's clock, time zones, and simulating what happened while the game was closed. See [[Background/Time and offline progress]].
- [x] **G33. Game file formats and share codes:** Versioned file formats, schema evolution, text compared to binary (JSON, MessagePack, FlatBuffers), compact share codes, base32 and base64, and QR codes for sharing levels. See [[Background/Game file formats and share codes]].
- [x] **G34. Compression for small games:** LZ4, zstd, Brotli and delta encoding for game data and save files, comparing speed and size on phones. See [[Background/Compression for small games]].
- [x] **G50. Licenses for open-source games:** MIT, GPL and Creative Commons for code and assets, license compatibility, Godot's license, and GPL software on app stores and F-Droid. See [[Background/Licenses for open-source games]].

## History and inspiration

- [x] **G26. 8-bit and 16-bit tricks:** How NES, Game Boy and SNES games did more with less: sprite multiplexing, palette swaps, metatiles, raster effects and scrolling tricks, and which ideas still help today. See [[Background/8-bit and 16-bit tricks]].
- [x] **G28. The demoscene and size-coding:** 4K and 64K intros, procedural content in .kkrieger and Farbrausch's tools, executable compression, and fitting a lot of content into a few bytes. See [[Background/The demoscene and size-coding]].
- [x] **G29. Classic engine source code:** What developers learn from reading the Doom, Quake and Build engine source code, Fabien Sanglard's Game Engine Black Book series, and which lessons still apply. See [[Background/Classic engine source code]].
